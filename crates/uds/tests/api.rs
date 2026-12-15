//! End-to-end test of the daemon on one machine: real files in a temporary
//! home, the real HTTP router, the real WebSocket and the real file watcher.
//! One test function, because the package list comes from a process-wide
//! environment variable.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use futures::StreamExt;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;
use tower::ServiceExt;
use uds::config::Paths;
use uds::engine::Engine;

const TOKEN: &str = "uds_test_token_0123456789abcdef0123456789abcdef";

struct Api {
    app: axum::Router,
}

impl Api {
    async fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<Value>,
        token: Option<&str>,
    ) -> (StatusCode, Value, String) {
        let mut req = Request::builder().method(method).uri(path);
        if let Some(t) = token {
            req = req.header("authorization", format!("Bearer {t}"));
        }
        let req = match body {
            Some(b) => req
                .header("content-type", "application/json")
                .body(Body::from(b.to_string()))
                .unwrap(),
            None => req.body(Body::empty()).unwrap(),
        };
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&bytes).to_string();
        (
            status,
            serde_json::from_str(&text).unwrap_or(Value::Null),
            text,
        )
    }
    async fn get(&self, path: &str) -> Value {
        let (s, v, t) = self.call("GET", path, None, Some(TOKEN)).await;
        assert_eq!(s, StatusCode::OK, "GET {path}: {t}");
        assert_eq!(v["success"], true);
        v["data"].clone()
    }
    async fn send(&self, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        let (s, v, _) = self.call(method, path, Some(body), Some(TOKEN)).await;
        (s, v)
    }
}

fn write(home: &Path, rel: &str, content: &str) {
    let p = home.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn packages(list: &[(&str, &str, &str)]) -> String {
    let v: Vec<Value> = list
        .iter()
        .map(|(m, n, v)| json!({ "manager": m, "name": n, "version": v }))
        .collect();
    serde_json::to_string(&v).unwrap()
}

type Ws =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// Wait for a WebSocket event of the given type that matches `pred`.
async fn wait_for(ws: &mut Ws, kind: &str, secs: u64, pred: impl Fn(&Value) -> bool) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(secs);
    loop {
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        let msg = tokio::time::timeout(left, ws.next())
            .await
            .unwrap_or_else(|_| panic!("timed out waiting for {kind}"))
            .expect("socket closed")
            .expect("socket error");
        if let tokio_tungstenite::tungstenite::Message::Text(t) = msg {
            let v: Value = serde_json::from_str(&t).unwrap();
            if v["type"] == kind && pred(&v["data"]) {
                return v;
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn daemon_end_to_end() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let data = root.path().join("data");
    write(&home, ".bashrc", "export EDITOR=vim\nalias ll='ls -la'\n");
    write(&home, ".gitconfig", "[user]\n  name = Test User\n");
    write(&home, ".config/nvim/init.lua", "vim.opt.number = true\n");
    write(
        &home,
        ".config/nvim/lazy/plugin/huge.lua",
        "ignored by .udsignore\n",
    );
    write(
        &home,
        ".ssh/id_ed25519",
        "-----BEGIN OPENSSH PRIVATE KEY-----\nsecret\n-----END OPENSSH PRIVATE KEY-----\n",
    );
    write(&home, ".ssh/config", "Host gh\n  HostName github.com\n");
    let pkg_file = root.path().join("packages.json");
    std::fs::write(
        &pkg_file,
        packages(&[
            ("apt", "git", "1:2.43.0"),
            ("apt", "curl", "8.5.0"),
            ("npm", "typescript", "5.6.3"),
        ]),
    )
    .unwrap();

    std::env::set_var("UDS_PACKAGES_FROM", &pkg_file);
    std::env::set_var("UDS_SKIP_DESKTOP", "1");
    std::env::set_var("UDS_CHANGE_DEBOUNCE_SECS", "1");
    std::env::set_var("UDS_PACKAGE_POLL_SECS", "1");
    std::env::set_var("UDS_MACHINE_NAME", "laptop-a");

    let engine = Engine::open(Paths::new(data.clone(), home.clone())).unwrap();
    uds::watcher::spawn(engine.clone());
    let app = uds::api::router(engine.clone(), TOKEN.to_string());
    let api = Api { app: app.clone() };

    // ---- auth, health and CORS for the hosted dashboard
    let (s, v, _) = api.call("GET", "/health", None, None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["status"], "ok");
    assert_eq!(v["hostname"], "laptop-a");
    let (s, v, _) = api.call("GET", "/api/v1/status", None, None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_eq!(v["success"], false);
    let (s, _, _) = api.call("GET", "/api/v1/status", None, Some("wrong")).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let pre = Request::builder()
        .method("OPTIONS")
        .uri("/api/v1/status")
        .header("origin", "https://os-soul.vercel.app")
        .header("access-control-request-method", "GET")
        .header("access-control-request-headers", "authorization")
        .header("access-control-request-private-network", "true")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(pre).await.unwrap();
    assert!(res.status().is_success(), "preflight {}", res.status());
    assert_eq!(
        res.headers()["access-control-allow-private-network"],
        "true"
    );
    assert_eq!(res.headers()["access-control-allow-origin"], "*");

    // ---- serve for real and connect the WebSocket
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    assert!(
        tokio_tungstenite::connect_async(format!("ws://{addr}/ws?token=nope"))
            .await
            .is_err(),
        "bad WS token must be refused"
    );
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws?token={TOKEN}"))
        .await
        .unwrap();
    wait_for(&mut ws, "connection_status", 5, |_| true).await;
    let st = wait_for(&mut ws, "system_status", 5, |_| true).await;
    assert_eq!(st["data"]["status"]["hostname"], "laptop-a");

    // ---- first snapshot through the API
    let (s, v) = api
        .send(
            "POST",
            "/api/v1/snapshots",
            json!({ "message": "first", "tags": ["base"] }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    let first = v["data"].clone();
    let first_id = first["id"].as_str().unwrap().to_string();
    assert_eq!(first["package_count"], 3);
    assert_eq!(first["packages_by_manager"]["apt"], 2);
    wait_for(&mut ws, "snapshot_completed", 5, |d| {
        d["snapshot"]["id"] == first_id.as_str()
    })
    .await;

    let tree = api
        .get(&format!("/api/v1/snapshots/{first_id}/files"))
        .await;
    let flat = tree.to_string();
    assert!(
        flat.contains("~/.bashrc")
            && flat.contains("~/.config/nvim/init.lua")
            && flat.contains("~/.ssh/config"),
        "{flat}"
    );
    assert!(
        !flat.contains("id_ed25519"),
        "private keys must never be captured as dotfiles"
    );
    assert!(!flat.contains("huge.lua"), ".udsignore patterns apply");

    // ---- real-time: edit a tracked file, get a live event, then an automatic snapshot
    write(
        &home,
        ".bashrc",
        "export EDITOR=nvim\nalias ll='ls -la'\nalias gs='git status'\n",
    );
    let ev = wait_for(&mut ws, "file_changed", 10, |d| d["path"] == "~/.bashrc").await;
    assert!(["modified", "created"].contains(&ev["data"]["change_type"].as_str().unwrap()));
    let auto = wait_for(&mut ws, "snapshot_completed", 15, |d| {
        d["snapshot"]["tags"][0] == "auto"
    })
    .await;
    let auto_snap = &auto["data"]["snapshot"];
    assert!(
        auto_snap["message"].as_str().unwrap().contains("~/.bashrc"),
        "{auto_snap}"
    );
    assert_eq!(auto_snap["diff_summary"]["modified_files"], 1);

    // ---- real-time: install a package, get packages_changed and a snapshot
    std::fs::write(
        &pkg_file,
        packages(&[
            ("apt", "git", "1:2.43.0"),
            ("apt", "curl", "8.5.0"),
            ("npm", "typescript", "5.7.2"),
            ("apt", "ripgrep", "14.1.0"),
        ]),
    )
    .unwrap();
    wait_for(&mut ws, "packages_changed", 10, |_| true).await;
    let pk = wait_for(&mut ws, "snapshot_completed", 15, |d| {
        d["snapshot"]["message"]
            .as_str()
            .unwrap_or("")
            .contains("packages")
    })
    .await;
    let latest_id = pk["data"]["snapshot"]["id"].as_str().unwrap().to_string();
    assert_eq!(pk["data"]["snapshot"]["diff_summary"]["added_packages"], 1);

    // ---- list, diff, file content and history
    let list = api.get("/api/v1/snapshots").await;
    assert!(list.as_array().unwrap().len() >= 3);
    assert_eq!(list[0]["id"], latest_id.as_str(), "newest first");
    let d = api
        .get(&format!("/api/v1/snapshots/{first_id}/diff/{latest_id}"))
        .await;
    assert_eq!(d["added_packages"][0]["name"], "ripgrep");
    assert_eq!(d["modified_packages"][0]["new_version"], "5.7.2");
    assert_eq!(d["modified_files"][0]["path"], "~/.bashrc");
    let c = api
        .get(&format!(
            "/api/v1/snapshots/{first_id}/files/content?path=~/.bashrc"
        ))
        .await;
    assert!(c["content"].as_str().unwrap().contains("EDITOR=vim"));
    let h = api
        .get(&format!(
            "/api/v1/snapshots/{latest_id}/files/history?path=~/.bashrc"
        ))
        .await;
    assert_eq!(h.as_array().unwrap().len(), 2, "{h}");
    let (s, _, _) = api
        .call(
            "GET",
            &format!("/api/v1/snapshots/{first_id}/files/content?path=~/../../etc/passwd"),
            None,
            Some(TOKEN),
        )
        .await;
    assert!(s.is_client_error());

    // ---- packages, stats, machines
    let rg = api.get("/api/v1/packages?search=ripg").await;
    assert_eq!(rg.as_array().unwrap().len(), 1);
    let stats = api.get("/api/v1/packages/stats").await;
    assert_eq!(stats["total_packages"], 4);
    let detail = api.get("/api/v1/packages/npm/typescript").await;
    assert_eq!(detail["version_history"].as_array().unwrap().len(), 2);
    let machines = api.get("/api/v1/machines").await;
    assert_eq!(machines[0]["is_current"], true);
    let metrics = api.get("/api/v1/metrics").await;
    assert!(metrics["total_snapshots"].as_u64().unwrap() >= 3);
    let charts = api.get("/api/v1/charts?range=7d").await;
    assert_eq!(charts.as_array().unwrap().len(), 7);
    let activity = api.get("/api/v1/activity?limit=5").await;
    assert!(!activity.as_array().unwrap().is_empty());

    // ---- restore: dry run, then real, with backups and an install script
    std::fs::write(
        &pkg_file,
        packages(&[("apt", "git", "1:2.43.0"), ("apt", "ripgrep", "14.1.0")]),
    )
    .unwrap();
    let (s, v) = api
        .send(
            "POST",
            "/api/v1/restore",
            json!({ "snapshot_id": first_id, "dry_run": true }),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let plan = &v["data"];
    let bashrc = plan["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["path"] == "~/.bashrc")
        .unwrap();
    assert_eq!(bashrc["action"], "update");
    let names: Vec<&str> = plan["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["curl", "typescript"]);
    let script = plan["script"].as_str().unwrap();
    assert!(script.contains("sudo apt-get install -y curl"), "{script}");
    assert!(
        script.contains("npm install -g typescript@5.6.3"),
        "{script}"
    );
    assert!(
        std::fs::read_to_string(home.join(".bashrc"))
            .unwrap()
            .contains("nvim"),
        "dry run changes nothing"
    );

    let (s, v) = api
        .send(
            "POST",
            "/api/v1/restore",
            json!({ "snapshot_id": first_id, "restore_packages": false }),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let op = v["data"]["id"].as_str().unwrap().to_string();
    assert_eq!(v["data"]["status"], "completed");
    assert!(
        std::fs::read_to_string(home.join(".bashrc"))
            .unwrap()
            .contains("EDITOR=vim"),
        "file restored"
    );
    let backup = v["data"]["backup_dir"].as_str().unwrap();
    assert!(
        std::fs::read_to_string(Path::new(backup).join(".bashrc"))
            .unwrap()
            .contains("nvim"),
        "old version backed up"
    );
    let got = api.get(&format!("/api/v1/restore/{op}")).await;
    assert_eq!(got["status"], "completed");
    let (s, _, raw) = api
        .call(
            "GET",
            &format!("/api/v1/restore/{op}/script"),
            None,
            Some(TOKEN),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    assert!(raw.starts_with("#!/usr/bin/env bash"));

    // ---- live file editing is limited to tracked paths
    let (s, _) = api
        .send(
            "PUT",
            "/api/v1/files/content",
            json!({ "path": "~/.profile_untracked_x", "content": "x" }),
        )
        .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = api
        .send(
            "PUT",
            "/api/v1/files/content",
            json!({ "path": "~/.ssh/id_ed25519", "content": "x" }),
        )
        .await;
    assert_eq!(
        s,
        StatusCode::BAD_REQUEST,
        "secrets are not editable as dotfiles"
    );
    let (s, v) = api
        .send(
            "PUT",
            "/api/v1/files/content",
            json!({ "path": "~/.gitconfig", "content": "[user]\n  name = Edited\n" }),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(std::fs::read_to_string(home.join(".gitconfig"))
        .unwrap()
        .contains("Edited"));

    // ---- vault
    let vs = api.get("/api/v1/vault/status").await;
    assert_eq!(vs["is_locked"], true);
    assert_eq!(vs["initialized"], false);
    let (s, _) = api
        .send(
            "POST",
            "/api/v1/vault/secrets",
            json!({ "name": "ssh", "file_path": "~/.ssh/id_ed25519" }),
        )
        .await;
    assert_eq!(s, StatusCode::LOCKED);
    let (s, _) = api
        .send(
            "POST",
            "/api/v1/vault/unlock",
            json!({ "passphrase": "short" }),
        )
        .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, v) = api
        .send(
            "POST",
            "/api/v1/vault/unlock",
            json!({ "passphrase": "correct horse battery" }),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["data"]["is_locked"], false);
    let (s, v) = api
        .send(
            "POST",
            "/api/v1/vault/secrets",
            json!({ "name": "GitHub SSH key", "file_path": "~/.ssh/id_ed25519" }),
        )
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["data"]["category"], "ssh_key");
    let sid = v["data"]["id"].as_str().unwrap().to_string();
    let raw_vault =
        std::fs::read_to_string(data.join("repo/vault/secrets").join(format!("{sid}.json")))
            .unwrap();
    assert!(
        !raw_vault.contains("secret\n") && !raw_vault.contains("OPENSSH"),
        "stored encrypted"
    );
    std::fs::remove_file(home.join(".ssh/id_ed25519")).unwrap();
    let (s, v) = api
        .send(
            "POST",
            &format!("/api/v1/vault/secrets/{sid}/restore"),
            json!({}),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(std::fs::read_to_string(home.join(".ssh/id_ed25519"))
        .unwrap()
        .contains("OPENSSH"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(home.join(".ssh/id_ed25519"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }
    api.send("POST", "/api/v1/vault/lock", json!({})).await;
    let (s, _) = api
        .send(
            "POST",
            "/api/v1/vault/unlock",
            json!({ "passphrase": "wrong passphrase!" }),
        )
        .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let audit = api.get("/api/v1/vault/audit").await;
    assert!(audit.as_array().unwrap().len() >= 4);

    // ---- settings
    let (s, _) = api
        .send(
            "PUT",
            "/api/v1/settings",
            json!({ "sync": { "conflict_resolution": "whatever" } }),
        )
        .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, v) = api
        .send(
            "PUT",
            "/api/v1/settings",
            json!({ "general": { "auto_snapshot_frequency": "1hr" } }),
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        api.get("/api/v1/settings").await["general"]["auto_snapshot_frequency"],
        "1hr"
    );

    // ---- local sync without a remote still commits
    let (s, v) = api.send("POST", "/api/v1/sync/trigger", json!({})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(v["data"]["commit"].is_string());
    let (_, v) = api
        .send(
            "POST",
            "/api/v1/sync/test",
            json!({ "remote_url": "/nonexistent/repo.git" }),
        )
        .await;
    assert_eq!(v["data"]["ok"], false);

    // ---- delete
    let (s, _, _) = api
        .call(
            "DELETE",
            &format!("/api/v1/snapshots/{first_id}"),
            None,
            Some(TOKEN),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _, _) = api
        .call(
            "GET",
            &format!("/api/v1/snapshots/{first_id}"),
            None,
            Some(TOKEN),
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

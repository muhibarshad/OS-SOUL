//! HTTP + WebSocket API (see docs/API.md).

use crate::engine::{Engine, SharedEngine};
use crate::model::*;
use axum::body::Body;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use chrono::Utc;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub engine: SharedEngine,
    pub token: Arc<String>,
}

// ---------------------------------------------------------------- envelope

pub struct ApiError(StatusCode, String);

impl ApiError {
    fn bad(msg: impl Into<String>) -> Self {
        ApiError(StatusCode::BAD_REQUEST, msg.into())
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        let msg = format!("{e:#}");
        let lower = msg.to_lowercase();
        let code = if lower.contains("not found")
            || lower.contains("does not exist")
            || lower.contains("is not in this snapshot")
        {
            StatusCode::NOT_FOUND
        } else if lower.contains("vault is locked") {
            StatusCode::LOCKED
        } else if lower.contains("wrong passphrase") {
            StatusCode::UNAUTHORIZED
        } else {
            StatusCode::BAD_REQUEST
        };
        ApiError(code, msg)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.0,
            Json(
                json!({ "success": false, "data": null, "error": self.1, "timestamp": Utc::now() }),
            ),
        )
            .into_response()
    }
}

pub struct Ok200<T>(T);
pub struct Created<T>(T);

impl<T: Serialize> IntoResponse for Ok200<T> {
    fn into_response(self) -> Response {
        Json(json!({ "success": true, "data": self.0, "error": null, "timestamp": Utc::now() }))
            .into_response()
    }
}
impl<T: Serialize> IntoResponse for Created<T> {
    fn into_response(self) -> Response {
        (StatusCode::CREATED, Ok200(self.0)).into_response()
    }
}

type R<T> = Result<Ok200<T>, ApiError>;

fn ok<T>(v: T) -> R<T> {
    Ok(Ok200(v))
}

/// JSON body extractor that answers with our envelope on bad input.
pub struct Body2<T>(T);

#[axum::async_trait]
impl<T: DeserializeOwned, S: Send + Sync> axum::extract::FromRequest<S> for Body2<T> {
    type Rejection = ApiError;
    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let bytes = axum::body::Bytes::from_request(req, state)
            .await
            .map_err(|e| ApiError::bad(e.to_string()))?;
        let slice: &[u8] = if bytes.is_empty() { b"{}" } else { &bytes };
        serde_json::from_slice(slice)
            .map(Body2)
            .map_err(|e| ApiError::bad(format!("invalid request body: {e}")))
    }
}

// ---------------------------------------------------------------- auth

fn token_matches(expected: &str, given: &str) -> bool {
    // Constant-time compare.
    let (a, b) = (expected.as_bytes(), given.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

async fn auth(State(st): State<AppState>, req: Request, next: Next) -> Response {
    let given = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .unwrap_or("");
    if !token_matches(&st.token, given) {
        return ApiError(
            StatusCode::UNAUTHORIZED,
            "missing or wrong token: run `uds token` on this machine".into(),
        )
        .into_response();
    }
    next.run(req).await
}

// ---------------------------------------------------------------- router

pub fn router(engine: SharedEngine, token: String) -> Router {
    let state = AppState {
        engine,
        token: Arc::new(token),
    };
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .allow_private_network(true)
        .max_age(Duration::from_secs(600));

    let api = Router::new()
        .route("/status", get(status))
        .route("/metrics", get(metrics))
        .route("/activity", get(activity))
        .route("/charts", get(charts))
        .route("/snapshots", get(list_snapshots).post(create_snapshot))
        .route("/snapshots/:id", get(get_snapshot).delete(delete_snapshot))
        .route("/snapshots/:a/diff/:b", get(diff))
        .route("/snapshots/:id/files", get(file_tree))
        .route("/snapshots/:id/files/content", get(file_content))
        .route("/snapshots/:id/files/history", get(file_history))
        .route("/snapshots/:id/files/download", get(file_download))
        .route("/files/live", get(live_file))
        .route("/files/content", put(write_file))
        .route("/files/restore", post(restore_files))
        .route("/packages", get(packages))
        .route("/packages/stats", get(package_stats))
        .route("/packages/:manager/:name", get(package_detail))
        .route("/restore", post(restore))
        .route("/restore/:op", get(restore_status))
        .route("/restore/:op/script", get(restore_script))
        .route("/machines", get(machines))
        .route("/machines/current", get(current_machine))
        .route("/machines/compare", get(compare_machines))
        .route("/machines/:id", get(machine))
        .route("/machines/:id/snapshots", get(machine_snapshots))
        .route("/machines/:id/packages", get(machine_packages))
        .route("/sync/trigger", post(sync_trigger))
        .route("/sync/status", get(sync_status))
        .route("/sync/test", post(sync_test))
        .route("/settings", get(get_settings).put(put_settings))
        .route("/settings/reset", post(reset_settings))
        .route("/vault/status", get(vault_status))
        .route("/vault/unlock", post(vault_unlock))
        .route("/vault/lock", post(vault_lock))
        .route("/vault/secrets", get(vault_list).post(vault_add))
        .route("/vault/secrets/:id", delete(vault_remove))
        .route("/vault/secrets/:id/restore", post(vault_restore))
        .route("/vault/audit", get(vault_audit))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth));

    Router::new()
        .route("/health", get(health))
        .route("/ws", get(ws))
        .nest("/api/v1", api)
        .fallback(|| async { ApiError(StatusCode::NOT_FOUND, "no such endpoint".into()) })
        .layer(cors)
        .with_state(state)
}

// ---------------------------------------------------------------- handlers

async fn health(State(st): State<AppState>) -> Json<Value> {
    Json(json!({
        "status": "ok",
        "version": crate::engine::VERSION,
        "hostname": st.engine.machine_name(),
        "machine_id": st.engine.machine_id(),
    }))
}

async fn status(State(st): State<AppState>) -> R<Status> {
    ok(st.engine.status())
}
async fn metrics(State(st): State<AppState>) -> R<DashboardMetrics> {
    ok(st.engine.metrics())
}

#[derive(Deserialize)]
struct LimitQ {
    limit: Option<usize>,
}
async fn activity(State(st): State<AppState>, Query(q): Query<LimitQ>) -> R<Vec<ActivityEvent>> {
    ok(st.engine.activity(q.limit.unwrap_or(20).min(500)))
}

#[derive(Deserialize)]
struct RangeQ {
    range: Option<String>,
}
async fn charts(State(st): State<AppState>, Query(q): Query<RangeQ>) -> R<Vec<ChartData>> {
    ok(st.engine.charts(q.range.as_deref().unwrap_or("7d")))
}

#[derive(Deserialize)]
struct MachineQ {
    machine: Option<String>,
}
async fn list_snapshots(State(st): State<AppState>, Query(q): Query<MachineQ>) -> R<Vec<Snapshot>> {
    ok(st.engine.snapshots(
        q.machine
            .as_deref()
            .filter(|m| !m.is_empty() && *m != "all"),
    ))
}

#[derive(Deserialize, Default)]
struct CreateSnapshotReq {
    message: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
}
async fn create_snapshot(
    State(st): State<AppState>,
    Body2(b): Body2<CreateSnapshotReq>,
) -> Result<Created<Snapshot>, ApiError> {
    Ok(Created(st.engine.create_snapshot(b.message, b.tags).await?))
}

async fn get_snapshot(State(st): State<AppState>, Path(id): Path<String>) -> R<Snapshot> {
    ok(st.engine.snapshot(&id)?)
}
async fn delete_snapshot(State(st): State<AppState>, Path(id): Path<String>) -> R<Value> {
    st.engine.delete_snapshot(&id)?;
    ok(Value::Null)
}
async fn diff(
    State(st): State<AppState>,
    Path((a, b)): Path<(String, String)>,
) -> R<SnapshotComparison> {
    ok(st.engine.diff(&a, &b)?)
}
async fn file_tree(State(st): State<AppState>, Path(id): Path<String>) -> R<Vec<FileTreeNode>> {
    ok(st.engine.file_tree(&id)?)
}

#[derive(Deserialize)]
struct PathQ {
    path: String,
}
async fn file_content(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<PathQ>,
) -> R<FileContent> {
    ok(st.engine.file_content(&id, &q.path)?)
}
async fn file_history(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<PathQ>,
) -> R<Vec<FileHistoryEntry>> {
    ok(st.engine.file_history(&id, &q.path)?)
}
async fn file_download(
    State(st): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<PathQ>,
) -> Result<Response, ApiError> {
    let bytes = st.engine.file_bytes(&id, &q.path)?;
    let name: String = q
        .path
        .rsplit('/')
        .next()
        .unwrap_or("file")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "._-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    let name = if name == "dconf:" || name.is_empty() {
        "dconf-settings.ini".to_string()
    } else {
        name
    };
    let mut h = HeaderMap::new();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    h.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{name}\"")).unwrap(),
    );
    Ok((h, Body::from(bytes)).into_response())
}
async fn live_file(State(st): State<AppState>, Query(q): Query<PathQ>) -> R<FileContent> {
    ok(st.engine.live_file(&q.path)?)
}

#[derive(Deserialize)]
struct WriteFileReq {
    path: String,
    content: String,
}
async fn write_file(State(st): State<AppState>, Body2(b): Body2<WriteFileReq>) -> R<Value> {
    st.engine.write_live_file(&b.path, &b.content)?;
    ok(Value::Null)
}

#[derive(Deserialize)]
struct RestoreFilesReq {
    snapshot_id: String,
    paths: Vec<String>,
    #[serde(default = "yes")]
    create_backups: bool,
}
fn yes() -> bool {
    true
}
async fn restore_files(State(st): State<AppState>, Body2(b): Body2<RestoreFilesReq>) -> R<Value> {
    if b.paths.is_empty() {
        return Err(ApiError::bad("choose at least one file"));
    }
    let (restored, backup_dir) =
        st.engine
            .restore_files(&b.snapshot_id, &b.paths, b.create_backups)?;
    ok(json!({ "restored": restored, "backup_dir": backup_dir }))
}

#[derive(Deserialize)]
struct PackagesQ {
    snapshot_id: Option<String>,
    manager: Option<String>,
    search: Option<String>,
}
async fn packages(State(st): State<AppState>, Query(q): Query<PackagesQ>) -> R<Vec<Package>> {
    ok(st.engine.packages(
        q.snapshot_id.as_deref(),
        q.manager.as_deref().filter(|m| *m != "all"),
        q.search.as_deref(),
    )?)
}
async fn package_stats(State(st): State<AppState>) -> R<PackageStats> {
    ok(st.engine.package_stats())
}
async fn package_detail(
    State(st): State<AppState>,
    Path((m, n)): Path<(String, String)>,
) -> R<PackageDetail> {
    ok(st.engine.package_detail(&m, &n)?)
}

#[derive(Deserialize)]
struct RestoreReq {
    snapshot_id: String,
    #[serde(default = "yes")]
    restore_files: bool,
    #[serde(default = "yes")]
    restore_packages: bool,
    #[serde(default)]
    dry_run: bool,
    #[serde(default = "yes")]
    create_backups: bool,
}
async fn restore(State(st): State<AppState>, Body2(b): Body2<RestoreReq>) -> R<RestorePlan> {
    ok(st
        .engine
        .restore(
            &b.snapshot_id,
            b.restore_files,
            b.restore_packages,
            b.dry_run,
            b.create_backups,
        )
        .await?)
}
async fn restore_status(State(st): State<AppState>, Path(op): Path<String>) -> R<RestorePlan> {
    ok(st.engine.restore_plan(&op)?)
}
async fn restore_script(
    State(st): State<AppState>,
    Path(op): Path<String>,
) -> Result<Response, ApiError> {
    let plan = st.engine.restore_plan(&op)?;
    let mut h = HeaderMap::new();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/x-shellscript; charset=utf-8"),
    );
    h.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!(
            "attachment; filename=\"uds-restore-{}.sh\"",
            plan.snapshot_id
        ))
        .unwrap(),
    );
    Ok((h, plan.script).into_response())
}

async fn machines(State(st): State<AppState>) -> R<Vec<Machine>> {
    ok(st.engine.machines())
}
async fn current_machine(State(st): State<AppState>) -> R<Machine> {
    ok(st.engine.machine(st.engine.machine_id())?)
}
async fn machine(State(st): State<AppState>, Path(id): Path<String>) -> R<Machine> {
    ok(st.engine.machine(&id)?)
}
async fn machine_snapshots(State(st): State<AppState>, Path(id): Path<String>) -> R<Vec<Snapshot>> {
    ok(st.engine.snapshots(Some(&id)))
}
async fn machine_packages(State(st): State<AppState>, Path(id): Path<String>) -> R<Vec<Package>> {
    ok(st
        .engine
        .latest(Some(&id))
        .map(|m| m.packages)
        .unwrap_or_default())
}

#[derive(Deserialize)]
struct CompareQ {
    a: String,
    b: String,
}
async fn compare_machines(
    State(st): State<AppState>,
    Query(q): Query<CompareQ>,
) -> R<MachineComparison> {
    ok(st.engine.compare_machines(&q.a, &q.b)?)
}

async fn sync_trigger(State(st): State<AppState>) -> R<SyncResult> {
    ok(st.engine.sync().await?)
}
async fn sync_status(State(st): State<AppState>) -> R<SyncStatus> {
    ok(st.engine.sync_status())
}
#[derive(Deserialize)]
struct SyncTestReq {
    remote_url: Option<String>,
}
async fn sync_test(State(st): State<AppState>, Body2(b): Body2<SyncTestReq>) -> R<Value> {
    let url = b
        .remote_url
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| st.engine.settings().sync.git_remote_url);
    match st.engine.test_remote(&url).await {
        Ok(msg) => ok(json!({ "ok": true, "message": msg })),
        Err(e) => ok(json!({ "ok": false, "message": format!("{e:#}") })),
    }
}

async fn get_settings(State(st): State<AppState>) -> R<crate::config::Settings> {
    ok(st.engine.settings().redacted())
}
async fn put_settings(
    State(st): State<AppState>,
    Body2(b): Body2<Value>,
) -> R<crate::config::Settings> {
    if !b.is_object() {
        return Err(ApiError::bad("settings must be a JSON object"));
    }
    ok(st.engine.update_settings(&b)?)
}
async fn reset_settings(State(st): State<AppState>) -> R<crate::config::Settings> {
    ok(st.engine.reset_settings()?)
}

fn vault_status_of(e: &Engine) -> crate::vault::VaultStatus {
    let method = e.settings().vault.encryption_method;
    let mut s = e.vault_session.lock().unwrap();
    e.vault().status(&mut s, &method)
}
async fn vault_status(State(st): State<AppState>) -> R<crate::vault::VaultStatus> {
    ok(vault_status_of(&st.engine))
}
#[derive(Deserialize)]
struct UnlockReq {
    passphrase: String,
}
async fn vault_unlock(
    State(st): State<AppState>,
    Body2(b): Body2<UnlockReq>,
) -> R<crate::vault::VaultStatus> {
    let e = st.engine.clone();
    // Argon2 is deliberately slow: keep it off the async workers.
    tokio::task::spawn_blocking(move || {
        let mut s = e.vault_session.lock().unwrap();
        e.vault().unlock(&mut s, &b.passphrase)
    })
    .await
    .map_err(|e| ApiError::bad(e.to_string()))??;
    ok(vault_status_of(&st.engine))
}
async fn vault_lock(State(st): State<AppState>) -> R<crate::vault::VaultStatus> {
    {
        let mut s = st.engine.vault_session.lock().unwrap();
        st.engine.vault().lock(&mut s);
    }
    ok(vault_status_of(&st.engine))
}
async fn vault_list(State(st): State<AppState>) -> R<Vec<crate::vault::VaultSecret>> {
    ok(st.engine.vault().list())
}
#[derive(Deserialize)]
struct AddSecretReq {
    name: String,
    category: Option<String>,
    file_path: String,
}
async fn vault_add(
    State(st): State<AppState>,
    Body2(b): Body2<AddSecretReq>,
) -> Result<Created<crate::vault::VaultSecret>, ApiError> {
    let mut s = st.engine.vault_session.lock().unwrap();
    Ok(Created(st.engine.vault().add(
        &mut s,
        &b.name,
        b.category.as_deref(),
        &b.file_path,
    )?))
}
async fn vault_remove(State(st): State<AppState>, Path(id): Path<String>) -> R<Value> {
    {
        let mut s = st.engine.vault_session.lock().unwrap();
        st.engine.vault().require_unlocked(&mut s)?;
    }
    st.engine.vault().remove(&id)?;
    ok(Value::Null)
}
async fn vault_restore(State(st): State<AppState>, Path(id): Path<String>) -> R<Value> {
    let mut s = st.engine.vault_session.lock().unwrap();
    let path = st.engine.vault().restore(&mut s, &id)?;
    ok(json!({ "path": path }))
}
async fn vault_audit(State(st): State<AppState>) -> R<Vec<crate::vault::AuditEntry>> {
    ok(st.engine.vault().audit_log(200))
}

// ---------------------------------------------------------------- websocket

#[derive(Deserialize)]
struct WsQ {
    token: Option<String>,
}

async fn ws(State(st): State<AppState>, Query(q): Query<WsQ>, up: WebSocketUpgrade) -> Response {
    if !token_matches(&st.token, q.token.as_deref().unwrap_or("")) {
        return ApiError(StatusCode::UNAUTHORIZED, "missing or wrong token".into()).into_response();
    }
    up.on_upgrade(move |socket| ws_session(st.engine, socket))
}

fn frame(kind: &str, data: Value) -> Message {
    Message::Text(json!({ "type": kind, "data": data, "timestamp": Utc::now() }).to_string())
}

async fn ws_session(engine: SharedEngine, mut socket: WebSocket) {
    let mut rx = engine.events.subscribe();
    if socket
        .send(frame("connection_status", json!({ "connected": true, "machine_id": engine.machine_id(), "version": crate::engine::VERSION })))
        .await
        .is_err()
    {
        return;
    }
    let _ = socket
        .send(frame("system_status", json!({ "status": engine.status() })))
        .await;
    let mut tick = tokio::time::interval(Duration::from_secs(30));
    tick.tick().await;
    loop {
        tokio::select! {
            ev = rx.recv() => match ev {
                Ok(ev) => {
                    let text = serde_json::to_string(&ev).unwrap_or_default();
                    if socket.send(Message::Text(text)).await.is_err() { break; }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(_) => break,
            },
            _ = tick.tick() => {
                if socket.send(frame("system_status", json!({ "status": engine.status() }))).await.is_err() { break; }
            }
            msg = socket.recv() => match msg {
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(Message::Ping(p))) => { let _ = socket.send(Message::Pong(p)).await; }
                Some(Ok(Message::Text(t))) if t.contains("\"ping\"") => {
                    let _ = socket.send(frame("pong", json!({}))).await;
                }
                _ => {}
            }
        }
    }
}

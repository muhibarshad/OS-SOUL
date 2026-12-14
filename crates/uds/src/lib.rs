//! UDS (OS Soul Transporter): capture a Linux developer environment
//! (packages, dotfiles, desktop settings, secrets), sync it between machines
//! through a git repository, and restore it anywhere.

pub mod api;
pub mod capture;
pub mod config;
pub mod engine;
pub mod model;
pub mod store;
pub mod sync;
pub mod vault;
pub mod watcher;

use anyhow::Result;
use config::{set_private, write_atomic, Paths};

/// The API token lives in `$UDS_HOME/token` (mode 600). It is created on first use.
pub fn load_or_create_token(paths: &Paths, rotate: bool) -> Result<String> {
    let f = paths.token_file();
    if !rotate {
        if let Ok(t) = std::fs::read_to_string(&f) {
            let t = t.trim().to_string();
            if t.len() >= 32 {
                return Ok(t);
            }
        }
    }
    use rand::RngCore;
    let mut b = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut b);
    let t = format!("uds_{}", hex::encode(b));
    write_atomic(&f, t.as_bytes())?;
    set_private(&f);
    Ok(t)
}

pub const DEFAULT_ADDR: &str = "127.0.0.1:8888";

pub fn daemon_addr() -> String {
    std::env::var("UDS_ADDR").unwrap_or_else(|_| DEFAULT_ADDR.to_string())
}

/// The hosted dashboard. Override with `UDS_DASHBOARD_URL` or `uds connect --dashboard`.
pub const DEFAULT_DASHBOARD: &str = "https://os-soul-muhibarshad009.vercel.app";

pub fn connect_link(dashboard: &str, daemon_url: &str, token: &str) -> String {
    use base64::Engine as _;
    let payload = serde_json::json!({ "url": daemon_url, "token": token }).to_string();
    let enc = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(payload);
    format!("{}/#connect={enc}", dashboard.trim_end_matches('/'))
}

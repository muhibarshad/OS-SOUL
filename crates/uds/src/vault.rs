//! Encrypted vault for secrets (SSH/GPG keys, cloud credentials).
//! Key: Argon2id(passphrase, salt). Cipher: XChaCha20-Poly1305, one nonce per
//! secret. Only ciphertext is written to the synced repo, so a new machine can
//! pull the vault and unlock it with the same passphrase.

use crate::config::{set_private, write_atomic, Paths};
use crate::store::sha256_hex;
use anyhow::{anyhow, bail, Context, Result};
use argon2::Argon2;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use chrono::{DateTime, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::time::{Duration, Instant};

const CHECK_PLAINTEXT: &[u8] = b"uds-vault-v1";

#[derive(Serialize, Deserialize)]
struct Meta {
    version: u32,
    salt: String,
    check_nonce: String,
    check: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultSecret {
    pub id: String,
    pub name: String,
    pub category: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub metadata: SecretMetadata,
}

#[derive(Serialize, Deserialize)]
struct StoredSecret {
    #[serde(flatten)]
    info: VaultSecret,
    mode: u32,
    nonce: String,
    ciphertext: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultStatus {
    pub is_locked: bool,
    pub initialized: bool,
    pub last_backup: Option<DateTime<Utc>>,
    pub auto_lock_after_minutes: u64,
    pub encryption_method: String,
    pub secret_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: String,
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_name: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub user: String,
}

/// In-memory unlocked state.
#[derive(Default)]
pub struct VaultSession {
    key: Option<[u8; 32]>,
    last_used: Option<Instant>,
}

pub struct Vault<'a> {
    pub paths: &'a Paths,
    pub auto_lock: Duration,
}

fn derive_key(passphrase: &str, salt: &[u8]) -> Result<[u8; 32]> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|e| anyhow!("key derivation failed: {e}"))?;
    Ok(key)
}

fn encrypt(key: &[u8; 32], plain: &[u8]) -> Result<(String, String)> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
    let ct = cipher
        .encrypt(&nonce, plain)
        .map_err(|_| anyhow!("encryption failed"))?;
    Ok((B64.encode(nonce), B64.encode(ct)))
}

fn decrypt(key: &[u8; 32], nonce_b64: &str, ct_b64: &str) -> Result<Vec<u8>> {
    let nonce = B64.decode(nonce_b64)?;
    if nonce.len() != 24 {
        bail!("bad nonce");
    }
    let cipher = XChaCha20Poly1305::new(key.into());
    cipher
        .decrypt(XNonce::from_slice(&nonce), B64.decode(ct_b64)?.as_ref())
        .map_err(|_| anyhow!("wrong passphrase or corrupted vault"))
}

fn classify(content: &[u8], path: &str) -> (String, Option<String>) {
    let text = String::from_utf8_lossy(content);
    if text.contains("OPENSSH PRIVATE KEY")
        || text.contains("RSA PRIVATE KEY")
        || path.contains("/.ssh/")
    {
        let kt = if text.contains("ssh-ed25519") || path.contains("ed25519") {
            "ed25519"
        } else {
            "ssh"
        };
        ("ssh_key".into(), Some(kt.into()))
    } else if text.contains("PGP PRIVATE KEY") || path.contains(".gnupg") {
        ("gpg_key".into(), Some("pgp".into()))
    } else if path.contains(".aws")
        || path.contains("gcloud")
        || path.contains(".azure")
        || path.contains(".kube")
    {
        ("cloud_credential".into(), None)
    } else {
        ("custom".into(), None)
    }
}

impl<'a> Vault<'a> {
    fn meta_path(&self) -> std::path::PathBuf {
        self.paths.vault().join("meta.json")
    }
    fn secret_path(&self, id: &str) -> Result<std::path::PathBuf> {
        if !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') || id.is_empty() {
            bail!("bad secret id");
        }
        Ok(self
            .paths
            .vault()
            .join("secrets")
            .join(format!("{id}.json")))
    }

    pub fn initialized(&self) -> bool {
        self.meta_path().exists()
    }

    fn read_meta(&self) -> Result<Meta> {
        Ok(serde_json::from_str(&std::fs::read_to_string(
            self.meta_path(),
        )?)?)
    }

    pub fn audit(&self, action: &str, secret: Option<&VaultSecret>) {
        let entry = AuditEntry {
            id: format!("a_{}", &uuid::Uuid::new_v4().simple().to_string()[..10]),
            action: action.into(),
            secret_id: secret.map(|s| s.id.clone()),
            secret_name: secret.map(|s| s.name.clone()),
            timestamp: Utc::now(),
            user: std::env::var("USER").unwrap_or_else(|_| "local".into()),
        };
        let file = self.paths.data.join("vault_audit.jsonl");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file)
        {
            let _ = writeln!(f, "{}", serde_json::to_string(&entry).unwrap_or_default());
            set_private(&file);
        }
    }

    pub fn audit_log(&self, limit: usize) -> Vec<AuditEntry> {
        let raw =
            std::fs::read_to_string(self.paths.data.join("vault_audit.jsonl")).unwrap_or_default();
        let mut v: Vec<AuditEntry> = raw
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        v.reverse();
        v.truncate(limit);
        v
    }

    /// Check the passphrase (or set it on first use) and unlock the session.
    pub fn unlock(&self, session: &mut VaultSession, passphrase: &str) -> Result<()> {
        if passphrase.chars().count() < 8 {
            bail!("passphrase must be at least 8 characters");
        }
        let key = if self.initialized() {
            let meta = self.read_meta()?;
            let key = derive_key(passphrase, &B64.decode(&meta.salt)?)?;
            if decrypt(&key, &meta.check_nonce, &meta.check)
                .ok()
                .as_deref()
                != Some(CHECK_PLAINTEXT)
            {
                self.audit("unlock_failed", None);
                bail!("wrong passphrase");
            }
            key
        } else {
            let mut salt = [0u8; 16];
            rand::thread_rng().fill_bytes(&mut salt);
            let key = derive_key(passphrase, &salt)?;
            let (check_nonce, check) = encrypt(&key, CHECK_PLAINTEXT)?;
            let meta = Meta {
                version: 1,
                salt: B64.encode(salt),
                check_nonce,
                check,
            };
            write_atomic(
                &self.meta_path(),
                serde_json::to_string_pretty(&meta)?.as_bytes(),
            )?;
            key
        };
        session.key = Some(key);
        session.last_used = Some(Instant::now());
        self.audit("unlock", None);
        Ok(())
    }

    pub fn lock(&self, session: &mut VaultSession) {
        if session.key.is_some() {
            self.audit("lock", None);
        }
        session.key = None;
        session.last_used = None;
    }

    /// Auto-lock after inactivity. Returns the key if still unlocked.
    fn key(&self, session: &mut VaultSession) -> Result<[u8; 32]> {
        self.expire(session);
        let key = session.key.context("vault is locked")?;
        session.last_used = Some(Instant::now());
        Ok(key)
    }

    pub fn require_unlocked(&self, session: &mut VaultSession) -> Result<()> {
        self.key(session).map(|_| ())
    }

    pub fn expire(&self, session: &mut VaultSession) {
        if let Some(t) = session.last_used {
            if t.elapsed() > self.auto_lock {
                self.lock(session);
            }
        }
    }

    pub fn status(&self, session: &mut VaultSession, encryption_method: &str) -> VaultStatus {
        self.expire(session);
        let secrets = self.list();
        VaultStatus {
            is_locked: session.key.is_none(),
            initialized: self.initialized(),
            last_backup: secrets.iter().map(|s| s.updated_at).max(),
            auto_lock_after_minutes: self.auto_lock.as_secs() / 60,
            encryption_method: encryption_method.into(),
            secret_count: secrets.len(),
        }
    }

    pub fn list(&self) -> Vec<VaultSecret> {
        let mut out: Vec<VaultSecret> = std::fs::read_dir(self.paths.vault().join("secrets"))
            .map(|rd| {
                rd.flatten()
                    .filter_map(|e| std::fs::read_to_string(e.path()).ok())
                    .filter_map(|raw| serde_json::from_str::<StoredSecret>(&raw).ok())
                    .map(|s| s.info)
                    .collect()
            })
            .unwrap_or_default();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    /// Encrypt a file (e.g. `~/.ssh/id_ed25519`) into the vault.
    pub fn add(
        &self,
        session: &mut VaultSession,
        name: &str,
        category: Option<&str>,
        file_path: &str,
    ) -> Result<VaultSecret> {
        let key = self.key(session)?;
        let abs = self.paths.from_display(file_path)?;
        let content = std::fs::read(&abs).with_context(|| format!("reading {file_path}"))?;
        if content.len() > 1024 * 1024 {
            bail!("secret files larger than 1 MB are not supported");
        }
        let (auto_cat, key_type) = classify(&content, file_path);
        let now = Utc::now();
        let info = VaultSecret {
            id: format!("sec_{}", &uuid::Uuid::new_v4().simple().to_string()[..12]),
            name: if name.trim().is_empty() {
                file_path.to_string()
            } else {
                name.trim().to_string()
            },
            category: category
                .filter(|c| !c.is_empty())
                .map(str::to_string)
                .unwrap_or(auto_cat),
            created_at: now,
            updated_at: now,
            metadata: SecretMetadata {
                fingerprint: Some(format!("SHA256:{}", &sha256_hex(&content)[..16])),
                key_type,
                status: Some("active".into()),
                file_path: Some(file_path.to_string()),
            },
        };
        let (nonce, ciphertext) = encrypt(&key, &content)?;
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(&abs)
                .map(|m| m.permissions().mode() & 0o777)
                .unwrap_or(0o600)
        };
        #[cfg(not(unix))]
        let mode = 0o600;
        let stored = StoredSecret {
            info: info.clone(),
            mode,
            nonce,
            ciphertext,
        };
        write_atomic(
            &self.secret_path(&info.id)?,
            serde_json::to_string_pretty(&stored)?.as_bytes(),
        )?;
        self.audit("add", Some(&info));
        Ok(info)
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        let path = self.secret_path(id)?;
        let info = self
            .list()
            .into_iter()
            .find(|s| s.id == id)
            .context("secret not found")?;
        std::fs::remove_file(path)?;
        self.audit("remove", Some(&info));
        Ok(())
    }

    /// Decrypt a secret back to its original path with private permissions.
    pub fn restore(&self, session: &mut VaultSession, id: &str) -> Result<String> {
        let key = self.key(session)?;
        let stored: StoredSecret = serde_json::from_str(
            &std::fs::read_to_string(self.secret_path(id)?).context("secret not found")?,
        )?;
        let plain = decrypt(&key, &stored.nonce, &stored.ciphertext)?;
        let display = stored
            .info
            .metadata
            .file_path
            .clone()
            .context("secret has no path")?;
        let abs = self.paths.from_display(&display)?;
        if let Some(parent) = abs.parent() {
            std::fs::create_dir_all(parent)?;
            #[cfg(unix)]
            if parent.ends_with(".ssh") || parent.ends_with(".gnupg") {
                set_private(parent);
            }
        }
        write_atomic(&abs, &plain)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = (stored.mode & 0o700).max(0o600);
            std::fs::set_permissions(&abs, std::fs::Permissions::from_mode(mode))?;
        }
        self.audit("export", Some(&stored.info));
        Ok(display)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_round_trip_and_wrong_passphrase() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        std::fs::create_dir_all(home.join(".ssh")).unwrap();
        std::fs::write(
            home.join(".ssh/id_ed25519"),
            "-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n",
        )
        .unwrap();
        let paths = Paths::new(tmp.path().join("data"), home.clone());
        paths.ensure().unwrap();
        let v = Vault {
            paths: &paths,
            auto_lock: Duration::from_secs(600),
        };
        let mut s = VaultSession::default();
        assert!(
            v.add(&mut s, "k", None, "~/.ssh/id_ed25519").is_err(),
            "locked vault refuses add"
        );
        v.unlock(&mut s, "correct horse battery").unwrap();
        let sec = v
            .add(&mut s, "laptop key", None, "~/.ssh/id_ed25519")
            .unwrap();
        assert_eq!(sec.category, "ssh_key");
        // ciphertext on disk does not contain the key
        let raw = std::fs::read_to_string(
            paths
                .vault()
                .join("secrets")
                .join(format!("{}.json", sec.id)),
        )
        .unwrap();
        assert!(!raw.contains("OPENSSH"));
        std::fs::remove_file(home.join(".ssh/id_ed25519")).unwrap();
        v.lock(&mut s);
        assert!(v.unlock(&mut s, "wrong passphrase!").is_err());
        v.unlock(&mut s, "correct horse battery").unwrap();
        v.restore(&mut s, &sec.id).unwrap();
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
    }
}

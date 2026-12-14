//! Git sync of the shared repo. Each machine only writes under
//! `machines/<its id>/`, and file blobs are content-addressed, so two machines
//! pushing at the same time merge without conflicts.

use crate::config::{GitCredentials, Settings};
use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use std::path::Path;
use std::process::{Command, Output};

pub struct Git<'a> {
    pub repo: &'a Path,
    pub creds: &'a GitCredentials,
}

fn redact(s: &str) -> String {
    // Hide credentials that git may echo back inside URLs.
    let mut out = String::new();
    for word in s.split_inclusive(char::is_whitespace) {
        if let Some(i) = word.find("://") {
            if let Some(at) = word[i + 3..].find('@') {
                out.push_str(&word[..i + 3]);
                out.push_str("***");
                out.push_str(&word[i + 3 + at..]);
                continue;
            }
        }
        out.push_str(word);
    }
    out
}

impl<'a> Git<'a> {
    fn base(&self) -> Command {
        let mut c = Command::new("git");
        c.current_dir(self.repo)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_ASKPASS", "true")
            .arg("-c")
            .arg("core.quotepath=off");
        match self.creds.kind.as_str() {
            "https" => {
                if let Some(tok) = self.creds.https_token.as_deref().filter(|t| !t.is_empty()) {
                    let basic = B64.encode(format!("x-access-token:{tok}"));
                    c.arg("-c")
                        .arg(format!("http.extraHeader=Authorization: Basic {basic}"));
                }
            }
            _ => {
                if let Some(key) = self.creds.ssh_key_path.as_deref().filter(|k| !k.is_empty()) {
                    let key = key.replace('~', &std::env::var("HOME").unwrap_or_default());
                    c.env(
                        "GIT_SSH_COMMAND",
                        format!("ssh -i '{}' -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=accept-new", key.replace('\'', "")),
                    );
                } else {
                    c.env(
                        "GIT_SSH_COMMAND",
                        "ssh -o BatchMode=yes -o StrictHostKeyChecking=accept-new",
                    );
                }
            }
        }
        c
    }

    pub fn run(&self, args: &[&str]) -> Result<Output> {
        let out = self
            .base()
            .args(args)
            .output()
            .context("git is not installed")?;
        Ok(out)
    }

    pub fn ok(&self, args: &[&str]) -> Result<String> {
        let out = self.run(args)?;
        if !out.status.success() {
            bail!(
                "git {} failed: {}",
                args.first().copied().unwrap_or(""),
                redact(String::from_utf8_lossy(&out.stderr).trim())
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    pub fn init(&self, machine_name: &str) -> Result<()> {
        if !self.repo.join(".git").exists() {
            self.ok(&["init", "-q", "-b", "main"])?;
        }
        if self.ok(&["config", "user.email"]).is_err() {
            self.ok(&["config", "user.email", "uds@localhost"])?;
        }
        self.ok(&["config", "user.name", &format!("uds ({machine_name})")])?;
        std::fs::write(
            self.repo.join(".gitattributes"),
            "objects/** -diff -merge binary\n",
        )?;
        Ok(())
    }

    /// Commit everything. Returns the new commit hash if there was something to commit.
    pub fn commit_all(&self, message: &str) -> Result<Option<String>> {
        self.ok(&["add", "-A"])?;
        let dirty = !self.run(&["diff", "--cached", "--quiet"])?.status.success();
        let has_head = self
            .run(&["rev-parse", "--verify", "-q", "HEAD"])?
            .status
            .success();
        if !dirty && has_head {
            return Ok(None);
        }
        self.ok(&["commit", "-q", "--allow-empty", "-m", message])?;
        Ok(Some(self.ok(&["rev-parse", "--short", "HEAD"])?))
    }

    pub fn head(&self) -> Option<String> {
        self.ok(&["rev-parse", "--short", "HEAD"]).ok()
    }

    pub fn set_remote(&self, url: &str) -> Result<()> {
        if self.run(&["remote", "get-url", "origin"])?.status.success() {
            self.ok(&["remote", "set-url", "origin", url])?;
        } else {
            self.ok(&["remote", "add", "origin", url])?;
        }
        Ok(())
    }

    /// fetch + merge + push. Returns (pulled, pushed).
    pub fn pull_push(&self, settings: &Settings) -> Result<(bool, bool)> {
        self.ok(&["fetch", "-q", "origin"])?;
        let remote_exists = self
            .run(&["rev-parse", "--verify", "-q", "origin/main"])?
            .status
            .success();
        let mut pulled = false;
        if remote_exists {
            let before = self.head();
            let mut args = vec!["merge", "--no-edit", "-q", "--allow-unrelated-histories"];
            match settings.sync.conflict_resolution.as_str() {
                "remote_wins" => args.extend(["-X", "theirs"]),
                "local_wins" => args.extend(["-X", "ours"]),
                _ => {}
            }
            args.push("origin/main");
            let out = self.run(&args)?;
            if !out.status.success() {
                let _ = self.run(&["merge", "--abort"]);
                bail!(
                    "merge conflict with the remote; set conflict resolution to remote wins or local wins, or resolve it in {}",
                    self.repo.display()
                );
            }
            pulled = before != self.head();
        }
        let (ahead, _) = self.ahead_behind();
        let mut pushed = false;
        if ahead > 0 || !remote_exists {
            self.ok(&["push", "-q", "-u", "origin", "main"])?;
            pushed = true;
        }
        Ok((pulled, pushed))
    }

    pub fn ahead_behind(&self) -> (u32, u32) {
        let Ok(out) = self.ok(&["rev-list", "--left-right", "--count", "main...origin/main"])
        else {
            return (0, 0);
        };
        let mut it = out.split_whitespace().filter_map(|n| n.parse().ok());
        (it.next().unwrap_or(0), it.next().unwrap_or(0))
    }

    /// Check that the remote is reachable with the current credentials.
    pub fn test_remote(&self, url: &str) -> Result<String> {
        let out = self.run(&["ls-remote", "--heads", url])?;
        if out.status.success() {
            let heads = String::from_utf8_lossy(&out.stdout).lines().count();
            Ok(if heads == 0 {
                "Connected. The remote is empty, the first sync will push to it.".into()
            } else {
                format!("Connected. The remote has {heads} branch(es).")
            })
        } else {
            bail!("{}", redact(String::from_utf8_lossy(&out.stderr).trim()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redacts_url_credentials() {
        assert_eq!(
            redact("fatal: https://user:pw@github.com/x"),
            "fatal: https://***@github.com/x"
        );
        assert_eq!(redact("no url here"), "no url here");
    }
}

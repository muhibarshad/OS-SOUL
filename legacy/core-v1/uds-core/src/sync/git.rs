//! Git operations for UDS synchronization

use crate::error::{UdsError, UdsResult};
use git2::{Repository, Status, StatusOptions};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use chrono::{DateTime, Utc};

/// Git repository wrapper
pub struct GitSync {
    repository: Option<Repository>,
    repo_path: PathBuf,
}

/// Git status information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitStatus {
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub deleted: Vec<String>,
    pub renamed: Vec<String>,
    pub untracked: Vec<String>,
    pub is_clean: bool,
}

/// Git commit information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitCommit {
    pub hash: String,
    pub message: String,
    pub author: String,
    pub timestamp: DateTime<Utc>,
    pub files_changed: usize,
}

impl GitSync {
    pub fn new(repo_path: PathBuf) -> UdsResult<Self> {
        let repository = if repo_path.exists() {
            Repository::open(&repo_path).ok()
        } else {
            None
        };
        Ok(Self { repository, repo_path })
    }

    pub async fn init(&self) -> UdsResult<()> {
        if self.repository.is_some() {
            return Err(UdsError::Git("Repository already exists".to_string()));
        }

        std::fs::create_dir_all(&self.repo_path)
            .map_err(|e| UdsError::Io(format!("Failed to create directory: {}", e)))?;

        let repo = Repository::init(&self.repo_path)
            .map_err(|e| UdsError::Git(format!("Failed to init repo: {}", e)))?;

        self.create_initial_commit(&repo).await?;
        Ok(())
    }

    async fn create_initial_commit(&self, repo: &Repository) -> UdsResult<()> {
        let gitignore_path = self.repo_path.join(".gitignore");
        let gitignore_content = "# UDS Git Ignore\n*.log\n*.tmp\n*.cache\n";
        
        std::fs::write(&gitignore_path, gitignore_content)
            .map_err(|e| UdsError::Io(format!("Failed to create .gitignore: {}", e)))?;

        let mut index = repo.index()
            .map_err(|e| UdsError::Git(format!("Failed to get index: {}", e)))?;
        
        index.add_path(Path::new(".gitignore"))
            .map_err(|e| UdsError::Git(format!("Failed to add .gitignore: {}", e)))?;
        
        index.write()
            .map_err(|e| UdsError::Git(format!("Failed to write index: {}", e)))?;

        let tree_id = index.write_tree()
            .map_err(|e| UdsError::Git(format!("Failed to write tree: {}", e)))?;
        
        let tree = repo.find_tree(tree_id)
            .map_err(|e| UdsError::Git(format!("Failed to find tree: {}", e)))?;

        let signature = self.create_signature()?;
        
        repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            "Initial UDS repository",
            &tree,
            &[],
        )
        .map_err(|e| UdsError::Git(format!("Failed to create commit: {}", e)))?;

        Ok(())
    }

    fn create_signature(&self) -> UdsResult<git2::Signature> {
        let name = std::env::var("USER").unwrap_or_else(|_| "UDS User".to_string());
        let email = std::env::var("EMAIL").unwrap_or_else(|_| "uds@example.com".to_string());
        
        git2::Signature::now(&name, &email)
            .map_err(|e| UdsError::Git(format!("Failed to create signature: {}", e)))
    }

    pub async fn get_status(&self) -> UdsResult<GitStatus> {
        let repo = self.get_repository()?;
        
        let mut status_options = StatusOptions::new();
        status_options.include_untracked(true);

        let statuses = repo.statuses(Some(&mut status_options))
            .map_err(|e| UdsError::Git(format!("Failed to get status: {}", e)))?;

        let mut added = Vec::new();
        let mut modified = Vec::new();
        let mut deleted = Vec::new();
        let mut renamed = Vec::new();
        let mut untracked = Vec::new();

        for entry in statuses.iter() {
            if let Some(path) = entry.path() {
                let path_str = path.to_string_lossy().to_string();
                let status = entry.status();
                
                if status.contains(Status::WT_NEW) {
                    untracked.push(path_str);
                } else if status.contains(Status::INDEX_NEW) {
                    added.push(path_str);
                } else if status.contains(Status::WT_MODIFIED) || status.contains(Status::INDEX_MODIFIED) {
                    modified.push(path_str);
                } else if status.contains(Status::WT_DELETED) || status.contains(Status::INDEX_DELETED) {
                    deleted.push(path_str);
                } else if status.contains(Status::WT_RENAMED) || status.contains(Status::INDEX_RENAMED) {
                    renamed.push(path_str);
                }
            }
        }

        Ok(GitStatus {
            added,
            modified,
            deleted,
            renamed,
            untracked,
            is_clean: added.is_empty() && modified.is_empty() && deleted.is_empty() && renamed.is_empty() && untracked.is_empty(),
        })
    }

    pub async fn commit(&self, message: &str) -> UdsResult<Option<String>> {
        let repo = self.get_repository()?;
        let status = self.get_status().await?;
        
        if status.is_clean {
            return Ok(None);
        }

        // Add all changes
        let mut index = repo.index()
            .map_err(|e| UdsError::Git(format!("Failed to get index: {}", e)))?;

        for path in &status.untracked {
            index.add_path(Path::new(path))
                .map_err(|e| UdsError::Git(format!("Failed to add {}: {}", path, e)))?;
        }

        index.write()
            .map_err(|e| UdsError::Git(format!("Failed to write index: {}", e)))?;

        let tree_id = index.write_tree()
            .map_err(|e| UdsError::Git(format!("Failed to write tree: {}", e)))?;
        
        let tree = repo.find_tree(tree_id)
            .map_err(|e| UdsError::Git(format!("Failed to find tree: {}", e)))?;

        let signature = self.create_signature()?;
        let head = repo.head().ok();
        let parent_commit = head.as_ref()
            .and_then(|h| h.peel_to_commit().ok());

        let commit_id = repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            message,
            &tree,
            &parent_commit.iter().collect::<Vec<_>>(),
        )
        .map_err(|e| UdsError::Git(format!("Failed to create commit: {}", e)))?;

        Ok(Some(commit_id.to_string()))
    }

    pub async fn push(&self, remote_name: &str, branch: &str) -> UdsResult<usize> {
        let repo = self.get_repository()?;
        
        let remote = repo.find_remote(remote_name)
            .map_err(|e| UdsError::Git(format!("Failed to find remote: {}", e)))?;

        // Get the remote URL
        let remote_url = remote.url()
            .map_err(|e| UdsError::Git(format!("Failed to get remote URL: {}", e)))?;

        // Use git command for push (more reliable than git2 for push operations)
        let output = tokio::process::Command::new("git")
            .args(["push", remote_name, branch])
            .current_dir(&self.repo_path)
            .output()
            .await
            .map_err(|e| UdsError::Git(format!("Failed to execute git push: {}", e)))?;

        if !output.status.success() {
            return Err(UdsError::Git(format!("Git push failed: {}", String::from_utf8_lossy(&output.stderr))));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        // Parse the output to get the number of commits pushed
        let commits_pushed = stdout.lines()
            .filter(|line| line.contains("->") || line.contains("Writing objects"))
            .count();

        tracing::info!("Successfully pushed {} commits to {} ({})", commits_pushed, remote_name, branch);
        Ok(commits_pushed)
    }

    pub async fn pull(&self, remote_name: &str, branch: &str) -> UdsResult<usize> {
        let repo = self.get_repository()?;
        
        let remote = repo.find_remote(remote_name)
            .map_err(|e| UdsError::Git(format!("Failed to find remote: {}", e)))?;

        // Use git command for pull (more reliable than git2 for pull operations)
        let output = tokio::process::Command::new("git")
            .args(["pull", remote_name, branch])
            .current_dir(&self.repo_path)
            .output()
            .await
            .map_err(|e| UdsError::Git(format!("Failed to execute git pull: {}", e)))?;

        if !output.status.success() {
            return Err(UdsError::Git(format!("Git pull failed: {}", String::from_utf8_lossy(&output.stderr))));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        // Parse the output to get the number of commits pulled
        let commits_pulled = stdout.lines()
            .filter(|line| line.contains("Fast-forward") || line.contains("Updating"))
            .count();

        tracing::info!("Successfully pulled {} commits from {} ({})", commits_pulled, remote_name, branch);
        Ok(commits_pulled)
    }

    pub async fn get_history(&self, limit: Option<usize>) -> UdsResult<Vec<GitCommit>> {
        let repo = self.get_repository()?;
        
        let mut revwalk = repo.revwalk()
            .map_err(|e| UdsError::Git(format!("Failed to create revwalk: {}", e)))?;
        
        revwalk.push_head()
            .map_err(|e| UdsError::Git(format!("Failed to push HEAD: {}", e)))?;

        let mut commits = Vec::new();
        let mut count = 0;

        for commit_id in revwalk {
            if let Some(limit) = limit {
                if count >= limit {
                    break;
                }
            }

            let commit_id = commit_id
                .map_err(|e| UdsError::Git(format!("Failed to get commit ID: {}", e)))?;
            
            let commit = repo.find_commit(commit_id)
                .map_err(|e| UdsError::Git(format!("Failed to find commit: {}", e)))?;

            let commit_info = GitCommit {
                hash: commit.id().to_string(),
                message: commit.message().unwrap_or("").to_string(),
                author: commit.author().name().unwrap_or("").to_string(),
                timestamp: DateTime::from_timestamp(commit.time().seconds(), 0)
                    .unwrap_or_else(|| Utc::now()),
                files_changed: 0, // TODO: Calculate actual file count
            };

            commits.push(commit_info);
            count += 1;
        }

        Ok(commits)
    }

    pub async fn check_remote(&self, remote_name: &str) -> UdsResult<bool> {
        let repo = self.get_repository()?;
        
        match repo.find_remote(remote_name) {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Add a file to Git staging area
    pub async fn add_file(&self, file_path: &str) -> UdsResult<()> {
        let output = tokio::process::Command::new("git")
            .args(["add", file_path])
            .current_dir(&self.repo_path)
            .output()
            .await
            .map_err(|e| UdsError::Git(format!("Failed to add file: {}", e)))?;

        if !output.status.success() {
            return Err(UdsError::Git(format!("Failed to add file to Git: {}", String::from_utf8_lossy(&output.stderr))));
        }

        tracing::debug!("Added {} to Git staging area", file_path);
        Ok(())
    }

    /// Remove a file from Git
    pub async fn remove_file(&self, file_path: &str) -> UdsResult<()> {
        let output = tokio::process::Command::new("git")
            .args(["rm", file_path])
            .current_dir(&self.repo_path)
            .output()
            .await
            .map_err(|e| UdsError::Git(format!("Failed to remove file: {}", e)))?;

        if !output.status.success() {
            return Err(UdsError::Git(format!("Failed to remove file from Git: {}", String::from_utf8_lossy(&output.stderr))));
        }

        tracing::debug!("Removed {} from Git", file_path);
        Ok(())
    }

    /// Get repository status
    pub async fn repository_status(&self) -> UdsResult<GitStatus> {
        let output = tokio::process::Command::new("git")
            .args(["status", "--porcelain", "--branch"])
            .current_dir(&self.repo_path)
            .output()
            .await
            .map_err(|e| UdsError::Git(format!("Failed to get repository status: {}", e)))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut added = Vec::new();
        let mut modified = Vec::new();
        let mut deleted = Vec::new();
        let mut renamed = Vec::new();
        let mut untracked = Vec::new();

        for line in stdout.lines() {
            if line.starts_with("??") {
                untracked.push(line[2..].to_string());
            } else if line.starts_with("A ") {
                added.push(line[2..].to_string());
            } else if line.starts_with("M ") {
                modified.push(line[2..].to_string());
            } else if line.starts_with("D ") {
                deleted.push(line[2..].to_string());
            } else if line.starts_with("R ") {
                renamed.push(line[2..].to_string());
            }
        }

        let is_clean = added.is_empty() && modified.is_empty() && deleted.is_empty() && renamed.is_empty() && untracked.is_empty();

        Ok(GitStatus {
            added,
            modified,
            deleted,
            renamed,
            untracked,
            is_clean,
        })
    }

    /// Get current branch name
    pub async fn current_branch(&self) -> UdsResult<String> {
        let output = tokio::process::Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(&self.repo_path)
            .output()
            .await
            .map_err(|e| UdsError::Git(format!("Failed to get current branch: {}", e)))?;

        if !output.status.success() {
            return Err(UdsError::Git(format!("Failed to get current branch: {}", String::from_utf8_lossy(&output.stderr))));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.trim().to_string())
    }

    /// Check if repository is clean
    pub async fn is_clean(&self) -> UdsResult<bool> {
        let status = self.repository_status().await?;
        Ok(status.is_clean)
    }

    /// Get repository path
    pub fn repository_path(&self) -> &PathBuf {
        &self.repo_path
    }

    /// Check if repository has uncommitted changes
    pub async fn has_uncommitted_changes(&self) -> UdsResult<bool> {
        let status = self.repository_status().await?;
        Ok(!status.is_clean)
    }

    fn get_repository(&self) -> UdsResult<Repository> {
        if let Some(ref repo) = self.repository {
            Ok(repo.clone())
        } else {
            Repository::open(&self.repo_path)
                .map_err(|e| UdsError::Git(format!("Failed to open repository: {}", e)))
        }
    }

    fn should_exclude_file(&self, path: &Path, exclude_patterns: &[String]) -> bool {
        let path_str = path.to_string_lossy();
        
        for pattern in exclude_patterns {
            if path_str.contains(pattern) {
                return true;
            }
        }
        
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_git_sync_creation() {
        let temp_dir = TempDir::new().unwrap();
        let git_sync = GitSync::new(temp_dir.path().to_path_buf());
        assert!(!git_sync.is_initialized().unwrap());
    }

    #[test]
    fn test_git_status_serialization() {
        let status = GitStatus {
            added: vec!["file1".to_string()],
            modified: vec!["file2".to_string()],
            deleted: vec![],
            renamed: vec![],
            untracked: vec!["file3".to_string()],
            is_clean: false,
        };

        let json = serde_json::to_string(&status).unwrap();
        let parsed: GitStatus = serde_json::from_str(&json).unwrap();
        assert_eq!(status.added, parsed.added);
    }
}

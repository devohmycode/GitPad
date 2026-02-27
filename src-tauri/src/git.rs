use git2::{Repository, StatusOptions, StatusShow};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct GitRepoInfo {
    pub is_repo: bool,
    pub branch: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub has_remote: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub enum GitFileStatus {
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    Ignored,
    Conflicted,
    Staged,
    StagedModified,
    StagedDeleted,
    StagedRenamed,
}

#[derive(Debug, Clone, Serialize)]
pub struct GitStatusResult {
    pub info: GitRepoInfo,
    pub files: HashMap<String, GitFileStatus>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GitLogEntry {
    pub id: String,
    pub summary: String,
    pub author: String,
    pub time: i64,
}

fn open_repo(vault_path: &str) -> Result<Repository, String> {
    Repository::discover(vault_path).map_err(|e| format!("Not a git repository: {}", e))
}

#[tauri::command]
pub fn git_repo_info(vault_path: String) -> Result<GitRepoInfo, String> {
    let repo = match Repository::discover(&vault_path) {
        Ok(r) => r,
        Err(_) => {
            return Ok(GitRepoInfo {
                is_repo: false,
                branch: None,
                ahead: 0,
                behind: 0,
                has_remote: false,
            });
        }
    };

    let branch = repo
        .head()
        .ok()
        .and_then(|h| h.shorthand().map(String::from));

    let has_remote = repo.find_remote("origin").is_ok();

    let (ahead, behind) = if let (Ok(head), true) = (repo.head(), has_remote) {
        if let Some(local_oid) = head.target() {
            let upstream = head
                .resolve()
                .ok()
                .and_then(|r| {
                    let branch_name = r.shorthand()?;
                    repo.find_branch(branch_name, git2::BranchType::Local).ok()
                })
                .and_then(|b| b.upstream().ok())
                .and_then(|u| u.get().target());

            if let Some(remote_oid) = upstream {
                repo.graph_ahead_behind(local_oid, remote_oid)
                    .unwrap_or((0, 0))
            } else {
                (0, 0)
            }
        } else {
            (0, 0)
        }
    } else {
        (0, 0)
    };

    Ok(GitRepoInfo {
        is_repo: true,
        branch,
        ahead: ahead as u32,
        behind: behind as u32,
        has_remote,
    })
}

#[tauri::command]
pub fn git_status(vault_path: String) -> Result<GitStatusResult, String> {
    let info = git_repo_info(vault_path.clone())?;
    if !info.is_repo {
        return Ok(GitStatusResult {
            info,
            files: HashMap::new(),
        });
    }

    let repo = open_repo(&vault_path)?;
    let workdir = repo
        .workdir()
        .ok_or("Bare repository")?
        .to_string_lossy()
        .to_string();

    let mut opts = StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(true)
        .show(StatusShow::IndexAndWorkdir);

    let statuses = repo
        .statuses(Some(&mut opts))
        .map_err(|e| format!("Failed to get status: {}", e))?;

    let mut files: HashMap<String, GitFileStatus> = HashMap::new();

    for entry in statuses.iter() {
        let path = match entry.path() {
            Some(p) => p.to_string(),
            None => continue,
        };

        let s = entry.status();
        let full_path = format!(
            "{}{}",
            workdir.trim_end_matches(['/', '\\']),
            if path.starts_with('/') || path.starts_with('\\') {
                path.clone()
            } else {
                format!("/{}", path)
            }
        );
        // Normalize to forward slashes for consistent matching
        let normalized = full_path.replace('\\', "/");

        let status = if s.is_conflicted() {
            GitFileStatus::Conflicted
        } else if s.is_index_new() {
            GitFileStatus::Staged
        } else if s.is_index_modified() && s.is_wt_modified() {
            GitFileStatus::StagedModified
        } else if s.is_index_modified() {
            GitFileStatus::Staged
        } else if s.is_index_deleted() {
            GitFileStatus::StagedDeleted
        } else if s.is_index_renamed() {
            GitFileStatus::StagedRenamed
        } else if s.is_wt_modified() {
            GitFileStatus::Modified
        } else if s.is_wt_new() {
            GitFileStatus::Untracked
        } else if s.is_wt_deleted() {
            GitFileStatus::Deleted
        } else if s.is_wt_renamed() {
            GitFileStatus::Renamed
        } else if s.is_ignored() {
            GitFileStatus::Ignored
        } else {
            continue;
        };

        files.insert(normalized, status);
    }

    Ok(GitStatusResult { info, files })
}

#[tauri::command]
pub fn git_init(vault_path: String) -> Result<GitRepoInfo, String> {
    Repository::init(&vault_path).map_err(|e| format!("Failed to init repo: {}", e))?;
    git_repo_info(vault_path)
}

#[tauri::command]
pub fn git_stage(vault_path: String, file_paths: Vec<String>) -> Result<(), String> {
    let repo = open_repo(&vault_path)?;
    let workdir = repo
        .workdir()
        .ok_or("Bare repository")?;

    let mut index = repo
        .index()
        .map_err(|e| format!("Failed to get index: {}", e))?;

    for fp in &file_paths {
        let abs_path = Path::new(fp);
        let rel_path = abs_path
            .strip_prefix(workdir)
            .map_err(|_| format!("File not in repo: {}", fp))?;

        if abs_path.exists() {
            index
                .add_path(rel_path)
                .map_err(|e| format!("Failed to stage {}: {}", fp, e))?;
        } else {
            index
                .remove_path(rel_path)
                .map_err(|e| format!("Failed to stage deletion {}: {}", fp, e))?;
        }
    }

    index
        .write()
        .map_err(|e| format!("Failed to write index: {}", e))?;

    Ok(())
}

#[tauri::command]
pub fn git_unstage(vault_path: String, file_paths: Vec<String>) -> Result<(), String> {
    let repo = open_repo(&vault_path)?;
    let workdir = repo
        .workdir()
        .ok_or("Bare repository")?;

    let head_commit = repo.head().ok().and_then(|h| h.peel_to_tree().ok());

    let mut index = repo
        .index()
        .map_err(|e| format!("Failed to get index: {}", e))?;

    for fp in &file_paths {
        let abs_path = Path::new(fp);
        let rel_path = abs_path
            .strip_prefix(workdir)
            .map_err(|_| format!("File not in repo: {}", fp))?;

        if let Some(ref tree) = head_commit {
            // Reset to HEAD version
            if let Ok(entry) = tree.get_path(rel_path) {
                let _ = index.add(&git2::IndexEntry {
                    ctime: git2::IndexTime::new(0, 0),
                    mtime: git2::IndexTime::new(0, 0),
                    dev: 0,
                    ino: 0,
                    mode: entry.filemode() as u32,
                    uid: 0,
                    gid: 0,
                    file_size: 0,
                    id: entry.id(),
                    flags: 0,
                    flags_extended: 0,
                    path: rel_path.to_string_lossy().as_bytes().to_vec(),
                });
            } else {
                // File was newly added, remove from index
                let _ = index.remove_path(rel_path);
            }
        } else {
            // No HEAD yet (first commit), just remove from index
            let _ = index.remove_path(rel_path);
        }
    }

    index
        .write()
        .map_err(|e| format!("Failed to write index: {}", e))?;

    Ok(())
}

#[tauri::command]
pub fn git_commit(vault_path: String, message: String) -> Result<String, String> {
    let repo = open_repo(&vault_path)?;

    let mut index = repo
        .index()
        .map_err(|e| format!("Failed to get index: {}", e))?;

    let tree_oid = index
        .write_tree()
        .map_err(|e| format!("Failed to write tree: {}", e))?;

    let tree = repo
        .find_tree(tree_oid)
        .map_err(|e| format!("Failed to find tree: {}", e))?;

    let sig = repo
        .signature()
        .map_err(|e| format!("Failed to get signature (set user.name and user.email): {}", e))?;

    let parent = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
    let parents: Vec<&git2::Commit> = parent.iter().collect();

    let oid = repo
        .commit(Some("HEAD"), &sig, &sig, &message, &tree, &parents)
        .map_err(|e| format!("Failed to commit: {}", e))?;

    Ok(oid.to_string())
}

#[tauri::command]
pub fn git_log(vault_path: String, max_count: Option<u32>) -> Result<Vec<GitLogEntry>, String> {
    let repo = open_repo(&vault_path)?;
    let mut revwalk = repo
        .revwalk()
        .map_err(|e| format!("Failed to create revwalk: {}", e))?;

    revwalk
        .push_head()
        .map_err(|e| format!("Failed to push HEAD: {}", e))?;

    let limit = max_count.unwrap_or(50) as usize;
    let mut entries = Vec::new();

    for (i, oid) in revwalk.enumerate() {
        if i >= limit {
            break;
        }
        let oid = oid.map_err(|e| format!("Revwalk error: {}", e))?;
        let commit = repo
            .find_commit(oid)
            .map_err(|e| format!("Failed to find commit: {}", e))?;

        entries.push(GitLogEntry {
            id: oid.to_string()[..7].to_string(),
            summary: commit.summary().unwrap_or("").to_string(),
            author: commit.author().name().unwrap_or("Unknown").to_string(),
            time: commit.time().seconds(),
        });
    }

    Ok(entries)
}

#[tauri::command]
pub fn git_diff(vault_path: String, file_path: String) -> Result<String, String> {
    let repo = open_repo(&vault_path)?;
    let workdir = repo.workdir().ok_or("Bare repository")?;

    let abs_path = Path::new(&file_path);
    let rel_path = abs_path
        .strip_prefix(workdir)
        .map_err(|_| "File not in repo".to_string())?;

    let mut opts = git2::DiffOptions::new();
    opts.pathspec(rel_path.to_string_lossy().as_ref());

    let diff = repo
        .diff_index_to_workdir(None, Some(&mut opts))
        .map_err(|e| format!("Failed to get diff: {}", e))?;

    let mut output = String::new();
    diff.print(git2::DiffFormat::Patch, |_delta, _hunk, line| {
        let prefix = match line.origin() {
            '+' => "+",
            '-' => "-",
            ' ' => " ",
            _ => "",
        };
        output.push_str(prefix);
        output.push_str(&String::from_utf8_lossy(line.content()));
        true
    })
    .map_err(|e| format!("Failed to print diff: {}", e))?;

    Ok(output)
}

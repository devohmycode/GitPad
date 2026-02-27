use git2::{Repository, StatusOptions, StatusShow};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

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

#[derive(Debug, Clone, Serialize)]
pub struct DiffContent {
    pub old_content: String,
    pub new_content: String,
    pub file_name: String,
}

#[tauri::command]
pub fn git_diff_contents(vault_path: String, file_path: String) -> Result<DiffContent, String> {
    let repo = open_repo(&vault_path)?;
    let workdir = repo.workdir().ok_or("Bare repository")?;

    // Canonicalize both paths to handle slash differences on Windows
    let abs_path = std::fs::canonicalize(&file_path)
        .unwrap_or_else(|_| PathBuf::from(&file_path));
    let workdir_canon = std::fs::canonicalize(workdir)
        .unwrap_or_else(|_| workdir.to_path_buf());
    let rel_path = abs_path
        .strip_prefix(&workdir_canon)
        .map_err(|_| "File not in repo".to_string())?;
    let file_name = rel_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    // Convert to forward slashes for git tree lookup
    let git_rel_path = rel_path.to_string_lossy().replace('\\', "/");
    let git_path = Path::new(&git_rel_path);

    // Get old content from HEAD
    let old_content = if let Ok(head) = repo.head() {
        if let Ok(tree) = head.peel_to_tree() {
            if let Ok(entry) = tree.get_path(git_path) {
                if let Ok(blob) = repo.find_blob(entry.id()) {
                    String::from_utf8_lossy(blob.content()).to_string()
                } else {
                    String::new()
                }
            } else {
                String::new() // New file, not in HEAD
            }
        } else {
            String::new()
        }
    } else {
        String::new() // No HEAD (initial commit)
    };

    // Get new content from working directory
    let new_content = if abs_path.exists() {
        std::fs::read_to_string(abs_path).unwrap_or_default()
    } else {
        String::new() // Deleted file
    };

    Ok(DiffContent {
        old_content,
        new_content,
        file_name,
    })
}

#[tauri::command]
pub fn git_discard_changes(vault_path: String, file_path: String) -> Result<(), String> {
    let repo = open_repo(&vault_path)?;
    let workdir = repo.workdir().ok_or("Bare repository")?;

    let abs_path = std::fs::canonicalize(&file_path)
        .unwrap_or_else(|_| PathBuf::from(&file_path));
    let workdir_canon = std::fs::canonicalize(workdir)
        .unwrap_or_else(|_| workdir.to_path_buf());
    let rel_path = abs_path
        .strip_prefix(&workdir_canon)
        .map_err(|_| "File not in repo".to_string())?;

    // Check if the file is untracked (not in HEAD) — just delete it
    let git_rel = rel_path.to_string_lossy().replace('\\', "/");
    let in_head = if let Ok(head) = repo.head() {
        if let Ok(tree) = head.peel_to_tree() {
            tree.get_path(Path::new(&git_rel)).is_ok()
        } else {
            false
        }
    } else {
        false
    };

    if !in_head {
        // Untracked file — remove it
        if abs_path.exists() {
            std::fs::remove_file(&abs_path)
                .map_err(|e| format!("Failed to delete file: {}", e))?;
        }
        return Ok(());
    }

    // Tracked file — checkout from HEAD
    repo.checkout_head(Some(
        git2::build::CheckoutBuilder::default()
            .force()
            .path(&git_rel),
    ))
    .map_err(|e| format!("Failed to discard changes: {}", e))?;

    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct BranchInfo {
    pub name: String,
    pub is_current: bool,
    pub is_remote: bool,
}

#[tauri::command]
pub fn git_list_branches(vault_path: String) -> Result<Vec<BranchInfo>, String> {
    let repo = open_repo(&vault_path)?;
    let mut branches = Vec::new();

    let current_branch = repo
        .head()
        .ok()
        .and_then(|h| h.shorthand().map(String::from));

    for branch in repo
        .branches(Some(git2::BranchType::Local))
        .map_err(|e| format!("Failed to list branches: {}", e))?
    {
        let (branch, _) = branch.map_err(|e| format!("Branch error: {}", e))?;
        if let Ok(Some(name)) = branch.name() {
            branches.push(BranchInfo {
                name: name.to_string(),
                is_current: current_branch.as_deref() == Some(name),
                is_remote: false,
            });
        }
    }

    Ok(branches)
}

#[tauri::command]
pub fn git_checkout_branch(vault_path: String, branch_name: String) -> Result<(), String> {
    let repo = open_repo(&vault_path)?;

    let (object, reference) = repo
        .revparse_ext(&branch_name)
        .map_err(|e| format!("Branch not found: {}", e))?;

    repo.checkout_tree(&object, None)
        .map_err(|e| format!("Failed to checkout: {}", e))?;

    if let Some(reference) = reference {
        repo.set_head(reference.name().unwrap_or(&format!("refs/heads/{}", branch_name)))
            .map_err(|e| format!("Failed to set HEAD: {}", e))?;
    } else {
        repo.set_head(&format!("refs/heads/{}", branch_name))
            .map_err(|e| format!("Failed to set HEAD: {}", e))?;
    }

    Ok(())
}

#[tauri::command]
pub fn git_create_branch(vault_path: String, branch_name: String) -> Result<(), String> {
    let repo = open_repo(&vault_path)?;

    let head = repo
        .head()
        .map_err(|e| format!("No HEAD: {}", e))?;
    let commit = head
        .peel_to_commit()
        .map_err(|e| format!("Failed to get commit: {}", e))?;

    repo.branch(&branch_name, &commit, false)
        .map_err(|e| format!("Failed to create branch: {}", e))?;

    Ok(())
}

#[tauri::command]
pub fn git_push(vault_path: String) -> Result<String, String> {
    let repo = open_repo(&vault_path)?;

    let head = repo.head().map_err(|e| format!("No HEAD: {}", e))?;
    let branch_name = head
        .shorthand()
        .ok_or("Cannot determine branch name")?
        .to_string();

    let mut remote = repo
        .find_remote("origin")
        .map_err(|e| format!("No remote 'origin': {}", e))?;

    let refspec = format!("refs/heads/{}:refs/heads/{}", branch_name, branch_name);

    let mut callbacks = git2::RemoteCallbacks::new();
    callbacks.credentials(|_url, username_from_url, allowed_types| {
        if allowed_types.contains(git2::CredentialType::SSH_KEY) {
            git2::Cred::ssh_key_from_agent(username_from_url.unwrap_or("git"))
        } else if allowed_types.contains(git2::CredentialType::USER_PASS_PLAINTEXT) {
            // Try git credential helper
            git2::Cred::credential_helper(
                &repo.config().unwrap(),
                _url,
                username_from_url,
            )
        } else if allowed_types.contains(git2::CredentialType::DEFAULT) {
            git2::Cred::default()
        } else {
            Err(git2::Error::from_str("No suitable credential method"))
        }
    });

    let mut push_opts = git2::PushOptions::new();
    push_opts.remote_callbacks(callbacks);

    remote
        .push(&[&refspec], Some(&mut push_opts))
        .map_err(|e| format!("Push failed: {}", e))?;

    Ok(format!("Pushed to origin/{}", branch_name))
}

#[tauri::command]
pub fn git_pull(vault_path: String) -> Result<String, String> {
    let repo = open_repo(&vault_path)?;

    let head = repo.head().map_err(|e| format!("No HEAD: {}", e))?;
    let branch_name = head
        .shorthand()
        .ok_or("Cannot determine branch name")?
        .to_string();

    let mut remote = repo
        .find_remote("origin")
        .map_err(|e| format!("No remote 'origin': {}", e))?;

    let mut callbacks = git2::RemoteCallbacks::new();
    callbacks.credentials(|_url, username_from_url, allowed_types| {
        if allowed_types.contains(git2::CredentialType::SSH_KEY) {
            git2::Cred::ssh_key_from_agent(username_from_url.unwrap_or("git"))
        } else if allowed_types.contains(git2::CredentialType::USER_PASS_PLAINTEXT) {
            git2::Cred::credential_helper(
                &repo.config().unwrap(),
                _url,
                username_from_url,
            )
        } else if allowed_types.contains(git2::CredentialType::DEFAULT) {
            git2::Cred::default()
        } else {
            Err(git2::Error::from_str("No suitable credential method"))
        }
    });

    let mut fetch_opts = git2::FetchOptions::new();
    fetch_opts.remote_callbacks(callbacks);

    remote
        .fetch(&[&branch_name], Some(&mut fetch_opts), None)
        .map_err(|e| format!("Fetch failed: {}", e))?;

    // Merge: fast-forward if possible
    let fetch_head = repo
        .find_reference("FETCH_HEAD")
        .map_err(|e| format!("No FETCH_HEAD: {}", e))?;
    let fetch_commit = repo
        .reference_to_annotated_commit(&fetch_head)
        .map_err(|e| format!("Failed to get fetch commit: {}", e))?;

    let (analysis, _) = repo
        .merge_analysis(&[&fetch_commit])
        .map_err(|e| format!("Merge analysis failed: {}", e))?;

    if analysis.is_up_to_date() {
        return Ok("Already up to date".to_string());
    }

    if analysis.is_fast_forward() {
        let refname = format!("refs/heads/{}", branch_name);
        let mut reference = repo
            .find_reference(&refname)
            .map_err(|e| format!("Failed to find ref: {}", e))?;
        reference
            .set_target(fetch_commit.id(), "fast-forward pull")
            .map_err(|e| format!("Failed to fast-forward: {}", e))?;
        repo.set_head(&refname)
            .map_err(|e| format!("Failed to set HEAD: {}", e))?;
        repo.checkout_head(Some(git2::build::CheckoutBuilder::default().force()))
            .map_err(|e| format!("Failed to checkout: {}", e))?;
        return Ok("Fast-forwarded".to_string());
    }

    Err("Cannot fast-forward. Please commit or stash your changes first.".to_string())
}

// ─── Conflict Resolution ───

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictHunk {
    pub ours: String,
    pub theirs: String,
    pub ours_label: String,
    pub theirs_label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConflictFileInfo {
    pub file_path: String,
    pub hunks: Vec<ConflictHunk>,
}

#[tauri::command]
pub fn git_parse_conflicts(file_path: String) -> Result<ConflictFileInfo, String> {
    let content = std::fs::read_to_string(&file_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let mut hunks = Vec::new();
    let mut in_conflict = false;
    let mut in_ours = true;
    let mut ours_label = String::new();
    let mut theirs_label = String::new();
    let mut ours_lines: Vec<String> = Vec::new();
    let mut theirs_lines: Vec<String> = Vec::new();

    for line in content.lines() {
        if line.starts_with("<<<<<<<") {
            in_conflict = true;
            in_ours = true;
            ours_label = line.trim_start_matches('<').trim().to_string();
            ours_lines.clear();
            theirs_lines.clear();
        } else if line.starts_with("=======") && in_conflict {
            in_ours = false;
        } else if line.starts_with(">>>>>>>") && in_conflict {
            theirs_label = line.trim_start_matches('>').trim().to_string();
            hunks.push(ConflictHunk {
                ours: ours_lines.join("\n"),
                theirs: theirs_lines.join("\n"),
                ours_label: ours_label.clone(),
                theirs_label: theirs_label.clone(),
            });
            in_conflict = false;
        } else if in_conflict {
            if in_ours {
                ours_lines.push(line.to_string());
            } else {
                theirs_lines.push(line.to_string());
            }
        }
    }

    Ok(ConflictFileInfo {
        file_path,
        hunks,
    })
}

#[tauri::command]
pub fn git_resolve_conflict(
    vault_path: String,
    file_path: String,
    resolved_content: String,
    auto_stage: bool,
) -> Result<(), String> {
    std::fs::write(&file_path, &resolved_content)
        .map_err(|e| format!("Failed to write resolved file: {}", e))?;

    if auto_stage {
        git_stage(vault_path, vec![file_path])?;
    }

    Ok(())
}

// ─── Auto-Sync ───

#[tauri::command]
pub fn git_sync(vault_path: String) -> Result<String, String> {
    let repo = open_repo(&vault_path)?;

    if repo.find_remote("origin").is_err() {
        return Err("No remote 'origin' configured".to_string());
    }

    // Pull first
    let pull_result = git_pull(vault_path.clone());

    match pull_result {
        Ok(pull_msg) => {
            // Check if we need to push
            let info = git_repo_info(vault_path.clone())?;
            if info.ahead > 0 {
                match git_push(vault_path) {
                    Ok(push_msg) => Ok(format!("{}, {}", pull_msg, push_msg)),
                    Err(e) => Ok(format!("{} (push failed: {})", pull_msg, e)),
                }
            } else {
                Ok(pull_msg)
            }
        }
        Err(e) => Err(format!("Sync failed: {}", e)),
    }
}

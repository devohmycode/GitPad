use regex::Regex;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub children: Option<Vec<FileEntry>>,
}

/// List all files/dirs in a vault directory as a tree structure.
/// Skips hidden files/dirs (starting with .) and common ignores.
fn build_tree(dir: &Path, depth: usize) -> Vec<FileEntry> {
    if depth > 10 {
        return vec![];
    }

    let mut entries: Vec<FileEntry> = Vec::new();

    let Ok(read_dir) = fs::read_dir(dir) else {
        return entries;
    };

    let mut items: Vec<_> = read_dir.filter_map(|e| e.ok()).collect();
    items.sort_by(|a, b| {
        let a_is_dir = a.file_type().map(|t| t.is_dir()).unwrap_or(false);
        let b_is_dir = b.file_type().map(|t| t.is_dir()).unwrap_or(false);
        // Dirs first, then alphabetical
        b_is_dir.cmp(&a_is_dir).then_with(|| {
            a.file_name()
                .to_string_lossy()
                .to_lowercase()
                .cmp(&b.file_name().to_string_lossy().to_lowercase())
        })
    });

    for item in items {
        let name = item.file_name().to_string_lossy().to_string();

        // Skip hidden files and common ignores
        if name.starts_with('.')
            || name == "node_modules"
            || name == "target"
            || name == "__pycache__"
        {
            continue;
        }

        let path = item.path();
        let is_dir = path.is_dir();

        let children = if is_dir {
            Some(build_tree(&path, depth + 1))
        } else {
            None
        };

        entries.push(FileEntry {
            name,
            path: path.to_string_lossy().to_string(),
            is_dir,
            children,
        });
    }

    entries
}

#[tauri::command]
pub fn list_vault_files(vault_path: String) -> Result<Vec<FileEntry>, String> {
    let path = PathBuf::from(&vault_path);
    if !path.exists() || !path.is_dir() {
        return Err(format!("Invalid vault path: {}", vault_path));
    }
    Ok(build_tree(&path, 0))
}

#[tauri::command]
pub fn read_file(file_path: String) -> Result<String, String> {
    fs::read_to_string(&file_path).map_err(|e| format!("Failed to read file: {}", e))
}

#[tauri::command]
pub fn write_file(file_path: String, content: String) -> Result<(), String> {
    // Ensure parent directory exists
    if let Some(parent) = Path::new(&file_path).parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create directory: {}", e))?;
    }
    fs::write(&file_path, content).map_err(|e| format!("Failed to write file: {}", e))
}

#[tauri::command]
pub fn create_file(vault_path: String, relative_path: String) -> Result<String, String> {
    let full_path = PathBuf::from(&vault_path).join(&relative_path);
    if full_path.exists() {
        return Err("File already exists".to_string());
    }
    if let Some(parent) = full_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create directory: {}", e))?;
    }
    fs::write(&full_path, "").map_err(|e| format!("Failed to create file: {}", e))?;
    Ok(full_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn create_folder(vault_path: String, relative_path: String) -> Result<String, String> {
    let full_path = PathBuf::from(&vault_path).join(&relative_path);
    fs::create_dir_all(&full_path).map_err(|e| format!("Failed to create folder: {}", e))?;
    Ok(full_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn delete_entry(file_path: String) -> Result<(), String> {
    let path = PathBuf::from(&file_path);
    if path.is_dir() {
        fs::remove_dir_all(&path).map_err(|e| format!("Failed to delete folder: {}", e))
    } else {
        fs::remove_file(&path).map_err(|e| format!("Failed to delete file: {}", e))
    }
}

#[tauri::command]
pub fn rename_entry(old_path: String, new_name: String) -> Result<String, String> {
    let old = PathBuf::from(&old_path);
    let new_path = old
        .parent()
        .ok_or("Invalid path")?
        .join(&new_name);
    fs::rename(&old, &new_path).map_err(|e| format!("Failed to rename: {}", e))?;
    Ok(new_path.to_string_lossy().to_string())
}

// --- Wikilinks ---

#[derive(Debug, Clone, Serialize)]
pub struct LinkEntry {
    pub source_path: String,
    pub source_name: String,
    pub link_target: String,
    pub line_number: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BacklinkEntry {
    pub source_path: String,
    pub source_name: String,
    pub line_number: usize,
    pub context: String,
}

/// Collect all .md files recursively from a directory.
fn collect_md_files(dir: &Path, depth: usize) -> Vec<PathBuf> {
    if depth > 10 {
        return vec![];
    }
    let mut files = Vec::new();
    let Ok(read_dir) = fs::read_dir(dir) else {
        return files;
    };
    for entry in read_dir.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.')
            || name == "node_modules"
            || name == "target"
            || name == "__pycache__"
        {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            files.extend(collect_md_files(&path, depth + 1));
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            files.push(path);
        }
    }
    files
}

/// Resolve a wikilink name to the actual .md file path.
/// Searches for an exact stem match (case-insensitive).
#[tauri::command]
pub fn resolve_wikilink(vault_path: String, link_name: String) -> Option<String> {
    let vault = PathBuf::from(&vault_path);
    let target = link_name.to_lowercase();
    let md_files = collect_md_files(&vault, 0);
    for file in md_files {
        let stem = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if stem == target {
            return Some(file.to_string_lossy().to_string());
        }
    }
    None
}

/// List all .md file stems for autocompletion.
#[tauri::command]
pub fn list_vault_md_files(vault_path: String) -> Result<Vec<String>, String> {
    let vault = PathBuf::from(&vault_path);
    if !vault.exists() || !vault.is_dir() {
        return Err("Invalid vault path".to_string());
    }
    let md_files = collect_md_files(&vault, 0);
    let names: Vec<String> = md_files
        .iter()
        .filter_map(|f| f.file_stem().and_then(|s| s.to_str()).map(|s| s.to_string()))
        .collect();
    Ok(names)
}

/// Parse all [[wikilinks]] from a file's content.
fn parse_wikilinks(content: &str) -> Vec<(String, usize)> {
    let re = Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
    let mut links = Vec::new();
    for (i, line) in content.lines().enumerate() {
        for cap in re.captures_iter(line) {
            let target = cap[1].to_string();
            // Handle [[target|alias]] format
            let target = target.split('|').next().unwrap_or("").trim().to_string();
            if !target.is_empty() {
                links.push((target, i + 1));
            }
        }
    }
    links
}

/// Scan all wikilinks across the entire vault.
#[tauri::command]
pub fn scan_vault_links(vault_path: String) -> Result<Vec<LinkEntry>, String> {
    let vault = PathBuf::from(&vault_path);
    if !vault.exists() || !vault.is_dir() {
        return Err("Invalid vault path".to_string());
    }
    let md_files = collect_md_files(&vault, 0);
    let mut entries = Vec::new();
    for file in md_files {
        let Ok(content) = fs::read_to_string(&file) else {
            continue;
        };
        let file_path = file.to_string_lossy().to_string();
        let file_name = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        for (target, line_number) in parse_wikilinks(&content) {
            entries.push(LinkEntry {
                source_path: file_path.clone(),
                source_name: file_name.clone(),
                link_target: target,
                line_number,
            });
        }
    }
    Ok(entries)
}

/// Get all backlinks for a given file (files that link TO this file).
#[tauri::command]
pub fn get_backlinks(vault_path: String, file_path: String) -> Result<Vec<BacklinkEntry>, String> {
    let vault = PathBuf::from(&vault_path);
    if !vault.exists() || !vault.is_dir() {
        return Err("Invalid vault path".to_string());
    }
    // Get the stem of the target file
    let target_stem = PathBuf::from(&file_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if target_stem.is_empty() {
        return Ok(vec![]);
    }

    let md_files = collect_md_files(&vault, 0);
    let mut backlinks = Vec::new();
    for file in md_files {
        // Skip self
        if file.to_string_lossy() == file_path {
            continue;
        }
        let Ok(content) = fs::read_to_string(&file) else {
            continue;
        };
        let source_path = file.to_string_lossy().to_string();
        let source_name = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        for (target, line_number) in parse_wikilinks(&content) {
            if target.to_lowercase() == target_stem {
                let context = content
                    .lines()
                    .nth(line_number - 1)
                    .unwrap_or("")
                    .to_string();
                backlinks.push(BacklinkEntry {
                    source_path: source_path.clone(),
                    source_name: source_name.clone(),
                    line_number,
                    context,
                });
            }
        }
    }
    Ok(backlinks)
}

// --- Improved Search ---

#[derive(Debug, Clone, Serialize)]
pub struct SearchMatch {
    pub file_path: String,
    pub file_name: String,
    pub line_number: usize,
    pub line_content: String,
    pub match_start: usize,
    pub match_end: usize,
    pub context_before: String,
    pub context_after: String,
    pub score: u32,
}

/// Compute a relevance score for a match.
/// Higher is better: exact case match > word boundary > substring.
fn compute_score(line: &str, match_start: usize, match_end: usize, query: &str, case_sensitive: bool) -> u32 {
    let mut score: u32 = 100;
    // Exact case match bonus
    let matched_text = &line[match_start..match_end];
    if matched_text == query {
        score += 50;
    }
    // Word boundary bonus
    let at_word_start = match_start == 0
        || !line.as_bytes()[match_start - 1].is_ascii_alphanumeric();
    let at_word_end = match_end >= line.len()
        || !line.as_bytes()[match_end].is_ascii_alphanumeric();
    if at_word_start && at_word_end {
        score += 30; // Full word match
    } else if at_word_start || at_word_end {
        score += 15; // Partial word boundary
    }
    // Bonus for .md files (prioritize markdown content)
    let _ = case_sensitive; // silence unused warning
    score
}

fn search_dir(dir: &Path, query: &str, case_sensitive: bool, results: &mut Vec<SearchMatch>, depth: usize) {
    if depth > 10 {
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else { return };
    for entry in read_dir.filter_map(|e| e.ok()) {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "node_modules" || name == "target" || name == "__pycache__" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            search_dir(&path, query, case_sensitive, results, depth + 1);
        } else {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let text_exts = ["md", "txt", "rs", "ts", "js", "svelte", "html", "css", "json", "toml", "yaml", "yml", "xml", "py", "rb", "go", "java", "c", "cpp", "h", "sh", "bat", "ps1", "cfg", "ini", "env", "log"];
            if !text_exts.contains(&ext) && !name.ends_with(".md") {
                continue;
            }
            let Ok(content) = fs::read_to_string(&path) else { continue };
            let file_path = path.to_string_lossy().to_string();
            let file_name = name;
            let lines: Vec<&str> = content.lines().collect();
            let is_md = ext == "md";
            for (i, line) in lines.iter().enumerate() {
                let (haystack, needle) = if case_sensitive {
                    (line.to_string(), query.to_string())
                } else {
                    (line.to_lowercase(), query.to_lowercase())
                };
                let mut start = 0;
                while let Some(pos) = haystack[start..].find(&needle) {
                    let abs_pos = start + pos;
                    let mut score = compute_score(line, abs_pos, abs_pos + query.len(), query, case_sensitive);
                    if is_md {
                        score += 10;
                    }
                    let context_before = if i > 0 { lines[i - 1].to_string() } else { String::new() };
                    let context_after = if i + 1 < lines.len() { lines[i + 1].to_string() } else { String::new() };
                    results.push(SearchMatch {
                        file_path: file_path.clone(),
                        file_name: file_name.clone(),
                        line_number: i + 1,
                        line_content: line.to_string(),
                        match_start: abs_pos,
                        match_end: abs_pos + query.len(),
                        context_before,
                        context_after,
                        score,
                    });
                    start = abs_pos + 1;
                    if results.len() >= 1000 {
                        return;
                    }
                }
                if results.len() >= 1000 {
                    return;
                }
            }
        }
    }
}

#[tauri::command]
pub fn search_in_vault(vault_path: String, query: String, case_sensitive: bool) -> Result<Vec<SearchMatch>, String> {
    if query.is_empty() {
        return Ok(vec![]);
    }
    let path = PathBuf::from(&vault_path);
    if !path.exists() || !path.is_dir() {
        return Err("Invalid vault path".to_string());
    }
    let mut results = Vec::new();
    search_dir(&path, &query, case_sensitive, &mut results, 0);
    // Sort by score descending, then by file path and line number
    results.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.file_path.cmp(&b.file_path))
            .then_with(|| a.line_number.cmp(&b.line_number))
    });
    Ok(results)
}

#[tauri::command]
pub fn replace_in_file(file_path: String, search: String, replace: String, case_sensitive: bool) -> Result<usize, String> {
    let content = fs::read_to_string(&file_path).map_err(|e| format!("Failed to read: {}", e))?;
    let mut new_content = String::new();
    let mut count = 0;
    if case_sensitive {
        let mut rest = content.as_str();
        while let Some(pos) = rest.find(&search) {
            new_content.push_str(&rest[..pos]);
            new_content.push_str(&replace);
            rest = &rest[pos + search.len()..];
            count += 1;
        }
        new_content.push_str(rest);
    } else {
        let lower_search = search.to_lowercase();
        let mut i = 0;
        while i < content.len() {
            let remaining = &content[i..];
            let remaining_lower = remaining.to_lowercase();
            if remaining_lower.starts_with(&lower_search) {
                new_content.push_str(&replace);
                i += search.len();
                count += 1;
            } else {
                let c = content[i..].chars().next().unwrap();
                new_content.push(c);
                i += c.len_utf8();
            }
        }
    }
    if count > 0 {
        fs::write(&file_path, &new_content).map_err(|e| format!("Failed to write: {}", e))?;
    }
    Ok(count)
}

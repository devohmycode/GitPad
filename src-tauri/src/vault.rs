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

#[derive(Debug, Clone, Serialize)]
pub struct SearchMatch {
    pub file_path: String,
    pub file_name: String,
    pub line_number: usize,
    pub line_content: String,
    pub match_start: usize,
    pub match_end: usize,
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
            // Only search text files (common extensions)
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let text_exts = ["md", "txt", "rs", "ts", "js", "svelte", "html", "css", "json", "toml", "yaml", "yml", "xml", "py", "rb", "go", "java", "c", "cpp", "h", "sh", "bat", "ps1", "cfg", "ini", "env", "log"];
            if !text_exts.contains(&ext) && !name.ends_with(".md") {
                continue;
            }
            let Ok(content) = fs::read_to_string(&path) else { continue };
            let file_path = path.to_string_lossy().to_string();
            let file_name = name;
            for (i, line) in content.lines().enumerate() {
                let (haystack, needle) = if case_sensitive {
                    (line.to_string(), query.to_string())
                } else {
                    (line.to_lowercase(), query.to_lowercase())
                };
                let mut start = 0;
                while let Some(pos) = haystack[start..].find(&needle) {
                    let abs_pos = start + pos;
                    results.push(SearchMatch {
                        file_path: file_path.clone(),
                        file_name: file_name.clone(),
                        line_number: i + 1,
                        line_content: line.to_string(),
                        match_start: abs_pos,
                        match_end: abs_pos + query.len(),
                    });
                    start = abs_pos + 1;
                    if results.len() >= 500 {
                        return;
                    }
                }
                if results.len() >= 500 {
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

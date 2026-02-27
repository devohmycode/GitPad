use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Frontmatter {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default, flatten)]
    pub extra: HashMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileMetadata {
    pub file_path: String,
    pub file_name: String,
    pub frontmatter: Option<Frontmatter>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TagInfo {
    pub name: String,
    pub count: usize,
    pub files: Vec<String>,
}

/// Extract frontmatter from markdown content.
/// Expects --- delimiters at the start of the file.
fn extract_frontmatter(content: &str) -> Option<String> {
    let trimmed = content.trim_start();
    if !trimmed.starts_with("---") {
        return None;
    }
    let after_first = &trimmed[3..];
    // Find the closing ---
    if let Some(end) = after_first.find("\n---") {
        Some(after_first[..end].to_string())
    } else {
        None
    }
}

/// Extract inline #tags from content (outside frontmatter).
fn extract_inline_tags(content: &str) -> Vec<String> {
    let mut tags = Vec::new();
    // Skip frontmatter block
    let body = if content.trim_start().starts_with("---") {
        let after = &content.trim_start()[3..];
        if let Some(end) = after.find("\n---") {
            &after[end + 4..]
        } else {
            content
        }
    } else {
        content
    };

    let re = regex::Regex::new(r"(?:^|\s)#([a-zA-Z][a-zA-Z0-9_/-]*)").unwrap();
    for cap in re.captures_iter(body) {
        let tag = cap[1].to_string();
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    }
    tags
}

/// Parse metadata from a single file.
#[tauri::command]
pub fn parse_file_metadata(file_path: String) -> Result<FileMetadata, String> {
    let path = PathBuf::from(&file_path);
    let content = fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {}", e))?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();

    let frontmatter = extract_frontmatter(&content).and_then(|yaml_str| {
        serde_yaml::from_str::<Frontmatter>(&yaml_str).ok()
    });

    // Merge frontmatter tags + inline tags
    let mut tags: Vec<String> = frontmatter
        .as_ref()
        .map(|fm| fm.tags.clone())
        .unwrap_or_default();
    let inline_tags = extract_inline_tags(&content);
    for tag in inline_tags {
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    }

    Ok(FileMetadata {
        file_path,
        file_name,
        frontmatter,
        tags,
    })
}

/// Collect all .md files recursively.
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

/// Scan all .md files in the vault and return their metadata.
#[tauri::command]
pub fn scan_vault_metadata(vault_path: String) -> Result<Vec<FileMetadata>, String> {
    let vault = PathBuf::from(&vault_path);
    if !vault.exists() || !vault.is_dir() {
        return Err("Invalid vault path".to_string());
    }
    let md_files = collect_md_files(&vault, 0);
    let mut result = Vec::new();
    for file in md_files {
        let file_path = file.to_string_lossy().to_string();
        if let Ok(meta) = parse_file_metadata(file_path) {
            result.push(meta);
        }
    }
    Ok(result)
}

/// Get all tags across the vault with counts and file associations.
#[tauri::command]
pub fn get_vault_tags(vault_path: String) -> Result<Vec<TagInfo>, String> {
    let metadata = scan_vault_metadata(vault_path)?;
    let mut tag_map: HashMap<String, Vec<String>> = HashMap::new();
    for meta in metadata {
        for tag in &meta.tags {
            tag_map
                .entry(tag.clone())
                .or_default()
                .push(meta.file_path.clone());
        }
    }
    let mut tags: Vec<TagInfo> = tag_map
        .into_iter()
        .map(|(name, files)| TagInfo {
            count: files.len(),
            name,
            files,
        })
        .collect();
    // Sort by count descending
    tags.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
    Ok(tags)
}

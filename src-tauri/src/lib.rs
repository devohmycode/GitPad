mod git;
mod metadata;
mod vault;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            vault::list_vault_files,
            vault::read_file,
            vault::write_file,
            vault::create_file,
            vault::create_folder,
            vault::delete_entry,
            vault::rename_entry,
            vault::search_in_vault,
            vault::replace_in_file,
            vault::resolve_wikilink,
            vault::list_vault_md_files,
            vault::scan_vault_links,
            vault::get_backlinks,
            metadata::parse_file_metadata,
            metadata::scan_vault_metadata,
            metadata::get_vault_tags,
            git::git_repo_info,
            git::git_status,
            git::git_init,
            git::git_stage,
            git::git_unstage,
            git::git_commit,
            git::git_log,
            git::git_diff,
            git::git_diff_contents,
            git::git_discard_changes,
            git::git_list_branches,
            git::git_checkout_branch,
            git::git_create_branch,
            git::git_push,
            git::git_pull,
            git::git_parse_conflicts,
            git::git_resolve_conflict,
            git::git_sync,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

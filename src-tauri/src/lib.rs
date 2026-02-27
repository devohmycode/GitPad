mod git;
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
            git::git_repo_info,
            git::git_status,
            git::git_init,
            git::git_stage,
            git::git_unstage,
            git::git_commit,
            git::git_log,
            git::git_diff,
            git::git_list_branches,
            git::git_checkout_branch,
            git::git_create_branch,
            git::git_push,
            git::git_pull,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

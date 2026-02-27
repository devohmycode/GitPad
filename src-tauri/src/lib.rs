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
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

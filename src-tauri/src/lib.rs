use tauri::Manager;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn save_text_once(app: tauri::AppHandle, content: String) -> Result<String, String> {
    let path = app.path().app_data_dir().unwrap().join("saved_data.txt");
    
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    
    Ok("File updated successfully!".into())
}

#[tauri::command]
fn load_saved_text(app: tauri::AppHandle) -> Result<String, String> {
    let path = app.path().app_data_dir().unwrap().join("saved_data.txt");
    if path.exists() {
        std::fs::read_to_string(path).map_err(|e| e.to_string())
    } else {
        Ok("".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Removed .manage(SaveState) since we don't need to block anymore
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, save_text_once, load_saved_text])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

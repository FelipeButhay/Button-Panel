use tauri_plugin_dialog;
use tauri_plugin_fs;

mod commands;
mod tools;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init()) 
        .invoke_handler(tauri::generate_handler![
            commands::copy_file_to_temp,
            commands::generate_waveform,
            commands::clear_temp,
            commands::create_sound,
            commands::get_sounds
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

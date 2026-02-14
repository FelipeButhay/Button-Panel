use tauri::Manager;
use tauri_plugin_dialog;
use tauri_plugin_fs;

mod commands;
mod tools;
mod audio_manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init()) 
        .setup(|app| {
            app.manage(audio_manager::AudioManager::new());
            return Ok(());
        })
        .invoke_handler(tauri::generate_handler![
            commands::copy_file_to_temp,
            commands::generate_waveform,
            commands::clear_temp,
            commands::create_sound,
            commands::get_sounds,
            commands::play_audio,
            commands::stop_audio
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

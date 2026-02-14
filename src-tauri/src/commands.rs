use std::{fs, io::Write};
use audrey::Reader;
use tauri::{Manager, State};

use crate::tools::{self, SoundJson};
use crate::audio_manager::AudioManager;

#[tauri::command]
pub fn copy_file_to_temp(app: tauri::AppHandle, src: String, file_name: String) -> Result<String, String> {
    let temp_path = app
        .path().temp_dir()
        .map_err(|e| format!("Error obteniendo resource dir: {:?}", e))?
        .join("button_panel");

    fs::create_dir_all(&temp_path)
        .map_err(|e| format!("Error creando carpeta: {:?}", e))?;

    let file_path = temp_path.join(&file_name);
    fs::copy(src, &file_path)
        .map_err(|e| format!("Error copiand archivo: {:?}", e))?;

    let ext = match file_name.split('.').last() {
        Option::Some(v) => v,
        Option::None => panic!("CANNOT FIND FILE EXTENSION")
    };

    if vec!["mp4", "mov", "mkv"].contains(&ext) {
        let status = tools::video_to_mp3(app, ext, &file_name, &temp_path);
        return status;

    } else if vec!["mp3", "ogg"].contains(&ext) {
        let status = tools::audio_to_mp3(app, ext, &file_name, &temp_path);
        return status;

    } else {
        return Ok(file_path.display().to_string());
    }

}


#[tauri::command]
pub fn generate_waveform(path: String, samples: usize) -> Result<Vec<f32>, String> {
    println!("{}", path);
    let mut reader = Reader::open(&path)
        .map_err(|e| format!("Error abriendo audio: {:?}", e))?;

    let all_samples: Vec<f32> = reader
        .samples::<f32>()
        .filter_map(Result::ok)
        .collect();

    // Si el archivo tiene muchos samples, reducimos para el gráfico
    let len = all_samples.len();
    let step = (len / samples.max(1)).max(1);
    let waveform: Vec<f32> = all_samples.iter().step_by(step).copied().collect();

    Ok(waveform)
}

#[tauri::command]
pub fn clear_temp(app: tauri::AppHandle) -> Result<(), String> {
    let temp_path = app
        .path()
        .temp_dir()
        .map_err(|e| format!("Error obteniendo temp dir: {e:?}"))?
        .join("button_panel");

    // leés el contenido
    for f in fs::read_dir(&temp_path)
        .map_err(|e| format!("Error leyendo directorio: {e:?}"))?
    {
        let f = f.map_err(|e| format!("Error en DirEntry: {e:?}"))?;
        let f_path = f.path();
        let f_type = f.file_type().map_err(|e| format!("Error tipo de archivo: {e:?}"))?;

        if !f_type.is_dir() {
            fs::remove_file(&f_path)
                .map_err(|e| format!("Error eliminando archivo {:?}: {e:?}", f_path))?;
        }
    }

    return Ok(());
}

#[tauri::command]
pub fn create_sound(
        app: tauri::AppHandle,
        icon_src: String,  // just the filenames actually, might be none
        sound_src: String, // just the filenames actually
        title: String,
        cuts: [f64; 2],
        volume: f64,
    ) -> Result<(), String> {

    let temp_path = app
        .path()
        .temp_dir()
        .map_err(|e| format!("Error obteniendo temp dir: {e:?}"))?
        .join("button_panel");

    let file_path = tools::cut_wav(
        &app,
        &temp_path,
        &sound_src,
        cuts[0], cuts[1],
    )?;

    
    // let exe_path = std::env::current_exe()
    //     .map_err(|e| format!("Error obteniendo executable dir: {e:?}"))?;

    // let exe_path = match exe_path.parent() {
    //     Option::Some(v) => v,
    //     Option::None => panic!("error obteniendo la ruta del .exe")
    // };

    // let sound_collection_path = exe_path.join("sounds");


    let sound_collection_path = app
        .path()
        .resource_dir()
        .map_err(|e| format!("Error obteniendo resource dir: {:?}", e))?
        .join("sounds");

    let folder_name = title.replace(" ", "_").to_lowercase();
    let current_sound_path = sound_collection_path
        .join(&folder_name);

    println!("{}", current_sound_path.display());

    fs::create_dir_all(&current_sound_path)
        .map_err(|e| format!("Error creando carpeta del sonido: {e:?}"))?;

    fs::copy(&file_path, &current_sound_path.join(&sound_src))
        .map_err(|e| format!("Error copiando wav: {:?}", e))?;

    if icon_src != "none" {
        let icon_path = temp_path.join(&icon_src);
        fs::copy(&icon_path, &current_sound_path.join(&icon_src))
            .map_err(|e| format!("Error copiando icon: {:?}", e))?;
    }

    let json = tools::SoundJson {
        title: title,
        sound_file: sound_src,
        icon_file: icon_src,
        volume: volume,
        parent_folder: folder_name
    };
    let serialized_json = serde_json::to_string_pretty(&json)
        .map_err(|e| format!("Error serializando struct: {:?}", e))?;

    let mut json_file = fs::File::create(current_sound_path.join("manifest.json"))
        .map_err(|e| format!("Error creando archivo json: {:?}", e))?;

    json_file.write_all(serialized_json.as_bytes())
        .map_err(|e| format!("Error escribiendo json: {:?}", e))?;

    return Ok(());
}

#[tauri::command]
pub fn get_sounds(app: tauri::AppHandle) -> Result<Vec<SoundJson>, String> {
    let sound_collection_path = app
        .path()
        .resource_dir()
        .map_err(|e| format!("Error obteniendo resource dir: {:?}", e))?
        .join("sounds");


    let mut manifest_v: Vec<SoundJson> = Vec::new();
    for f in fs::read_dir(&sound_collection_path)
        .map_err(|e| format!("Error leyendo directorio: {e:?}"))?
    {
        let f: fs::DirEntry = f.map_err(|e| format!("Error en DirEntry: {e:?}"))?;
        let f_path = f.path();
        let f_type = f.file_type().map_err(|e| format!("Error tipo de archivo: {e:?}"))?;

        if f_type.is_dir() {
            let json_path = f_path.join("manifest.json");
            let file_content = fs::read_to_string(json_path)
                .map_err(|e| format!("Error leyendo archivo: {}", e))?;

            let parsed: SoundJson = serde_json::from_str(&file_content)
                .map_err(|e| format!("Error parseando JSON: {}", e))?;
            manifest_v.push(parsed);
        }
    }

    return Ok(manifest_v);
}

#[tauri::command]
pub fn play_audio(
        app: tauri::AppHandle,
        manager: State<'_, AudioManager>,
        sound_dir: String,
        volume: f32
    ) -> Result<(), String> {

    let sound_dir = app
        .path()
        .resource_dir()
        .map_err(|e| format!("Error obteniendo resource dir: {:?}", e))?
        .join("sounds")
        .join(sound_dir);

    let status = manager.play(sound_dir, volume);

    return status;
}

#[tauri::command]
pub fn stop_audio(manager: State<'_, AudioManager>) -> Result<(), String> {
    manager.stop();

    return Ok(());
}
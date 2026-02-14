use std::{path::PathBuf, process::{Command, Stdio}};
use std::os::windows::process::CommandExt;

use tauri::{Manager};
use serde::{Deserialize, Serialize};

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Serialize, Deserialize)]
pub struct SoundJson {
    pub title: String,
    pub sound_file: String,
    pub icon_file: String,
    pub volume: f64,
    pub parent_folder: String
}

pub fn audio_to_mp3(
        app: tauri::AppHandle, 
        ext: &str, 
        file_name: &str, 
        temp_dir: &PathBuf
    ) -> Result<String, String> {

    let ffmpeg_path = app
        .path().resource_dir()
        .map_err(|e| format!("Error obteniendo resource dir: {:?}", e))?
        .join("ffmpeg/ffmpeg.exe");
    
    let output_file = file_name.replace(ext, "wav");
    let status = Command::new(ffmpeg_path)
        .creation_flags(CREATE_NO_WINDOW)
        .current_dir(temp_dir)
        .args([
            "-y",
            "-i", file_name,
            "-codec:a", "pcm_s16le",
            "-ar", "44100",
            "-ac", "2",
            output_file.as_str(),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| e.to_string())?;

    return if status.success() {
        Ok(temp_dir.join(output_file).display().to_string())
    } else {
        Err("error converting to wav".to_string())
    }
}

pub fn video_to_mp3(
        app: tauri::AppHandle, 
        ext: &str, 
        file_name: &str, 
        temp_dir: &PathBuf
    ) -> Result<String, String> {

    let ffmpeg_path = app
        .path().resource_dir()
        .map_err(|e| format!("Error obteniendo resource dir: {:?}", e))?
        .join("ffmpeg/ffmpeg.exe");

    let output_file = file_name.replace(ext, "wav");
    let status = Command::new(ffmpeg_path)
        .creation_flags(CREATE_NO_WINDOW)
        .current_dir(temp_dir)
        .args([
            "-y",
            "-i", file_name,
            "-vn",
            "-codec:a","pcm_s16le",
            "-ar", "44100",
            "-ac", "2",
            output_file.as_str()
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Error ejecutando ffmpeg: {:?}", e))?;
   
    return if status.success() {
        Ok(temp_dir.join(output_file).display().to_string())
    } else {
        Err("error converting to wav".to_string())
    }
}

pub fn cut_wav(
        app: &tauri::AppHandle,
        temp_dir: &PathBuf,
        file: &str, 
        start: f64, end: f64, 
    ) -> Result<String, String> {
    let ffmpeg_path = app
        .path().resource_dir()
        .map_err(|e| format!("Error obteniendo resource dir: {:?}", e))?
        .join("ffmpeg/ffmpeg.exe");

    let output_file = format!("_{file}");
    let status = Command::new(ffmpeg_path)
        .creation_flags(CREATE_NO_WINDOW)
        .current_dir(temp_dir)
        .args([
            "-y",
            "-i", &file,
            "-ss", format!("{start}").as_str(),
            "-to", format!("{end}").as_str(),
            &output_file
        ])        
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Error ejecutando ffmpeg: {:?}", e))?;
   
    return if status.success() {
        Ok(temp_dir.join(&output_file).display().to_string())
    } else {
        Err("error cutting wav file".to_string())
    }
}
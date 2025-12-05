// docs/tauri_example/main.rs

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod camera_service;

use std::sync::Mutex;
use camera_service::{CameraService, DesktopCameraService};

struct AppState {
    camera: Mutex<DesktopCameraService>,
}

#[tauri::command]
async fn take_photo_cmd(state: tauri::State<'_, AppState>) -> Result<String, String> {
    let camera = state.camera.lock().unwrap();

    match camera.take_photo() {
        Ok(image) => Ok(format!(
            "撮影成功: {} bytes, mime = {}",
            image.bytes.len(),
            image.mime_type
        )),
        Err(e) => Err(format!("撮影に失敗しました: {:?}", e)),
    }
}

fn main() {
    tauri::Builder::default()
        .manage(AppState {
            camera: Mutex::new(DesktopCameraService::new("sample.png")),
        })
        .invoke_handler(tauri::generate_handler![take_photo_cmd])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

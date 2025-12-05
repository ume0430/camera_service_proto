// src/main.rs

use camera_service_proto::{desktop::DesktopCameraService, CameraService};

fn main() {
    // PC向け実装を利用（sample.png を読む）
    let camera = DesktopCameraService::new("sample.png");

    match camera.take_photo() {
        Ok(image) => {
            println!("撮影に成功しました。バイト数 = {}", image.bytes.len());
            println!("MIMEタイプ = {}", image.mime_type);
        }
        Err(e) => {
            println!("撮影に失敗しました: {:?}", e);
        }
    }
}

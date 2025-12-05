// docs/tauri_example/camera_service.rs

use std::{fs, io, path::Path};

pub struct ImageData {
    pub bytes: Vec<u8>,
    pub mime_type: String,
}

#[derive(Debug)]
pub enum CameraError {
    NotAvailable,
    Io(io::Error),
    Other(String),
}

pub trait CameraService {
    fn take_photo(&self) -> Result<ImageData, CameraError>;
}

/// PC向け実装（当面は sample.png を読むだけ）
pub struct DesktopCameraService {
    pub path: String,
}

impl DesktopCameraService {
    pub fn new(path: impl Into<String>) -> Self {
        Self { path: path.into() }
    }
}

impl CameraService for DesktopCameraService {
    fn take_photo(&self) -> Result<ImageData, CameraError> {
        let path = Path::new(&self.path);
        let bytes = fs::read(path).map_err(CameraError::Io)?;

        Ok(ImageData {
            bytes,
            mime_type: "image/png".into(),
        })
    }
}

/// Android向け実装（スタブ）
pub struct AndroidCameraService;

impl CameraService for AndroidCameraService {
    fn take_photo(&self) -> Result<ImageData, CameraError> {
        Err(CameraError::NotAvailable)
    }
}

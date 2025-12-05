// src/desktop.rs

use std::{fs, path::Path};

use crate::{CameraError, CameraService, ImageData};

/// PC向けのカメラサービス実装（とりあえずPNGファイル読み込み）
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

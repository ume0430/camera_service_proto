// src/android.rs

use crate::{CameraError, CameraService, ImageData};

/// Android向けのカメラサービス（現段階ではまだ未実装のスタブ）
pub struct AndroidCameraService;

impl CameraService for AndroidCameraService {
    fn take_photo(&self) -> Result<ImageData, CameraError> {
        // 今はまだAndroidから実際に取得していないので仮実装
        Err(CameraError::NotAvailable)
    }
}

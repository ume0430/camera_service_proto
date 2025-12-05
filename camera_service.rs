// src-tauri/src/camera_service.rs

use std::{fs, io, path::Path};

/// カメラから取得した画像データ
pub struct ImageData {
    /// 生のバイト列（PNGやJPEGなど）
    pub bytes: Vec<u8>,
    /// MIMEタイプ（例: "image/png", "image/jpeg"）
    pub mime_type: String,
}

/// カメラ取得時に起こりうるエラー
#[derive(Debug)]
pub enum CameraError {
    /// カメラが利用できない（権限なし／デバイスなし など）
    NotAvailable,
    /// ファイルI/Oなどのエラー
    Io(io::Error),
    /// その他のエラー
    Other(String),
}

/// PC / Android 双方から共通に使いたいカメラ用インタフェース
pub trait CameraService {
    /// 1枚撮影して画像データを返す
    fn take_photo(&self) -> Result<ImageData, CameraError>;
}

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

/// Android向けのカメラサービス（現段階ではまだ未実装のスタブ）
pub struct AndroidCameraService;

impl CameraService for AndroidCameraService {
    fn take_photo(&self) -> Result<ImageData, CameraError> {
        // TODO: Tauri Mobile + Android のカメラ／ギャラリーAPIと接続する
        Err(CameraError::NotAvailable)
    }
}

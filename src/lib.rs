// src/lib.rs

use std::io;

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

/// PC / Android 共通で使いたいカメラ用インタフェース
pub trait CameraService {
    /// 1枚撮影して画像データを返す
    fn take_photo(&self) -> Result<ImageData, CameraError>;
}

// 各プラットフォーム向けの実装モジュール
pub mod desktop;
pub mod android;

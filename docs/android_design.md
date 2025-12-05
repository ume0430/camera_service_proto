# Android 向け CameraService 実装方針

## 目標

- PC 向けと同じ `CameraService` トレイトを用いて，
  Android 端末のカメラから 1 枚の画像を取得し，`ImageData` として Rust 側に渡す。
- UI やアプリ本体は `camera.take_photo()` だけを呼び出し，
  プラットフォーム差は `AndroidCameraService` の実装に閉じ込める。

## 想定する構成

- フロントエンド: Tauri v2 の WebView（PC/Android 共通）
- Rust バックエンド: `CameraService` トレイト + `AndroidCameraService` 実装
- Android ネイティブ層: Kotlin/Java で書かれた Tauri モバイルプラグイン，もしくは
  既存のカメラ系プラグイン

Rust 側と Android ネイティブ側は，Tauri のプラグイン API を通じて連携する。

## おおまかな処理の流れ（案）

1. フロントエンド（TypeScript）から `invoke("take_photo_cmd")` を呼び出す。
2. Rust 側の `take_photo_cmd` が，`AndroidCameraService` の
   `take_photo()` を呼び出す。
3. `AndroidCameraService` は，Tauri プラグインを通じて Kotlin 側の
   「カメラ起動・撮影」メソッドを呼び出す。
4. Kotlin 側はカメラを起動し，撮影した画像を一時ファイルとして保存する。
5. 保存先のパス（あるいはバイト列）を Rust 側に返す。
6. Rust 側 `AndroidCameraService` は，受け取ったパスからファイルを読み込み，
   `ImageData { bytes, mime_type }` を生成してアプリ本体に渡す。

## CameraService 側で意識するポイント

- `ImageData` には，バイト列と MIME タイプを持たせる。
- Android 側では JPEG で保存される可能性が高いため，
  `mime_type` として `"image/jpeg"` を返す実装になる。
- PC 側（Desktop）は当面 `"image/png"` を返す実装とし，
  将来はフォーマットを切り替えられるように拡張を検討する。

## 検討すべき課題

- 権限処理  
  - カメラ権限，ストレージ（またはメディアライブラリ）へのアクセス権限を
    どのレイヤで処理するか（Kotlin 側で完結させる案が有力）。
- エラー処理  
  - ユーザが撮影をキャンセルした場合や，権限が拒否された場合に
    `CameraError` のどのバリアントを返すか。
- パフォーマンス  
  - フル解像度の画像を毎回バイト列で Rust 側に渡すと負荷が高くなるため，
    サムネイルとフルサイズのどちらを扱うか，あるいはパスだけ渡すかを検討する。

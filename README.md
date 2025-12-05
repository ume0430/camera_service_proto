# camera_service_proto

## 背景・問題

Rust と Tauri v2 を用いることで，1つのコードベースから PC 向けデスクトップアプリと
Android 向けアプリの両方をビルドできる可能性が示されている。しかし，カメラやセンサ，
ファイルアクセスといったデバイス機能を PC と Android の両方で「同じ Rust コード」から
扱うための仕組みやプロジェクト構成のテンプレートはまだ十分に整備されていない。

そのため現状では，PC 向けには Web カメラやファイルダイアログをデスクトップ用プラグイン
経由で実装し，Android 向けにはモバイル用プラグインや Kotlin 側の権限処理・ネイティブコードを
別途用意する必要がある。この結果，デバイス周りのコードがプラットフォームごとに分断され，
「Rust＋Tauri を使って PC と Android の両方で動くデバイス連携アプリを現実的な手間で開発する」
ことが難しいという問題がある。

## このプロジェクトの目的

このプロジェクトは，上記の問題に対して

- PC / Android で共通に使えるカメラ抽象レイヤ `CameraService` を Rust で設計すること
- PC 向け実装 (`DesktopCameraService`) を実際に動作させ，インタフェースを検証すること
- 将来 Tauri プロジェクトに組み込める形で，PC / Android の実装切り替え方を整理すること

を目的としたプロトタイプ実装である。

## 提案する構成の概要

本プロジェクトでは，カメラ機能を直接 UI から呼ぶのではなく，次のような抽象化を行う。

- 共通のトレイト `CameraService` を定義し，  
  `fn take_photo(&self) -> Result<ImageData, CameraError>` などのメソッド群を提供する。
- PC 向けには `DesktopCameraService` を実装し，とりあえずファイルシステム上の
  PNG 画像（`sample.png`）を読み込む実装でインタフェースを検証する。
- Android 向けには `AndroidCameraService` の骨格だけを定義し，将来
  Tauri Mobile のプラグインや Kotlin 側のコードと連携して実装する方針を取る。

アプリ本体は `CameraService` トレイトだけを意識し，  
`camera.take_photo()` のような共通インタフェースを呼び出す構成とすることで，  
「アプリロジックのコードは共通，デバイス依存部分だけを差し替える」形を目指す。

## 現時点でできていること

- `CameraService` トレイト，`ImageData`，`CameraError` の定義
- `DesktopCameraService` の実装  
  - `sample.png` を読み込んでバイト列と MIME タイプを取得する
  - `cargo run` により実際に読み込みが成功することを確認済み
- `AndroidCameraService` のスタブ定義  
  - まだ実装は行っていないが，将来どのような形でバイト列やパスを受け取るかを想定した型を用意

## 今後の予定

- PC 向け `DesktopCameraService` について，Web カメラからの取得やファイル保存処理を段階的に拡張する。
- Tauri v2 の PC 向けプロジェクトに `CameraService` を組み込み，UI から
  `take_photo` を呼び出す最小のサンプルアプリを作成する。
- Android 向けには，Tauri Mobile のプラグインや Kotlin 側コードを調査し，
  `AndroidCameraService` の具体的な実装パターンと設定手順を設計する。
- 最終的に，PC / Android の両方を想定した Tauri プロジェクトのテンプレート構成
  （ディレクトリ構成，Rust モジュール分割，Android 側設定）として整理する。

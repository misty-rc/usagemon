# usagemon プロジェクト固有のレビュールール

## Rust / Tauri バックエンド

- `unwrap()` / `expect()` は Tauri コマンド内で使わない。`Result` を返して `?` で伝播させる
- Tauri コマンドは `commands.rs` に集約する
- OAuth トークンをログに出力しない

## Svelte フロントエンド

- Tauri API 呼び出しは `invoke()` を使い、エラーハンドリングを必ず行う
- コンポーネントは `src/lib/` に配置する

## セキュリティ

- `credentials.json` のパスをハードコードしない（`app_data_dir()` を使う）
- `tauri.conf.json` の `allowlist` は必要最小限に設定する

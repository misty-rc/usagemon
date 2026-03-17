# usagemon

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Platform](https://img.shields.io/badge/platform-Windows-blue.svg)
![Tauri](https://img.shields.io/badge/Tauri-2.x-24C8D8.svg)
![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00.svg)
![Rust](https://img.shields.io/badge/Rust-stable-CE422B.svg)

Claude.ai の使用状況をリアルタイムで確認できる Windows システムトレイアプリです。

[English README](README.md)

## 機能

- **5h / 7d ウィンドウ**の使用率バーとリセットカウントダウン
- **履歴グラフ**（1h / 24h / 7d / 30d 切替）— Chart.js 使用
- **2テーマ対応** — デフォルトダークテーマ、EVA（エヴァンゲリオン風）テーマ
- **自動更新** — ポーリング間隔設定可能（5 / 15 / 30 / 60 分）
- **スタートアップ起動**オプション
- **システムトレイ**連携 — 左クリックでウィンドウ表示/非表示切替
- **Claude Code の認証情報**をそのまま使用 — 別途ログイン不要

## 必要環境

- Windows 10/11
- [Claude Code](https://claude.ai/claude-code) がインストール済みかつ認証済みであること

## インストール

### ソースからビルド

```bash
# 前提: Node.js 18+、Rust stable、Visual Studio Build Tools

git clone https://github.com/misty-rc/usagemon.git
cd usagemon
npm install
npm run tauri build
```

インストーラー: `src-tauri/target/release/bundle/msi/*.msi`

### 開発モード

```bash
npm run tauri dev
```

## 使い方

1. usagemon を起動 — ウィンドウが表示され、トレイアイコンが追加される
2. Claude Code のセッションから使用状況データが自動読み込みされる
3. トレイアイコンを左クリックでウィンドウの表示/非表示を切替
4. トレイアイコンを右クリックで即時更新または終了
5. ⚙ をクリックして設定画面を開く（ポーリング間隔・スタートアップ・テーマ）

## 技術スタック

| レイヤー | 技術 |
|---------|------|
| フロントエンド | Svelte 5、TypeScript、SvelteKit (adapter-static) |
| バックエンド | Rust、Tauri 2 |
| グラフ | Chart.js |
| 認証 | Claude Code OAuth 認証情報 (`~/.claude/.credentials.json`) |

## 参考・謝辞

本プロジェクトは以下の作品を参考にしています。

- **[claude-usage-bar](https://github.com/Blimp-Labs/claude-usage-bar)** (Blimp-Labs) — macOS 向け Claude 使用状況モニター。OAuth フロー、API エンドポイント設計、フィールド名の設計を参考にしました。
- **[ews-concept-new](https://github.com/bagusindrayana/ews-concept-new)** (bagusindrayana) — エヴァンゲリオン風 UI コンセプト。EVA テーマのカラーパレットとデザインをこのプロジェクトから着想しました。

## ライセンス

[MIT](LICENSE) © misty

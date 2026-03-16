# usagemon — Claude 使用状況モニター

Windows のシステムトレイから Claude API の使用状況をリアルタイムで確認できるデスクトップアプリ。
[claude-usage-bar](https://github.com/Blimp-Labs/claude-usage-bar)（macOS Swift 製）の Windows 版相当。

## 使い方

```
# 開発
cargo tauri dev

# ビルド
cargo tauri build
```

## 機能要件

### 認証

- OAuth 2.0 + PKCE フロー
- ブラウザで認可 → コードをアプリに入力してトークン交換
- トークンは `%APPDATA%\usagemon\credentials.json` に保存
- 期限切れ時は refresh_token で自動更新

### 使用状況表示

- **5時間ウィンドウ** と **7日間ウィンドウ** の利用率をプログレスバーで表示
- 色分け: 緑 < 60% / 黄 60〜80% / 赤 > 80%
- 追加使用料（Extra Usage）の USD 表示
- 最終更新時刻の表示

### システムトレイ

- トレイアイコン（固定画像）+ 利用率の数値テキスト表示
- クリックでポップアップウィンドウを開閉
- 右クリックメニュー: 今すぐ更新 / 設定 / 終了

### 使用履歴

- 30 日分の履歴を `%APPDATA%\usagemon\history.json` に保存
- ポップアップ内に折れ線グラフで表示
- 表示期間切替: 1h / 24h / 7d / 30d

### 設定

- ポーリング間隔: 5 / 15 / 30 / 60 分
- Windows スタートアップ起動の ON/OFF

### エラー処理

- 未認証: ポップアップで OAuth 認証フローを案内
- API エラー / レート制限 (429): 指数バックオフ（最大 1 時間）
- ネットワーク断: 最後の取得データを表示し「オフライン」表示

## 技術スタック

| 項目 | 内容 |
|---|---|
| 言語 | Rust (edition 2021) |
| フレームワーク | Tauri v2 |
| フロントエンド | Svelte 5 + TypeScript + Vite |
| HTTP | reqwest |
| JSON | serde / serde_json |
| 日時 | chrono |
| グラフ | Chart.js (フロントエンド) |
| 対応 OS | Windows 10/11 のみ |

## API

- エンドポイント: `https://api.anthropic.com/api/oauth/usage`
- 認証: Bearer Token (OAuth 2.0)
- ポーリング間隔: ユーザー設定（デフォルト 15 分）

## ファイル構成

```
usagemon/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs         # エントリーポイント・トレイ管理
│   │   ├── auth.rs         # OAuth 2.0 PKCE フロー
│   │   ├── api.rs          # Claude API 呼び出し
│   │   ├── history.rs      # 履歴の読み書き
│   │   └── commands.rs     # Tauri コマンド定義
│   ├── icons/              # トレイアイコン等
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/
│   ├── lib/
│   │   ├── UsageBar.svelte     # プログレスバーコンポーネント
│   │   ├── UsageChart.svelte   # 履歴グラフコンポーネント
│   │   └── Settings.svelte     # 設定パネル
│   ├── App.svelte
│   ├── main.ts
│   └── app.css
├── SPEC.md
├── .gitignore
├── package.json
└── vite.config.ts
```

## データ形式

### `credentials.json`

```json
{
  "access_token": "...",
  "refresh_token": "...",
  "expires_at": 1234567890
}
```

### `history.json`

```json
[
  { "timestamp": 1234567890, "pct_5h": 42.0, "pct_7d": 18.5 }
]
```

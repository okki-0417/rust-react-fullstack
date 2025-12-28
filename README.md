# Rust Server

Rust (Axum) バックエンドと React TypeScript フロントエンドを持つフルスタックアプリケーション。

## 技術スタック

### バックエンド
- Rust 2021 Edition
- Axum 0.8
- Tokio (非同期ランタイム)
- Serde (シリアライズ/デシリアライズ)
- Tower HTTP (CORS)

### フロントエンド
- React 19
- TypeScript 5.9
- Vite 7
- Tailwind CSS 4
- DaisyUI
- React Router DOM

## プロジェクト構成

```
rust-server/
├── api/                    # Rust バックエンド
│   └── src/
│       ├── main.rs         # サーバーエントリポイント
│       ├── handlers/       # HTTPリクエストハンドラ
│       └── models/         # データ構造
│
└── frontend/               # React フロントエンド
    └── src/
        ├── main.tsx        # Reactエントリポイント
        ├── App.tsx         # メインコンポーネント
        └── Home.tsx        # ホームページ
```

## セットアップ

### 必要条件
- Rust (rustup経由でインストール推奨)
- Node.js (npm含む)

### バックエンド

```bash
cd api
cargo build
cargo run
```

サーバーは http://127.0.0.1:8080 で起動します。

### フロントエンド

```bash
cd frontend
npm install
npm run dev
```

開発サーバーがHMR付きで起動します。

## APIエンドポイント

| メソッド | パス | 説明 |
|---------|------|------|
| GET | `/health` | ヘルスチェック |
| GET | `/api/users` | 全ユーザー取得 |
| GET | `/api/users/{id}` | ユーザーをIDで取得 |

## 開発

### バックエンド

```bash
cd api
cargo test      # テスト実行
cargo clippy    # Lint
cargo fmt       # フォーマット
```

### フロントエンド

```bash
cd frontend
npm run lint    # ESLint
npm run build   # 本番ビルド
npm run preview # 本番ビルドのプレビュー
```

## ライセンス

MIT

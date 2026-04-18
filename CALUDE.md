# tech-news-bot 引き継ぎコンテキスト

## プロジェクト概要

毎朝テックニュースをRSSフィードから収集し、ローカルLLMで日本語要約してDiscordに投稿するサービス。

---

## システム構成

### Ubuntu VM（メイン実行環境）
- Cockpitで管理
- Rustバイナリが動く
- systemd timer で毎朝定時キック
- `cargo new tech-news-bot` 済み、`cd tech-news-bot` した状態

### Ollamaサーバー（別サーバー）
- IP: `192.168.50.60`
- OS: Ubuntu
- GPU: RTX 2070 Super（8GB VRAM）
- RAM: 64GB
- Ollama インストール済み・稼働中
- `OLLAMA_HOST=0.0.0.0:11434` で外部公開済み
- モデル: `qwen2.5:7b` pull済み・動作確認済み

---

## 処理フロー

```
systemd timer（毎朝定時）
  └─ Rustバイナリ起動
       ├─ RSSフィード取得（feed-rs）
       ├─ 記事フィルタリング・重複除去
       ├─ Ollama API呼び出し（reqwest）→ 日本語要約生成
       ├─ メッセージ整形（Markdown / 1通にまとめ）
       └─ Discord Webhook POST（reqwest）
```

---

## Cargo.toml（設定済み）

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
feed-rs = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
config = "0.14"
chrono = "0.4"
```

---

## Ollama API 動作確認済みコマンド

```bash
curl http://192.168.50.60:11434/api/generate \
  -d '{
    "model": "qwen2.5:7b",
    "prompt": "日本語のみで答えてください。Rustを一言で説明してください。",
    "stream": false
  }' | jq -r '.response'
```

---

## 未確定事項（実装前に決める）

- RSSフィードのURL一覧
- 1日何件まとめるか
- 投稿時刻（systemd timerのスケジュール）
- Discord Webhook URL
- 設定ファイルのフォーマット（`config.toml` を想定）

---

## 次のタスク

1. `config.toml` の設計（RSSソース、Ollama URL、Discord Webhook URL等）
2. `src/main.rs` の実装開始
   - RSSフェッチ（feed-rs）
   - Ollama APIクライアント
   - Discord Webhook送信
3. systemd timer / service ファイルの作成
4. 動作テスト

---

## プロンプト設計メモ

日本語要約の精度向上のため、以下のプロンプトテンプレートを使う：

```
必ず日本語のみで回答してください。
以下のニュース記事を3行以内で要約してください：

{article_text}
```

---

## 参考：ディレクトリ構成（想定）

```
tech-news-bot/
├── Cargo.toml
├── config.toml        # RSSソース、Webhook URL等
└── src/
    ├── main.rs
    ├── rss.rs         # RSSフェッチ・パース
    ├── ollama.rs      # Ollama APIクライアント
    ├── discord.rs     # Discord Webhook送信
    └── config.rs      # 設定読み込み
```

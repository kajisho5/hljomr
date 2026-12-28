# HLJOMR ｜ ヒョームル

楽器の物理モデリングを研究する非公開プロジェクト。仮称は古ノルド語の [hljómr](https://oldnorsedictionary.com/home/word/hljomr)（音・旋律）に由来する。初めの音源はグランドピアノの **Nocturne Lab**。実装言語はRust。プラグインの構築と検査には [VOLUND](https://github.com/kajisho5/volund) を用いる。

**再開する人は [AGENTS.md](AGENTS.md) と [docs/HANDOFF.md](docs/HANDOFF.md) を読む。** 最新の作業、再現手順、根拠、未検証項目、次の検査を引き継ぎ文書にまとめた。

|場所|内容|
|---|---|
|[instruments/piano/physics](instruments/piano/physics)|88鍵の物理計算、固定入力、回帰テスト|
|[instruments/piano/nocturne-lab](instruments/piano/nocturne-lab)|CLAP・VST3の音源、設定、設計|
|[instruments/piano/private-core](instruments/piano/private-core)|連続ペダル入力を受け取る研究用VOLUND依存コード|
|[instruments/piano/tools](instruments/piano/tools)|Linuxの検査用ホスト、試聴用WAVの生成・検査|
|[instruments/piano/reference](instruments/piano/reference)|実験05のC++参照実装。比較のために固定|
|[instruments/piano/licenses](instruments/piano/licenses)|VOLUNDと関連素材のライセンス・告知|
|[物理モデリング研究](https://drive.google.com/drive/folders/1yEPt22rnuf7JnyJHJ2Gd6vghDrKQ101S)|試聴音源、実験原本、研究日誌、発明候補、特許資料|

### iPhoneから次の作業を依頼する

> HLJOMRのAGENTS.mdとdocs/HANDOFF.mdを読み、最新の履歴と進行中のPRを照合してください。I-018で未確認のCC120とバイパス復帰を、まず実プラグインで再現検査してください。変更した場合は理由、結果、未確認点を記録し、VOLUNDに共通の不足があれば公開可能な最小例だけをIssue化してください。

### 物理モデルの確認

リポジトリ直下で実行する。VOLUNDのインストールはこの検査には不要。

```sh
cargo test --locked --offline --release --manifest-path instruments/piano/physics/Cargo.toml --lib --test regression --test response
```

この研究は非公開。個々の第三者コードに適用される許諾と、独自の研究成果の取り扱いを区別する。製品配布・公開・特許出願の判断は未実施。

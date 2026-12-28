# HLJOMR ｜ ヒョームル

楽器の物理モデリングを研究するプロジェクト。仮称は古ノルド語の [hljómr](https://oldnorsedictionary.com/home/word/hljomr)（音・旋律）に由来する。初めの音源はグランドピアノの **Nocturne Lab**。実装言語はRust。プラグインの構築と検査には [VOLUND](https://github.com/kajisho5/volund) を用いる。

**再開する人は [AGENTS.md](AGENTS.md) と [docs/HANDOFF.md](docs/HANDOFF.md) を読む。** 最新の作業、再現手順、根拠、未検証項目、次の検査を引き継ぎ文書にまとめた。

|場所|内容|
|---|---|
|[instruments/piano/physics](instruments/piano/physics)|88鍵の物理計算、固定入力、回帰テスト|
|[instruments/piano/nocturne-lab](instruments/piano/nocturne-lab)|CLAP・VST3の音源、設定、設計|
|[instruments/piano/private-core](instruments/piano/private-core)|連続ペダル入力を受け取る研究用VOLUND依存コード|
|[instruments/piano/tools](instruments/piano/tools)|Linuxの検査用ホスト、音量・音色・消音の検査、試奏用データの変換|
|[instruments/piano/reference](instruments/piano/reference)|実験05のC++参照実装。比較のために固定|
|[instruments/piano/licenses](instruments/piano/licenses)|VOLUNDと関連素材のライセンス・告知|
|[物理モデリング研究](https://drive.google.com/drive/folders/1yEPt22rnuf7JnyJHJ2Gd6vghDrKQ101S)|試聴音源、実験原本、研究日誌、発明候補、特許資料|

### iPhoneから次の作業を依頼する

> HLJOMRのAGENTS.mdとdocs/HANDOFF.mdを読み、最新の履歴と進行中のPRを照合してください。I-018の実験12を起点に、強弱による音色と音量のつながりを88鍵で調べ、音域の境目や中間の強さで不自然に変わる箇所を優先してください。変更した場合は理由、結果、未確認点を記録し、VOLUNDに共通の不足があれば公開可能な最小例だけをIssue化してください。

### 物理モデルの確認

リポジトリ直下で実行する。VOLUNDのインストールはこの検査には不要。

```sh
RUSTC_WRAPPER=sccache cargo test --locked --offline --release --manifest-path instruments/piano/physics/Cargo.toml --lib --test regression --test response
```

### Linux の実プラグイン検査

Rust 1.101.0、sccache、[固定版の VOLUND](https://github.com/kajisho5/volund/tree/afdc4ca5699f507e753d9b36fca50eb5db9c49af)、Python 3 と NumPy を用意する。

```sh
cd instruments/piano
sh tools/verify.sh
```

音源と検査ホストのビルドに Cargo と sccache を使用。変更のない成果物は Cargo が再利用し、対象のライブラリは sccache がローカルで再利用する。コンパイラ本体は内部で rustc を使う。結果は results/ に出力。Drive の資料はアクセス制限付き。

実験12の通常検査は、5鍵を4段階で打鍵してCLAPとVST3の一致と音色の変化を調べる。WAVは自動生成しない。試奏室の49鍵への拡張検査と任意の書き出しは[検査の再現](docs/HANDOFF.md#検査の再現)を参照。

個々の第三者コードに適用される許諾と、独自の研究成果の取り扱いを区別する。製品の配布条件と特許出願の判断は未確定。

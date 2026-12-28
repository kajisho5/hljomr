# HLJOMR ｜ ヒョームル

楽器の物理モデリングを研究するプロジェクト。仮称は古ノルド語の [hljómr](https://oldnorsedictionary.com/home/word/hljomr)（音・旋律）に由来する。初めの音源はグランドピアノの **Nocturne Lab**。実装言語はRust。プラグインの構築と検査には [VOLUND](https://github.com/kajisho5/volund) を用いる。

**再開する人は [AGENTS.md](AGENTS.md) と [docs/HANDOFF.md](docs/HANDOFF.md) を読む。** 最新の作業、再現手順、根拠、未検証項目、次の検査を引き継ぎ文書にまとめた。

|場所|内容|
|---|---|
|[shared/microphones](shared/microphones)|楽器共通の音色・指向性・近接効果・軸外補正・到達時間・Web Audioの直接音処理、スネア上下の配置例|
|[instruments/piano/live-wasm](instruments/piano/live-wasm)|実験33〜51の88鍵の連成計算、試奏室のリアルタイム演奏、精度と速度の再現手順|
|[音域別の研究](instruments/piano/live-wasm/study/README.md)|88鍵の比較表と実機に近づけるための72項目|
|[instruments/piano/midi-mixer](instruments/piano/midi-mixer)|試奏室のRust／WebAssemblyによる打鍵の分割合成|
|[instruments/piano/physics](instruments/piano/physics)|88鍵の物理計算、固定入力、回帰テスト|
|[instruments/piano/nocturne-lab](instruments/piano/nocturne-lab)|CLAP・VST3の音源、設定、設計|
|[instruments/piano/private-core](instruments/piano/private-core)|連続ペダル入力を受け取る研究用VOLUND依存コード|
|[instruments/piano/tools](instruments/piano/tools)|Linuxの検査用ホスト、音量・音色・消音の検査、試奏用データの変換|
|[instruments/piano/reference](instruments/piano/reference)|実験05のC++参照実装。比較のために固定|
|[instruments/piano/licenses](instruments/piano/licenses)|VOLUNDと関連素材のライセンス・告知|
|[物理モデリング研究](https://drive.google.com/drive/folders/1yEPt22rnuf7JnyJHJ2Gd6vghDrKQ101S)|試聴音源、実験原本、研究日誌、発明候補、特許資料|

### iPhoneから次の作業を依頼する

> HLJOMRのAGENTS.mdとdocs/HANDOFF.mdを読み、最新の履歴と進行中のPRを照合してください。EXP-MIC-01とMIDIの分割再生の結果を起点に、実機校正に利用できる測定資料の許諾と特許の調査範囲を確認し、マイクモデルを検証してください。変更した場合は理由、結果、未確認点を記録し、VOLUNDに共通の不足があれば公開可能な最小例だけをIssue化してください。

### 物理モデルの確認

リポジトリ直下で実行する。VOLUNDのインストールはこの検査には不要。

```sh
RUSTC_WRAPPER=sccache cargo test --locked --offline --release --manifest-path instruments/piano/physics/Cargo.toml --lib --test regression --test response
```

### Linux の実プラグイン検査

Rust 1.101.0、sccache、[固定版の VOLUND](https://github.com/kajisho5/volund/tree/0f35b1dfe4a3c1d8954c37219db161fe8e285e85)、Python 3 と NumPy を用意する。

```sh
cd instruments/piano
sh tools/verify.sh
```

音源と検査ホストのビルドに Cargo と sccache を使用。変更のない成果物は Cargo が再利用し、対象のライブラリは sccache がローカルで再利用する。コンパイラ本体は内部で rustc を使う。結果は results/ に出力。Drive の資料はアクセス制限付き。

実験14では複弦のうなりと未打鍵弦の共鳴を検査する。代表5鍵でCLAPとVST3の一致を確認し、88鍵×4段階の打鍵で音量と音色の変化を調べる。WAVは自動生成しない。試奏室の88鍵の変換と任意の書き出しは[検査の再現](docs/HANDOFF.md#検査の再現)を参照。

実験15では、調律差0〜3セントと響板の結合0・50・100%の組み合わせを調べた。[測定結果と再現手順](docs/HANDOFF.md#実験15の条件と結果)に、うなりの谷と無打撃で開放したC5の影響をまとめた。標準設定は実験14と同じ。

実験16では[中央ドの基音と第2部分音](docs/HANDOFF.md#実験16の条件と結果)の調律差を分けた。中央ドを短く弾いたとき、共鳴を受ける上のドの調律が後半の余韻に大きく影響した。[実験16の再現](docs/HANDOFF.md#実験16の再現)を参照。

実験17では共鳴を受ける上のドの調律差を変えた。基音にだけ差を付けると最初の1秒と次の1秒で音量の関係が逆転した。[5区間の測定結果](docs/HANDOFF.md#実験17の条件と結果)と[再現手順](docs/HANDOFF.md#実験17の再現)を参照。

実験18では[弦と響板の振動](docs/HANDOFF.md#実験18の条件と結果)を同時に観測した。1本ずつの弦の振動が弱くなっていても、2本の打ち消しが減ると響板の振動が強まった。直接打鍵の調律差も8段階で確認した。[実験18の再現](docs/HANDOFF.md#実験18の再現)を参照。

実験19では[音域と強さによる消え際の違い](docs/HANDOFF.md#実験19の条件と結果)を120条件で調べた。原音全体ではA4とC5で1回だけ弱く戻る候補が見つかった。[実験19の再現](docs/HANDOFF.md#実験19の再現)を参照。

実験20では[室温と湿度へのピアノ各部の追従](docs/HANDOFF.md#実験20の条件と結果)を11状態と4つの対照で調べた。今回のモデルでは、音程には弦長と張力、共鳴後半には響板の振動特性の影響が大きかった。部材の応答係数は実機未校正。[実験20の再現](docs/HANDOFF.md#実験20の再現)を参照。

実験21では[響板の質量・剛性・損失](docs/HANDOFF.md#実験21の条件と結果)を19状態で比較した。今回のモデルでは固有振動数の移動だけで共鳴後半の差の大部分が再現された。[実験21の再現](docs/HANDOFF.md#実験21の再現)を参照。

実験22〜26では[響板の9モード](docs/HANDOFF.md#実験22響板の9モード)、音域、離鍵・ペダル、調律基準A4＝440 Hzと442 Hzを比較した。発音前の取消が別チャンネルの完全消音を妨げる不具合も修正した。[再現と検査](docs/HANDOFF.md#実験2226の再現と検査)を参照。

個々の第三者コードに適用される許諾と、独自の研究成果の取り扱いを区別する。製品の配布条件と特許出願の判断は未確定。

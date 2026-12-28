# HLJOMR ｜ ヒョームル

楽器の物理モデリングを研究するプロジェクト。仮称は古ノルド語の [hljómr](https://oldnorsedictionary.com/home/word/hljomr)（音・旋律）に由来する。初めの音源はグランドピアノの **Nocturne Lab**。実装言語はRust。プラグインの構築と検査には [VOLUND](https://github.com/kajisho5/volund) を用いる。

**再開する人は [AGENTS.md](AGENTS.md) と [docs/HANDOFF.md](docs/HANDOFF.md) を読む。** 最新の作業、再現手順、根拠、未検証項目、次の検査を引き継ぎ文書にまとめた。

## グランドピアノを弾く

[試奏室で801と900を聴き比べる](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=900) ｜ [88鍵の同時連打を試す](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=900&listen=duet&live=burst)

試奏室は所有者限定。公開している研究コードから物理計算と数値検証を再現できる。実録音は単音の分析にだけ使い、演奏時は弦、駒、響板、筐体などの振動から音を合成する。

**2026年12月29日 JST　試奏モデル900、追加検証906まで。** 801と比べ、約1秒後の音量変化の平均絶対誤差は有効255条件で4.64→4.28 dB。最高域の倍音比は7.82→7.91 dBに悪化し、G6とG♯6の強打の消え方にも課題が残る。仮想出力では連弾・マイク2本と4本で各23,760打を補間・途中無音とも0で再生。実機での連続再生と聴感は未確認。プラグイン化は保留中。

|知りたいこと|記録|
|---|---|
|各鍵は録音とどれだけ違うか|[88鍵×3強度の比較](instruments/piano/live-wasm/study/paths/keys.csv) ｜ [測定方法と聴き方](instruments/piano/live-wasm/study/paths/README.md)|
|どの響きが重なるか|[実験802〜900の全99件](instruments/piano/live-wasm/study/paths/index.csv) ｜ [11経路の寄与](instruments/piano/live-wasm/study/paths/paths.csv)|
|弱打の背景雑音、最低域の巻線、処理時間はどうか|[追加検証901〜906](instruments/piano/live-wasm/study/paths/REVIEW.md) ｜ [高速化の方法と限界](docs/PERFORMANCE.md)|
|これまでのピアノ実験をたどる|[研究分野と実験番号の一覧](instruments/piano/live-wasm/study/README.md) ｜ [変更履歴と次の検証](docs/HANDOFF.md)|
|他の楽器でも使えるものは何か|[共通マイク](shared/microphones/README.md) ｜ [25対象・54配置例](shared/microphones/PLACEMENTS.md) ｜ [権利調査](shared/microphones/RIGHTS.md) ｜ [人体の反射・遮蔽・吸音](shared/human-acoustics/README.md)|

## ソースコードと資料

|場所|内容|
|---|---|
|[live-wasm](instruments/piano/live-wasm/README.md) ｜ [physics](instruments/piano/physics)|試奏室のRustとWebAssembly、88鍵の連成計算、固定入力と回帰テスト|
|[midi-mixer](instruments/piano/midi-mixer/README.md)|打鍵の分割合成の研究記録|
|[nocturne-lab](instruments/piano/nocturne-lab) ｜ [private-core](instruments/piano/private-core)|既存のCLAP・VST3試作、ペダル入力、VOLUND依存部分|
|[tools](instruments/piano/tools) ｜ [reference](instruments/piano/reference)|Linuxの検査ホストと実験05の固定C++参照実装|
|[licenses](instruments/piano/licenses) ｜ [非公開原本](https://drive.google.com/drive/folders/1yEPt22rnuf7JnyJHJ2Gd6vghDrKQ101S)|ライセンスと告知。音声・発明資料の原本はアクセス制限付き|

### 物理モデルの確認

リポジトリ直下で実行する。VOLUNDのインストールはこの検査には不要。

```sh
RUSTC_WRAPPER=sccache cargo test --locked --offline --all-features --release --manifest-path instruments/piano/physics/Cargo.toml --lib --test regression --test response
```

### Linuxの既存プラグイン試作を検査する

Rust 1.101.0、sccache、[固定版の VOLUND](https://github.com/kajisho5/volund/tree/0f35b1dfe4a3c1d8954c37219db161fe8e285e85)、Python 3 と NumPy を用意する。

```sh
cd instruments/piano
sh tools/verify.sh
```

音源と検査ホストのビルドに Cargo と sccache を使用。変更のない成果物は Cargo が再利用し、対象のライブラリは sccache がローカルで再利用する。コンパイラ本体は内部で rustc を使う。結果は results/ に出力。Drive の資料はアクセス制限付き。

## 初期のピアノ実験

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

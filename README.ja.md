<h1><picture><source media="(prefers-color-scheme: dark)" srcset="site/files/logo-dark.svg"><img src="site/files/logo.svg" alt="HLJOMR" height="72"></picture></h1>

[English](README.md) · **日本語**

**100種類の楽器を、物理の計算だけで鳴らす。Rust製、録音なし。**

[ブラウザで弾く](https://hljomr.seventh-well.com/ja/) · [楽器一覧](#100種類の楽器) · [使い始める](#使い始める) · [しくみ](#しくみ) · [測定結果](#測定結果) · [研究記録](docs/disclosure/README.ja.md) · [引用](#引用)

HLJOMRは、弾いている間に楽器の音を計算します。フェルトのハンマーが弦を押し、弓が弦をつかんで放し、太鼓の膜がまわりの空気を動かす。その動きを解いて音にします。ソースに実際の楽器の録音は入っておらず、演奏中に読み込むこともありません。

だから、音の原因をそのまま変えられます。弓を駒に近づける、ハンマーを硬くする、太鼓を小さくする。音色もそれに合わせて変わります。

- **弾ける楽器が100種類**。グランドピアノやチェロから、箏やトーキングドラムまで。和音が弾け、弾く強さで音色が変わります。
- **Webページとプラグイン**。同じRustのコードがブラウザで動き、CLAP・VST3・AUとしてビルドできます。
- **測定結果を公開**。番号の付いた研究記録ごとに、方法・コード・結果・失敗・分かっていないことを載せています。
- **Apache 2.0**。独自のコード、ドキュメント、測定データに適用されます。

> [!NOTE]
> 研究の途中です。寸法や材料は設計値で、特定の1台を測ったものではありません。正式な聴き比べ試験もしていません。限界は[まだ分かっていないこと](#まだ分かっていないこと)にまとめています。

## 使い始める

### インストールせずに聴く

[hljomr.seventh-well.com](https://hljomr.seventh-well.com/ja/)を開き、楽器を選んで、マウス・タッチ・パソコンのキーボードで弾けます。

### WAVファイルに書き出す

必要なのは[Rust](https://rustup.rs/)だけです。最初はスピーカーの音量を下げてください。

```sh
cargo install --git https://github.com/kajisho5/hljomr hljomr

# 100種類の楽器と音域
hljomr list

# 1音ずつ順に
hljomr play koto koto.wav --notes "62 67 69"

# 和音
hljomr play piano chord.wav --notes "48+60+64+67"
```

音の高さはMIDI番号で、60が中央のドです。タイミングを細かく決めるときは、演奏データを書いて `--score` で渡します。1行に、秒・動作・音の高さ・強さ（1〜127）を並べます。

```text
0   on  60 100
1.5 off 60
3   end
```

### 違いを聴く

同じ中央のドを、フルートとクラリネットで鳴らしてみてください。

```sh
hljomr play flute flute.wav --notes 60
hljomr play clarinet clarinet.wav --notes 60
```

フルートは、音の始まりに息の音が聞こえます。クラリネットは、奇数番目の倍音が偶数番目より強いので、中がうつろな響きになります。以前の[単音モデル](shared/voices/README.ja.md)でも、空気の流れとリードを計算した音で同じ比較ができます。

### 音を変える

`hljomr source cello` で、その音を作っているファイルが分かります。変えるときは、リポジトリのコピーを使います。次のコマンドは、変更を入れてビルドし直してから鳴らします。

```sh
git clone https://github.com/kajisho5/hljomr.git
cd hljomr
cargo run --release --manifest-path shared/keisan/cli/Cargo.toml -- play cello cello.wav --notes 48
```

### プラグインをビルドする

プラグインは、Rust製のプラグインフレームワーク[VOLUND](https://github.com/kajisho5/volund)で作ります。Rust 1.91以降が必要です。足りないものがあれば、`volund doctor` がインストール用のコマンドを表示します。

```sh
cargo install --git https://github.com/kajisho5/volund

# リポジトリのコピーの中で、チェロのプロジェクトを書き出す
# 名前を付けなければ99種類すべて
hljomr plugins cello

# ビルドして、DAWが読み込む場所に置く
cd plugins/keisan/cello
volund forge --install
```

グランドピアノは[専用のプロジェクト](instruments/piano/keisan-grand/)です。[I-080](docs/disclosure/I-080/)でのビルドでは、1つの容量はWindowsで約1.5 MB、macOS（IntelとAppleシリコンの両対応）で約2.9 MBでした。小さなプラグインホストで確かめた段階で、DAWではまだ試していません。

以前のピアノプラグイン[Nocturne Response 0.1.0](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0)は、Windows・macOS・Linux用のビルド済みファイルをダウンロードできます。

### AIエージェントと一緒に使う

物理モデリング用のスキルを使うと、エージェントが近い楽器を探し、音を書き出し、ソースを変えて結果を確かめられます。Claude Codeでは次のとおりです。

```text
/plugin marketplace add kajisho5/hljomr
/plugin install hljomr@hljomr
```

[Agent Skills](https://agentskills.io/)に対応したほかのエージェントでは、Node.jsを入れて `npx skills add kajisho5/hljomr` を実行します。スキルに対応していない場合は[llms.txt](llms.txt)から読めます。

## 100種類の楽器

名前を押すと、設計・設定・実装計画の入ったフォルダが開きます。[楽器一覧](instruments/README.ja.md)には、IDと各ドキュメントへのリンクがあります。

- **弓で弾く弦（6）**：[バイオリン](instruments/violin/) · [ビオラ](instruments/viola/) · [チェロ](instruments/cello/) · [コントラバス](instruments/double-bass/) · [ヴィオラ・ダ・ガンバ](instruments/viola-da-gamba/) · [二胡](instruments/erhu/)
- **はじく弦とギター（13）**：[ハープ](instruments/harp/) · [クラシックギター](instruments/classical-guitar/) · [アコースティックギター](instruments/acoustic-guitar/) · [エレキギター](instruments/electric-guitar/) · [エレキベース](instruments/electric-bass/) · [ウクレレ](instruments/ukulele/) · [マンドリン](instruments/mandolin/) · [バンジョー](instruments/banjo/) · [リュート](instruments/lute/) · [ウード](instruments/oud/) · [シタール](instruments/sitar/) · [ブズーキ](instruments/bouzouki/) · [ツィター](instruments/zither/)
- **木管（18）**：[ピッコロ](instruments/piccolo/) · [フルート](instruments/flute/) · [アルトフルート](instruments/alto-flute/) · [バスフルート](instruments/bass-flute/) · [リコーダー](instruments/recorder/) · [オーボエ](instruments/oboe/) · [オーボエ・ダモーレ](instruments/oboe-damore/) · [イングリッシュホルン](instruments/english-horn/) · [クラリネット](instruments/clarinet/) · [E♭クラリネット（エスクラ）](instruments/eb-clarinet/) · [バスクラリネット](instruments/bass-clarinet/) · [コントラバスクラリネット](instruments/contrabass-clarinet/) · [ファゴット](instruments/bassoon/) · [コントラファゴット](instruments/contrabassoon/) · [ソプラノサックス](instruments/soprano-saxophone/) · [アルトサックス](instruments/alto-saxophone/) · [テナーサックス](instruments/tenor-saxophone/) · [バリトンサックス](instruments/baritone-saxophone/)
- **金管（13）**：[トランペット](instruments/trumpet/) · [ピッコロトランペット](instruments/piccolo-trumpet/) · [コルネット](instruments/cornet/) · [フリューゲルホルン](instruments/flugelhorn/) · [ホルン](instruments/horn/) · [トロンボーン](instruments/trombone/) · [アルトトロンボーン](instruments/alto-trombone/) · [バストロンボーン](instruments/bass-trombone/) · [ユーフォニアム](instruments/euphonium/) · [バリトンホーン](instruments/baritone-horn/) · [チューバ](instruments/tuba/) · [スーザフォン](instruments/sousaphone/) · [ワーグナーチューバ](instruments/wagner-tuba/)
- **鍵盤とフリーリード（12）**：[ピアノ](instruments/piano/) · [チェンバロ](instruments/harpsichord/) · [クラヴィコード](instruments/clavichord/) · [パイプオルガン](instruments/pipe-organ/) · [リードオルガン](instruments/reed-organ/) · [エレクトリックピアノ](instruments/electric-piano/) · [クラビネット](instruments/clavinet/) · [チェレスタ](instruments/celesta/) · [アコーディオン](instruments/accordion/) · [バンドネオン](instruments/bandoneon/) · [ハーモニカ](instruments/harmonica/) · [鍵盤ハーモニカ](instruments/melodica/)
- **音程のある打楽器（8）**：[ティンパニ](instruments/timpani/) · [グロッケンシュピール](instruments/glockenspiel/) · [シロフォン](instruments/xylophone/) · [マリンバ](instruments/marimba/) · [ビブラフォン](instruments/vibraphone/) · [チューブラーベル](instruments/tubular-bells/) · [スティールパン](instruments/steelpan/) · [ハンドパン](instruments/handpan/)
- **太鼓（13）**：[コンサートバスドラム（グランカッサ）](instruments/orchestral-bass-drum/) · [キックドラム](instruments/bass-drum/) · [スネアドラム](instruments/snare-drum/) · [タムタム（ドラム）](instruments/tom-tom/) · [フロアタム](instruments/floor-tom/) · [ロートタム](instruments/rototom/) · [コンガ](instruments/conga/) · [ボンゴ](instruments/bongos/) · [ジャンベ](instruments/djembe/) · [タブラ](instruments/tabla/) · [フレームドラム](instruments/frame-drum/) · [タンバリン](instruments/tambourine/) · [トーキングドラム](instruments/talking-drum/)
- **シンバルと小物（8）**：[ハンドシンバル](instruments/cymbals/) · [クラッシュシンバル](instruments/crash-cymbal/) · [ライドシンバル](instruments/ride-cymbal/) · [ハイハット](instruments/hi-hat/) · [銅鑼（タムタム）](instruments/tam-tam/) · [トライアングル](instruments/triangle/) · [カスタネット](instruments/castanets/) · [ウッドブロック](instruments/wood-block/)
- **和楽器（9）**：[箏](instruments/koto/) · [三味線](instruments/shamisen/) · [琵琶](instruments/biwa/) · [尺八](instruments/shakuhachi/) · [篠笛](instruments/shinobue/) · [笙](instruments/sho/) · [篳篥](instruments/hichiriki/) · [和太鼓](instruments/taiko/) · [小鼓](instruments/tsuzumi/)

[9つの編成例](ensembles/README.ja.md)では、オーケストラ、ビッグバンド、弦楽四重奏などに分けています。今は計画の段階で、合奏としての再生はこれからです。

## しくみ

### 音を出し続けるものによって、計算を変える

| 奏者がすること | 計算するもの | コード |
| --- | --- | --- |
| ピアノの鍵を弾く | フェルトのハンマー、1鍵に1〜3本のつながった弦、響板、ダンパーとペダル | [keisan-grand](instruments/piano/keisan-grand/engine/src/) |
| 箏をはじく | 13本の弦、動かせる柱（じ）、木の胴、柱の向こう側を押す手 | [keisan-koto](instruments/koto/keisan-koto/engine/src/) |
| ほかの弦をはじく | 硬さのある弦の倍音。はじく位置と幅で決まり、胴ともつながる | [modal.rs](shared/keisan/src/modal.rs) |
| 棒・膜・板を叩く | それぞれの揺れ方（モード）。叩く位置と触れている時間で決まる | [modal.rs](shared/keisan/src/modal.rs) |
| 聴き比べで選ばれた14種類を鳴らす | 触れている間の力。指やピック、弓の毛、ばち | [はじく](shared/keisan-pluck/src/)、[弓](shared/keisan-bow/src/)、[叩く](shared/keisan-strike/src/) |
| ほかの楽器を弓でこする、息を吹く | 弓・リード・唇・空気の流れの1周期を先に計算し、息や雑音、ビブラートを加えて鳴らす | [cycle.rs](shared/keisan/src/cycle.rs) |

楽器ごとの設定は、`instruments/<楽器名>/keisan.rs` という短いファイル1つです。

### 触れた瞬間から音になるまで

新しい研究バージョンでは、触れている間の力そのものを、弾いている最中に解きます。ハンマーの一打、指が弦を放す瞬間、弓の滑りの1回ずつが対象です。

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/disclosure/I-087/figures/hammer.ja.dark.svg"><img src="docs/disclosure/I-087/figures/hammer.ja.light.svg" width="400" alt="動いている弦にハンマーが当たる。フェルトが縮んで押し返し、弦が波を運んでいく。"></picture>

フェルトは、縮むほど強く押し返し、その途中でエネルギーを失います。縮みを $`\delta`$、硬さを $`K`$、指数を $`p`$、損失の時間を $`\tau_f`$ とすると、弦を押す力は次の式になります。

```math
F = \max\left(0,\; K\left[\delta^{\,p} + \tau_f\,\frac{d(\delta^{\,p})}{dt}\right]\right)
```

ハンマーが届いたとき、弦はもう揺れています。だから同じ音を続けて弾いても、毎回同じ始まり方にはなりません。弱く弾くとフェルトは柔らかいままで、音は暗くなります。強く弾くと硬くなり、音は明るくなります。録音を切り替えているわけではありません。

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/disclosure/I-087/figures/bow.ja.dark.svg"><img src="docs/disclosure/I-087/figures/bow.ja.light.svg" width="400" alt="弓の毛が弦をつかんで引っぱり、1周期に1回放す。奏者のモデルが音を聴いて高さを直す。"></picture>

弓で弾く弦は、くっつくことと滑ることを繰り返します。力が弱すぎると高い音に裏返り、強すぎるときしみます。プログラムは触れている点の摩擦を追い、奏者のモデルが音の高さを保ちます。

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/disclosure/I-087/figures/pluck.ja.dark.svg"><img src="docs/disclosure/I-087/figures/pluck.ja.light.svg" width="400" alt="指が弦を引いて放す。駒が動きを胴に伝え、胴が空気を動かす。"></picture>

指先はゆっくり弦を放すので、音が柔らかくなります。ばちやピックはすぐ放すので、明るいままです。どの高さの音が外へ出るかは、胴が決めます。

式・記号・使える数値の範囲・別のやり方は[I-087](docs/disclosure/I-087/README.ja.md)にあります。同じ内容を[論文](docs/disclosure/I-088/)の形にもまとめました（[PDF](docs/disclosure/I-088/paper.en.pdf)）。

### 今聴いているのは、どのバージョンか

| バージョン | 楽器の数 | 状態 |
| --- | --- | --- |
| 弾けるモデル：[ピアノ](docs/disclosure/I-076/)、[ほかの99種類](docs/disclosure/I-077/)、[箏](docs/disclosure/I-083/)、[耳で選んだ14種類](docs/disclosure/I-096/README.ja.md) | 100 | Webページとプラグインで鳴る音 |
| [接触から計算するモデル](docs/disclosure/I-089/README.ja.md)：[ピアノ](instruments/piano/keisan-grand-strike/engine/)、[はじく弦](shared/keisan-pluck/)、[弓](shared/keisan-bow/)、[太鼓・鍵盤打楽器・シンバルなど](docs/disclosure/I-091/README.ja.md)、[管楽器](docs/disclosure/I-093/README.ja.md)、[エレキギターなど](docs/disclosure/I-094/README.ja.md) | 99 | 14種類は弾けるモデルに入った。残りは実験中で、人が聴き比べて選んだ後にだけ入れ替える |
| [単音モデル](shared/voices/README.ja.md)と[バイオリン](instruments/violin/README.ja.md) | 99 | 以前の研究。楽器の中の相互作用を、1音ずつ計算する |
| [ピアノの研究用エンジン](docs/PIANO-NOTES.ja.md) | 1 | 以前の研究。音色、調律、マイク、処理時間を扱う |

実験中のバージョンを聴くには、上の演奏データを `score.txt` に保存して次を実行します。

```sh
cargo run --release --locked --manifest-path shared/keisan-bow/Cargo.toml -- cello score.txt cello.wav
```

## 測定結果

公開されている実測値があれば、それと比べます。なければ、物理的な限界と比べます。

<img src="docs/disclosure/I-089/figures/felt.ja.png" width="720" alt="折れ線グラフ。フェルトを硬くすると、ピアノのはっきり出る最も高い倍音が、公開されている実物の値に近づく。">

| 確かめたこと | 結果 | 記録 |
| --- | --- | --- |
| すべてのプラグインがWindowsとmacOSでビルドでき、動くか | 100種類すべてビルドできた。最大音量はLinuxと0.002 dB以内で一致 | [I-080](docs/disclosure/I-080/) |
| ピアノの中央のドを強く弾いたとき、高い成分まで出るか | 4.4 kHzから6.8 kHzへ。実物は約7 kHz | [I-089](docs/disclosure/I-089/README.ja.md) |
| ピアノの余韻は十分に長いか | 20 dB下がるまで、7鍵の平均で0.88秒から1.34秒へ。実測したアップライトは2.4秒。**まだ短い** | [I-089](docs/disclosure/I-089/README.ja.md) |
| 弓の弦は、規則正しく滑るか | 6種類すべて、試したどの強さでも94%以上の鍵で規則正しい。前は最も悪い組み合わせで48% | [I-089](docs/disclosure/I-089/README.ja.md) |
| 自動の音の判定は、ピアノらしさを高く評価したか | いいえ。上の直しの後、「ピアノ」の点は0.58から0.54になった。**測定値が良くなっても、点は上がらなかった** | [I-089](docs/disclosure/I-089/README.ja.md) |

### 人が聴かずに、どこまで詰められるか

接触から計算するモデルは、誰も聴かないうちに、AIエージェントが測定値だけを頼りに作り、直してきました。そこで実験をしました。[I-090](docs/disclosure/I-090/README.ja.md)では、28組について、測定値がどちらのバージョンを良いと言うかを先に記録し、ほかの楽器でも同じことをしました。その後、1人が59組を、どちらか知らずに聴きました。**はっきり選ばれた28組のうち、測定値の予想と一致したのは17組で、書いておいた自信の程度と変わりませんでした。** ピアノのハンマーが硬すぎることなど、数値では見つからなかった欠点を耳が見つけました。結果は[I-095](docs/disclosure/I-095/README.ja.md)にあります。

## まだ分かっていないこと

- **本物らしさ**：聴いた人が本物の楽器と思うかどうかは、試験していません。
- **実物との対応**：寸法と材料は一般的な値です。特定の1台に合わせたモデルはありません。
- **DAW**：プラグインは別のホストで確かめただけで、DAWでは試していません。
- **簡略化**：弾けるモデルの管楽器と金管は、計算済みの1周期を繰り返すので、吹き方を変えても上の音に移ったり裏返ったりしません。太鼓と鍵盤打楽器の多くは、接触と空気の計算を簡略化しています。
- **合奏**：100種類が1つに入ったプラグインはありません。

各研究記録の最後に、失敗と未解決の点を載せています。

## フォルダの案内

| 場所 | 内容 |
| --- | --- |
| [`instruments/`](instruments/README.ja.md) | 楽器ごとのフォルダ。設計・計画・設定。ピアノ・バイオリン・箏はエンジンも入っている |
| [`shared/keisan/`](shared/keisan/) | 弾けるモデルのエンジン、プラグインの書き出し、動く楽器の図 |
| [`shared/keisan-pluck/`](shared/keisan-pluck/)、[`shared/keisan-bow/`](shared/keisan-bow/)、[`keisan-strike/`](shared/keisan-strike/) | 接触から計算するモデル。14種類の楽器が使う |
| [`shared/voices/`](shared/voices/README.ja.md) | 以前の単音モデル |
| [`shared/microphones/`](shared/microphones/README.ja.md)、[`shared/human-acoustics/`](shared/human-acoustics/README.ja.md) | マイクと、部屋にいる人 |
| [`ensembles/`](ensembles/README.ja.md) | 9つの編成例 |
| [`docs/acoustics/`](docs/acoustics/README.ja.md) | 物理の短い説明と計算式 |
| [`docs/disclosure/`](docs/disclosure/README.ja.md) | 番号の付いた研究記録。データ、プログラム、照合表 |
| [`agent/`](agent/) | AIエージェント用のスキルとスクリプト |
| [`site/`](site/) | Webページ |

弾けるモデルのテストは、次のコマンドで動きます。

```sh
cd shared/keisan && cargo test --release --locked
```

## 研究と検証

研究記録には、番号・日付・SHA-256の照合表が付いています。公開した記録は書き換えません。間違いは、新しい番号で、何が違っていたかを書いて訂正します。[履歴全体の確かめ方](docs/disclosure/README.ja.md)は、GitとPythonだけで実行できます。

方法を公開しているのは、誰でも読んで使い、発展させられるようにするためと、先行技術として記録に残すためです。[米国](docs/disclosure/I-074/prior-art.md)と[日本](docs/disclosure/I-078/prior-art-jp.md)の特許との比較は、技術の違いを書いたものです。法律上の助言ではありません。

読み始めるなら：

- [I-087](docs/disclosure/I-087/README.ja.md)：叩く弦・はじく弦・弓の弦の式
- [I-091](docs/disclosure/I-091/README.ja.md)：太鼓、棒、シンバル、スチールパン、エレクトリックピアノの式
- [I-093](docs/disclosure/I-093/README.ja.md)：リード、金管、自由リード、笛、オルガンの式
- [I-102](docs/disclosure/I-102/README.ja.md)：胴の中の打ち消し合いまで計算して、隣り合う鍵の音量をそろえる
- [I-101](docs/disclosure/I-101/README.ja.md)：サックスとクラリネットの吹き方を、鳴り始めの速さも見て鍵ごとに選ぶ
- [I-099](docs/disclosure/I-099/README.ja.md)：管楽器の音を、舌で始めて舌で切る
- [I-098](docs/disclosure/I-098/README.ja.md)：一定の風で鳴らすパイプオルガンと、木管楽器の音域の切り替え位置
- [I-097](docs/disclosure/I-097/README.ja.md)：リードの音が別の高さに裏返る原因と、減らし方
- [I-095](docs/disclosure/I-095/README.ja.md)：I-090・I-091・I-094の予想と、人が聴いた答え
- [I-094](docs/disclosure/I-094/README.ja.md)：エレキギター、エレキベース、クラヴィネット、クラヴィコードの式
- [I-089](docs/disclosure/I-089/README.ja.md)：測定で見つかった間違いと、その直し方
- [I-077](docs/disclosure/I-077/)：99種類が1つのエンジンを使うしくみ
- [I-074](docs/disclosure/I-074/)と[I-075](docs/disclosure/I-075/)：全100種類の実験的な設計と実装計画
- [ピアノの研究記録](docs/PIANO-NOTES.ja.md)：以前のピアノを、実験ごとにたどる

## 引用

弾けるモデル、または全体を引用するときは、[I-084のアーカイブ](https://doi.org/10.5281/zenodo.25855448)（DOI `10.5281/zenodo.25855448`）を使ってください。詳しくは[CITATION.cff](CITATION.cff)にあります。それより後の研究は、番号とコミットを書いてください。

以前の研究には、それぞれDOIがあります。[100種類の単音モデル](docs/disclosure/I-073/)（[BibTeX](docs/disclosure/I-073/instruments.bib)）、その[全体](https://doi.org/10.5281/zenodo.25823373)、[ピアノモデル](https://doi.org/10.5281/zenodo.25824796)、[Nocturne Response 0.1.0](https://doi.org/10.5281/zenodo.25822864)です。

## ライセンス

独自のコード、ドキュメント、測定データは[Apache License 2.0](LICENSE)で公開しています。帰属表示と例外は、[NOTICE](NOTICE)と[第三者のライセンス](instruments/piano/licenses/)を見てください。

名前は、古ノルド語で「音」「旋律」を表す *hljómr* から付けました。

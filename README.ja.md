<h1><picture><source media="(prefers-color-scheme: dark)" srcset="site/files/logo-dark.svg"><img src="site/files/logo.svg" alt="HLJOMR" height="72"></picture></h1>

**[100種類の楽器を、ブラウザで弾く](https://hljomr.seventh-well.com/ja/)**

日本語 · [English](README.md) · [Apache-2.0](LICENSE)

[全100楽器の設計・比較実験案](docs/disclosure/I-074/) · [米国特許19件の調査範囲](docs/disclosure/I-074/prior-art.md)

[100種類の楽器と設計案](instruments/README.ja.md) · [9つの編成例](ensembles/README.ja.md) · [計算式と比較手順](docs/acoustics/) · [設計資料の公開履歴](docs/disclosure/)

[全体のDOI](https://doi.org/10.5281/zenodo.25855448) · [以前のモデルの個別DOI一覧](docs/disclosure/I-073/) · [CSV](docs/disclosure/I-073/instruments.csv) · [BibTeX](docs/disclosure/I-073/instruments.bib) · [以前のモデル全体のDOI](https://doi.org/10.5281/zenodo.25823373) · [ピアノ物理モデルのDOI](https://doi.org/10.5281/zenodo.25824796)

[Nocturne Response 0.1.0 配布版](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0) · [配布版のDOI](https://doi.org/10.5281/zenodo.25822864) · [Mac署名・公証の対象](instruments/piano/nocturne-response/MAC-SIGNING.md) · [ピアノ実験1762〜1891](docs/disclosure/I-067/) · [100楽器の引用索引](docs/disclosure/I-067/instruments.md)

HLJOMR（ヒョームル）は、楽器が音を生み出す仕組みをRustで再現する研究プロジェクトです。名前は古ノルド語で音や旋律を意味する [hljómr](https://oldnorsedictionary.com/home/word/hljomr) に由来します。最初の楽器は88鍵のグランドピアノ **Nocturne Lab** です。

## AIと一緒に使う

100種類とも、和音を弾けてプラグインにもできる[音源](docs/disclosure/I-077/)があります。物理モデリング用のスキルを入れると、AIが楽器の一覧を調べ、WAVに書き出し、変更するソースを見つけられます。楽器のモデルに関する作業を頼むと読み込まれます。

Claude Codeでは次の2行です。

```text
/plugin marketplace add kajisho5/hljomr
/plugin install hljomr@hljomr
```

[Agent Skills](https://agentskills.io/) に対応したほかのAIでは、Node.jsを入れて次を実行します。

```sh
npx skills add kajisho5/hljomr
```

スキルを使えないAIには [llms.txt](llms.txt) を読ませてください。

## これまでの研究

[防衛的公開 I-059](docs/disclosure/I-059/) では弦間の振動伝達、管内圧とベル放射、打撃・撥弦の接触時間、ピアノのフェルト損失を記録しています。98楽器の最大強度・48 kHz・単音2秒間の7,154条件で、保護前の出力上限超過は138件から0件になりました。実器音域外も含む数値検査です。

第2の楽器は[バイオリン](instruments/violin)です。最初の試作では1本ずつ弦を鳴らし、同じA4でも弓を駒に近づけると音色がどう変わるかを聴き比べられます。4弦の[測定結果372件](instruments/violin/results.csv)も公開しています。

[残り98種類の楽器](shared/voices/)もRustで単音を鳴らせます。弓、撥弦、気流、打撃の違いを試す初期モデルです。[基準392件と追加294件](docs/disclosure/I-056/)で発音と減衰を確認しました。実器との音色比較、合奏、これら98種類のプラグイン化は今後の課題です。

鍵を一つ押すと、ハンマーが弦を打ち、振動が駒から響板へ伝わります。その振動は、打っていない弦にも伝わります。Nocturne Lab ではこの相互作用を計算し、マイクの位置や奏者の姿勢によって聴こえ方がどう変わるかを調べています。実際のピアノの録音は、合成した音との比較に使います。

[実験一覧](instruments/piano/live-wasm/study/README.md) · [全88鍵の測定データ](instruments/piano/live-wasm/study/scale1500/keys.csv) · [リアルタイム処理の検証](docs/PERFORMANCE.md)

## 研究結果

### 高音の余韻で、どの倍音が残るか

C♯6の金属的な響きと、D♯6が電子音のように細く聞こえる現象を調べました。モデル1761では、弦のピッチを保ちながら、第2部分音の強さと減衰を鍵ごとに調整しました。最高域は打ち始めの突出を抑え、余韻を残しました。

34鍵を3段階の強さで弾き、各音を4つの時間帯に分けて測定しました。中打の350〜650ミリ秒では、B5からG6で隣り合う鍵の第2部分音と基音の比の差が、平均7.17 dBから2.12 dBに縮まりました。強打の750〜1,000ミリ秒では3.26 dBから3.30 dBに増えました。聴感上の自然さは別に検証します。

[測定条件と新旧のデータ](instruments/piano/live-wasm/study/colour1761/README.md) · [試奏室でD♯6を弾く（所有者限定）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/studio.html?model=1761&note=87&strike=medium)

### 隣の鍵と音色がつながるか

同じ強さでC6、C♯6、D6を弾くと、C♯6だけ高域の成分が突出しました。モデル1759では14鍵の直接音を調整し、C♯6の高域と低域の比が両隣の平均を上回る幅を11.04 dBから8.82 dBに抑えました。一方、G♯6は余韻が両隣に近づいたものの、打音の差は広がりました。

1,161演奏から1区間ずつ選んで調整前後の音を計算すると、1,075区間で測定値が狙った方向に動きました。直前に鳴った弦の響きで結果が変わるため、試奏室で同じ4秒間を聴き比べられるようにしました。演奏画面の初期音は1759です。

[試奏室（所有者限定）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/) · [測定方法と再検査](instruments/piano/live-wasm/study/timbre1759/README.md)

### VST3にしたときの容量と処理時間

Nocturne Concert 0.3.0はモデル1761を初期音とするVST3の試作です。旧版の1750と1759も選べます。展開後の容量はWindows x64で1.44 MB、macOSのIntel・Apple Silicon両対応版で2.89 MB、Linux x64で1.55 MBでした。Linux x64の検査ホストでステレオ出力を確認しました。48 kHzでプラグインが申告する遅延は12 msです。共有環境では6音の和音でも処理が期限を超えることがあり、実機のDAWでの検証が残っています。

[各ビルドの容量と検証範囲](instruments/piano/nocturne-concert/DESIGN.md) · [処理時間とメモリ](docs/PERFORMANCE.md#concert-1761)

### ピアノをどこから聴くか

同じC6の打鍵を、ピアノの原音、客席の前方・中央・後方、マイク2本で比較しました。16×22 mの仮想ホールでは、打鍵から客席に音が届くまで約19・29・39ミリ秒かかりました。試奏室では左右の位置も変えられます。マイクは1本ずつソロで聴き、それぞれの左右の定位を調整できます。

[聴く位置のモデルとC6の測定](instruments/piano/live-wasm/study/listening1758/README.md)

### 強打が小さく聞こえるとき

MAESTROの9年分、1,161演奏で約618万打を調べました。同じ鍵に強い入力と弱い入力が約2.6ミリ秒の間隔で届き、弱い方が先の強打を消してしまう例がありました。録音済みMIDIではハンマーが弦に届く前に入力が重なると、強い方の打撃を残します。手弾きの挙動は変えていません。

各演奏から選んだ1区間ずつで旧版と比較すると、早い離鍵で取り消された打撃は1,342件から0件に減りました。

[年別の結果](instruments/piano/live-wasm/study/corpus1754/results.md) · [検査と再現方法](instruments/piano/live-wasm/study/corpus1754/README.md)

### 高音の打ち始めと連打を別々に調整する

D♯6と、その1オクターブ上のD♯7では、耳に強く届く成分が違います。比較用の1750では、D♯6付近で打撃に反応する共鳴を弱め、D♯7付近では音の立ち上がりを抑えました。全88鍵を4条件で測ると、打鍵後180〜450ミリ秒の音量変化は1531と比べて最大0.21 dBでした。

同じ鍵を続けて弾くときは、前の振動と次の打撃が強め合うと推定した場合に限り、短時間だけ弦の損失を増やします。『ラ・カンパネラ』の演奏データで、中打の連打を位相で分けた2群の基音付近のレベル差は、D♯6で7.62から5.78 dB、D♯7で6.36から4.23 dBに縮まりました。間隔によっては、音が弱まりすぎる場合もあります。

[試奏室で比較（所有者限定）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1750&note=87&strike=medium) · [88鍵と連打の測定結果](instruments/piano/live-wasm/study/action1750/results.md) · [鍵盤の材質と隙間を調べた方法](instruments/piano/live-wasm/study/action1750/README.md)

### 高音の連打で打音が強まる条件

同じ強さでD♯7を4回弾くと、打鍵間隔が180ミリ秒のときは4打目が初打より5.43 dB強く、約0.21ミリ秒延ばすと3.60 dB弱くなりました。基音が約2,489 Hzのこの鍵では、前の音と次の音の重なり方が大きく変わります。D♯6ではハンマーの衝撃に反応する別の共鳴も上側の帯域に影響しました。

[連打の比較と鍵盤のモデル化の範囲](instruments/piano/live-wasm/study/metal1532/README.md) · [打鍵間隔のグラフ](instruments/piano/live-wasm/study/metal1532/phase.svg)

### 12平均律に基音をそろえる

モデル1531ではA4を440 Hzまたは442 Hzに設定できます。同じ鍵の弦と基音付近で鳴る補助振動をそろえ、駒から基音へ戻る力を弱めました。第2部分音以上には弦の硬さによる周波数のずれが残ります。

440 Hz設定で中打した全88鍵の基音付近を測ると、12平均律からの絶対偏差の中央値は2.825から0.034セントに縮まりました。基音がそろうと余韻も変わり、C♯6では打鍵後180〜450ミリ秒の音量が約6.7 dB上がりました。

[試奏室で1527と1531を比較（アクセス制限あり）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1531&note=69&strike=medium) · [鍵ごとの音程と余韻](instruments/piano/live-wasm/study/pitch1531/keys.md) · [測定方法](instruments/piano/live-wasm/study/pitch1531/README.md)

### 88鍵の調律と高音の強さを測る

モデル1527のA4は440 Hz設定で440.03 Hzでした。単音録音とA4をそろえて比較すると、C2〜B2の11鍵では録音より中央値で7.8セント高く、C3〜B5では各オクターブの差の中央値が±0.4セント以内でした。C6以上では音量が下がっても打鍵直後の音が相対的に強くなります。録音との比較は1台のグランドピアノに限られます。

[全鍵の調律表](instruments/piano/live-wasm/study/pitch1530/keys.md) · [グラフと測定方法](instruments/piano/live-wasm/study/pitch1530/README.md)

### 両隣の鍵から音色の調整量を計算する

モデル1524では録音との誤差が縮まっても、試奏でG♯5が突出して聞こえました。そこで1527ではG5とA5の間に自然につながるよう、合成音の測定から第2部分音の放射と駒の重みを逆算しました。校正に使わなかった4段階の打鍵で、第2部分音の強さが両隣の平均から外れる量は平均7.87から0.28 dBに縮まりました。初期の音量のばらつきは少し増えています。補正対象はG♯5だけです。

[試奏室で1524と1527を比較（アクセス制限あり）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1527&note=80&strike=medium) · [実験1525〜1527の計算式と結果](instruments/piano/live-wasm/study/continuity1527/README.md)

### G5からG♯5で急に音が明るくなる理由

試奏で指摘された境目は、モデル1518で駒の高域の調整が終わる位置でした。中打でG5からG♯5へ移ると、高い倍音を含む帯域と低い帯域の比は28.66 dB上がりました。録音での上昇は14.76 dBです。モデル1524では駒の結合を数鍵にわたって変え、上昇幅が12.13 dBになりました。F♯5〜A5の半音ごとの変化の平均絶対誤差は、3段階の打鍵で7.55から2.26 dBに縮まりました。中打のG♯5からA5には録音より明るさが残ります。

![中打の帯域比の変化。灰色の部分はG5とG♯5。黒は録音、橙は1518、緑は1524](instruments/piano/live-wasm/study/treble1524/boundary.svg)

C6付近では短い打音が目立ちました。C6は最初の響きを抑え、C♯6は第2部分音の直接放射を増やしました。C6〜G6の減衰の誤差はほぼ変わらず、1524は引き続き試奏候補です。

[試奏室で1518と1524を比較（アクセス制限あり）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1524&note=84&strike=medium) · [実験1519〜1524と再現手順](instruments/piano/live-wasm/study/treble1524/README.md)

### F♯5の余韻はどこで消えるか

F♯5を中くらいの強さで押さえ続けても、モデル1512では2秒近くで音が急に細くなりました。モデル1518では、F5〜G5の3本の弦の中心音高を保ち、弦同士の周波数差と基音の減衰を小さくしました。打鍵後1.9秒の相対レベルは−34.3から−26.3 dBに変わりました。録音は−21.4 dBで、0.7秒付近には合成音でまだ再現できていない膨らみがあります。

![F♯5を中打して保持したときの相対音量。黒は録音、橙は1512、緑は1518](instruments/piano/live-wasm/study/registers1518/comparison.svg)

B2〜A5の35鍵を3段階の強さで調べました。弦と駒の結合を見直すと、C4〜A♯4で高域の割合の平均絶対誤差が8.90から5.24 dBに縮まりました。D5〜G5では第5〜7部分音が録音に近づき、第8〜10部分音は離れました。C3の中打は基音が録音と同じ約131 Hzでした。音程を捉えやすくするために第2部分音を補いましたが、C3〜F♯3で高域の割合の誤差が増えたため、1518は比較用にしています。

[試奏室で1512と1518を比較（アクセス制限あり）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1518&note=78&strike=medium) · [実験1513〜1518と再現手順](instruments/piano/live-wasm/study/registers1518/README.md)

### C5の余韻と高い倍音

C5を中くらいの強さで弾くと、音の芯がいったん弱まり、再び膨らみます。最初に弱まる時刻は、比較録音で525 ms、モデル1500で1475 msでした。モデル1512では、3本の弦の平均音高を保って周波数差と打撃の配分を変え、575 msまで近づけました。

もう一つの違いは、打った直後に高い倍音が強く出ることです。弦と駒が互いを動かす強さを周波数に応じて抑えると、B4・C5・C♯5の3段階の打鍵で、第5〜7部分音の基音比の平均絶対誤差が24.08から8.52 dBに縮まりました。強く弾いたC5では第3部分音がまだ弱く、B4では録音にある余韻の谷を捉えられていません。1512は試奏用の候補です。

![C5を中打したときの基音の推移と各部分音の強さ。黒は録音、橙は1500、緑は1512](instruments/piano/live-wasm/study/c5_voice/comparison.svg)

[試奏室で聴き比べる（アクセス制限あり）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1512&note=72&strike=medium) · [実験1506〜1512](instruments/piano/live-wasm/study/c5_voice/README.md) · [前回の複弦の測定](instruments/piano/live-wasm/study/c5/README.md) · [駒の伝達](instruments/piano/live-wasm/study/bridge_p1/README.md)

### 低音から最高音まで、音量と余韻をどう揃えるか

モデル1500では、低音のミと前後の鍵で巻線から直接届く音の量を調整し、弱く弾いた高音は基音がゆっくり消えるようにしました。88鍵を3段階の強さで測り、録音と比較できる255条件を集計しました。モデル1400に比べ、鍵ごとの相対音量の平均絶対誤差は6.11から4.42 dBに、約1秒後の余韻は4.13から3.62 dBに縮まりました。

![音域別に比べたモデル1400と1500の録音との差。棒が短いほど誤差が小さい](instruments/piano/live-wasm/study/scale1500/comparison.svg)

A6〜C8の弱打は16鍵すべてで余韻が録音に近づいた一方、12鍵で倍音帯域比の誤差が増えました。1400と1500を比較用に残しています。試奏室は所有者限定です。

[実験1411〜1500の方法と結果](instruments/piano/live-wasm/study/scale1500/README.md) · [高低音の比較](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1500&song=extremes) · [全88鍵の半音階](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1500&song=scale88)

### 低音のミにどれだけ巻線の音を残すか

低音のミ（E1）を強く打鍵したとき、巻線から直接届く音を半分にすると、第5〜8倍音と第2〜4倍音の帯域比の誤差が5.34から0.92 dBに縮まりました。完全に消すと8.07 dBまで増えました。弱打では元の75%を残すほうが録音に近づきました。

[モデル1410](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1410&strike=bright)はE1の打鍵の強さに応じて、この成分だけを調整します。強打の最初の20ミリ秒の音量比は誤差が約0.90 dB増えたため、当時は試奏室の初期設定を1400に据え置きました。[実験1401〜1410の測定と離鍵の比較](instruments/piano/live-wasm/study/ablation/README.md)

### 弱く弾いた高音のレが、早く消えるのはなぜか

高音のレ（D6）を弱く弾くと、約1秒後の音量が録音より16.72 dBも低くなりました。原因を探るために、部品の寸法や材質など12項目を一つずつ変えました。ハンマーの質量を基準から8%軽くした場合と8%重くした場合で、出だしの倍音比には2.21 dBの差がありました。ところが約1秒後の相対音量の差はわずか0.005 dBで、駒を介した振動の伝わり方のほうが余韻に大きく影響しました。

モデル1400では響板の寸法を保ち、D6の打弦点を弦端から16.05 mmの位置から17.18 mmへ移しました。3本の弦の位相がずれていく速さを調整し、一部の高音では打鍵の強さに応じて第2部分音の量も変えました。

| 録音との平均絶対誤差 | 1300 | 1400 |
|---|---:|---:|
| D6の弱打で約1秒後に残る音量、1条件 | 16.72 dB | 6.71 dB |
| F5〜C8の出だしの倍音比、95条件 | 4.86 dB | 4.45 dB |
| 高音の弱打の基音、推定雑音床を10 dB以上上回る386区間 | 5.39 dB | 5.29 dB |
| D6の1秒以降の基音、3強度の33区間 | 4.45 dB | 5.16 dB |

D6の弱打は全体の音量が録音に近づいた一方で、基音の後半には課題が残りました。高音の出だしの倍音比は41条件で改善、25条件で悪化、29条件で同値です。調整と評価に同じ録音を使ったため、別のピアノとの比較や聴感による検証が必要です。

88鍵同時連打では、ハンマーが弦から離れた間の計算を省き、打鍵直後の処理時間のピークの中央値を2.36 msから2.02 msに短縮しました。同じ1400の高速化前後で35組の全標本が一致しました。処理時間の99パーセンタイルは、目標の2.67 msを超えています。

[実験1301〜1400の手順と結果](instruments/piano/live-wasm/study/material/README.md) · [弦の寸法図](instruments/piano/live-wasm/study/phase/scale.svg) · [部品ごとの影響](instruments/piano/live-wasm/study/material/sensitivity.csv) · [和音の測定](instruments/piano/live-wasm/study/material/chord_summary.csv)

## 手元で検証する

Rust 1.85以降とCargoがあれば、録音ファイルなしで物理モデルをテストできます。リポジトリのルートで実行してください。

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

ブラウザ向けの音源は[WebAssemblyのビルドと検証手順](instruments/piano/live-wasm/README.md)を参照してください。ビルドを繰り返す場合は `RUSTC_WRAPPER=sccache` を設定すると、コンパイル結果を再利用できます。

試奏室はアクセス制限付きです。モデル1300と1400を[高域の和音](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400)、[D6の強打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400&strike=bright)、[D6の弱打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400&strike=soft)で比較できます。[88鍵の連打テスト](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400&listen=duet&live=burst)も試せます。

## コードと資料

| 分野 | 内容 |
|---|---|
| [バイオリンの物理モデル](instruments/violin) | 弓と弦の摩擦、押弦、胴の共鳴、試聴と測定の手順 |
| [ピアノの物理モデル](instruments/piano/physics) | 弦、ハンマー、駒、響板、ペダルの相互作用 |
| [WebAssembly音源](instruments/piano/live-wasm) · [MIDI](instruments/piano/midi-mixer) | リアルタイム演奏と分割合成 |
| [マイク](shared/microphones) · [配置例](shared/microphones/PLACEMENTS.md) | 指向性、近接効果、音の到達時間、25種類の音源に対応する54通りの配置 |
| [人体の音響モデル](shared/human-acoustics) | 奏者や聴衆による反射、遮蔽、吸音 |
| [初期実験](docs/PIANO.md) · [プラグイン試作](instruments/piano/nocturne-lab) | 複弦と共鳴の検証、VOLUNDを使ったCLAP・VST3の試作 |

## ライセンス

HLJOMRは[Apache License 2.0](LICENSE)で公開しているオープンソースプロジェクトです。別途表示があるものを除き、このリポジトリの独自コード、文書、測定データに適用されます。再配布の際は[NOTICE](NOTICE)もご確認ください。

同梱のVOLUNDと第三者のコード・フォントには[それぞれのライセンスと帰属表示](instruments/piano/licenses)が適用されます。研究に使用した外部の録音やMIDIデータ、ビルド済みプラグインはこのリポジトリに含まれません。

[開発ガイド](AGENTS.md) · [研究の変更履歴](docs/HANDOFF.md) · [マイク関連の権利調査](shared/microphones/RIGHTS.md)

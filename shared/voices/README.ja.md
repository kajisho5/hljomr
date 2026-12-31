# 98楽器の単音試作 / 98 single-note voices

[楽器一覧](../../instruments/) · [初回測定](../../docs/disclosure/I-055/) · [追加検査と制限](../../docs/disclosure/I-056/) · [物理設計の初案](../../docs/acoustics/)

[I-059](../../docs/disclosure/I-059/)で他弦からの戻り、吹奏圧の変化、打撃・撥弦の接触時間と制振を追加しました。以下の初期実験の数値は当時の版のものです。

このディレクトリで Rust 1.85 以降を使います。音源は外部クレートや録音を使いません。試聴には FFmpeg の ffplay が必要です。モノ、48 kHz、f32le。音量を下げてから再生してください。

```sh
cargo run --offline --locked --release -- list
cargo run --offline --locked --release -- cello | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
cargo run --offline --locked --release -- shakuhachi 62 0.72 | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

引数は楽器名または3文字の識別子、実音のMIDI番号、操作強度です。後ろの2つを省略すると楽器ごとの基準音と強度0.72を使います。最初の1秒で発音、後の1秒で解放後の振動を出します。打楽器の減衰は打った時点から進みます。末尾のクリックを防ぐため試聴時だけ最後の150 msをフェードします。

The examples run from this directory. Use `list` for instrument names, three-letter codes, driver families and reference pitches. Pass a name or a code, an optional sounding MIDI note and an optional touch value from 0 to 1. Start with low monitor volume. The CLI sends two seconds of mono 48 kHz f32le to stdout. These are uncalibrated single-note models. There are no samples, effects, virtual microphones or ensemble players in this crate.

## 実装

各楽器の `instruments/<name>/voice.rs` が固有の励振・放射パラメータを持ち、[build.rs](build.rs)がビルド時にまとめます。[ライブラリ](src/lib.rs)は `BANK` の各要素について `start(rate, midi, touch)` で状態を作り、`render(&mut block)` と `release()` で駆動します。割り当てと共鳴係数の計算は初期化時に行います。現状の start は音声コールバック外で呼びます。内部状態は1音ごとに独立し、ブロック境界でリセットしません。

- レートは44,100〜96,000 Hz。基準A4は440 Hz。MIDI 24〜96の受付範囲は実在の演奏音域を意味しません。強度0で無音。出力は浮動小数点で、任意の音域や合算時のピークは保証しません。
- 損失を持つモードは回転角 2πf/r、1標本の振幅比 exp(−1/(τr)) の二次状態で更新します。r は計算レート、τ は秒です。全出力で12 Hzの一次直流除去を行います。gain は音量差とピークを抑える固定の試聴用係数です。実際の楽器間の音圧比には使えません。
- 音高・張力・調律差・共鳴・材質は設計時の仮定です。各設計書の次の比較計画には、まだ解いていない物理過程があります。

## bow

[擦弦5種類](src/bow.rs)。弦を弓位置 contact で2分し、それぞれの往復遅延に線形補間と反射損失を加えます。戻りの速度和と弓速の差から固着と滑りを判定します。friction は力と弦インピーダンスの効果をまとめた尺度です。内部2倍レートで計算し、駒側の波に air、body で定めた7個の共鳴を加えます。既存のバイオリンは別実装です。

## pluck

[撥弦・鍵盤19種類](src/struck.rs)。位置 point の三角形変位から部分音 n の速度を sin(π n point)/n に比例させ、操作強度で高域損失を変えます。stiffness を B として周波数は n f₁ √((1+B n²)/(1+B))。最大36モードを1本ずつ計算し、pair のある楽器は2 ms遅れでセント差を持つ2本目を加えます。pickup は観測位置、buzz は閾値を超えた変位に相当する信号の差分を混ぜる強さです。クラヴィコードやクラビネットにもこの近似を使い、タンジェントやゴム先端の運動は解いていません。

## pipe

[管・自由簧41種類](src/pipe.rs)。基準周波数を指定した振幅制限付きの周期運動で開口を近似し、気流、単簧、複簧、円筒管の簧、唇、自由簧の6つの非線形変換を使います。変換した流量で最大14個の管のモードと1個の広い共鳴を駆動します。円筒管は偶数次を抑え、エッジで鳴る楽器は歌口の偏りと気流雑音の直接経路を含めます。金管の opening は唇の静止開口の尺度、cup_hz はマウスピースの共鳴中心の仮定値です。内径・音孔から発振周波数を解く段階には達していません。detune は2つ目の周期運動のセント差です。

## strike

[打撃33種類](src/struck.rs)。材料ごとに仮定した比率 ratios と減衰時間 decay を与え、接触幅 contact_ms と強度から高域の励振量を決めます。膜の張力変化は過渡的な回転角の変化 sweep で近似します。金属板や響き線には減衰する散乱入力 rattle を加えます。タインの非線形出力とビブラフォンの共鳴の周期変化を分けます。個々の衝突や膜全体を有限要素で解く手法は使っていません。

## 検証 / Verification

```sh
cargo test --locked --offline
# Python 3 + NumPy
cargo run --offline --locked --release -- probe | python3 measure.py > /tmp/voices.csv
python3 compare.py target/release/hljomr-voices > /tmp/extra.csv
```

probe はヘッダーと生の標本を順に送ります。通常のプレーヤーには渡さないでください。数値は[初回報告](../../docs/disclosure/I-055/)を参照してください。再生用ファイルはリポジトリ外で作成します。

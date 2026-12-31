# From F♯5 to the upper register

[All studies](../) · [Piano overview](../../../)

This study checks the transition through A5 and the short attack that becomes noticeable around C6.

## Experiment log in Japanese

### F♯5からA5のつながりと、C6からの短い打音

2026年12月29日 JST ｜ I-039 ｜ [計画](PLAN.md) ｜ [主測定](index.csv) ｜ [鍵別の測定](candidate.csv) ｜ [半音ごとの変化](steps.csv) ｜ [平均絶対誤差](summary.csv)

試奏室で1518と1524を比較（アクセス制限あり）　[F♯5](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1524&note=78&strike=medium)・[G5](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1524&note=79&strike=medium)・[G♯5](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1524&note=80&strike=medium)・[A5](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1524&note=81&strike=medium)・[C6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1524&note=84&strike=medium)・[C♯6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1524&note=85&strike=medium)・[D6](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1524&note=86&strike=medium)

前回はG♯5とA5の各音の高域比を優先し、駒の調整をG5までに限った。試奏ではその境目で急に音が変わり、C6付近は木琴のように聞こえた。今回は半音上がるごとの変化と、打音から持続音への移り方を測った。試奏の印象を一つの数値で判定することはできない。既定は1400のまま。

![中打の上側と下側の帯域の比。灰色の範囲はG5とG♯5](boundary.svg)

## 1519〜1523　どの経路を変えるか

- [1519](base.csv)　E5〜G6の16鍵を弱・中・強で保持。中打のG5→G♯5は上側帯域比が+28.66 dB、録音は+14.76 dB。C6中打は最初の30 msのレベルが80〜160 msに対して+7.8 dB、録音は+5.4 dB。隣のC♯6では+8.2 dB、録音は+16.9 dBで、差の向きが逆だった。
- [1520](cross.csv)　駒の結合の周波数重みをF5から段階的に戻した。中打のG5→G♯5は+5.86 dBで、録音にある差も小さくなった。
- [1521](ring.csv)　複弦の中心音高を保って間隔と基音の損失を減らした。C♯6中打の1.9秒で−32.62から−36.4 dBまで沈んだ。最終版ではC♯6の分離幅を変えない。
- [1522](body.csv)　直接放射の16 msの成分を抑え、持続成分と第2部分音の比率を変えた。C6では録音に近づいたが、C♯6では打音がさらに弱まった。
- [1523](joint.csv)　上の3案を組み合わせた後、C♯6の立ち上がりと分離幅を戻し、打弦の重みを2方向に変えた。[強くする案](strong.csv)と[弱くする案](light.csv)では、C♯6中打の第2部分音がどちらも基音比−28 dB台。1518の−25.45 dBより弱く、録音の−17.74 dBから離れた。両案はG♯5周辺の複弦と損失にも差があり、全鍵で打弦だけの対照にはならない。いずれも通常版から除いた。

## 1524　試奏候補

G♯5で駒の重みを戻す量を調整。F♯5とG5で複弦の分離幅を小さくし、G♯5・A5は従来の分離幅で基音の損失を緩めた。C6〜D6ではハンマーの設定を維持し、既存の第2部分音の直接放射の係数をC♯6を中心に最大3倍とした。マイクでの各成分は重なるため、出力は同じ倍率にはならない。音響的な仮説であり、実際の部品の寸法から求めた値ではない。

|G5→G♯5での上側帯域比の変化|録音|1518|1524|
|---|---:|---:|---:|
|弱打|+14.25|+29.68|+14.96|
|中打|+14.76|+28.66|+12.13|
|強打|+9.75|+30.54|+13.63|

単位はdB。F♯5〜A5の3つの半音間隔×3強度で、上側帯域比の変化の平均絶対誤差は7.55→2.26 dB。G♯5→A5の中打は録音−9.20、1518は−4.49、1524は−3.59 dBで離れた。F♯5中打の0.7秒は−19.06→−17.9 dBで、録音−8.88 dBの膨らみはまだ小さい。4鍵で2.1 kHz以上の割合の誤差も3.47→4.30 dBに増えた。

C6中打の短い打音と持続音の差は+7.8→+6.5 dB。C♯6中打の第2部分音は−25.45→−22.93 dB。C6・C♯6の3強度で第2部分音の誤差は6.52→5.22 dB。一方、C6〜G6で減衰の誤差は5.51→5.52 dBとほぼ変わらない。物理モデル単独の打撃音やハンマーの戻りの音を分離する必要がある。短い打音の印象は解決済みとはいえない。

## 測定方法

[録音](../realtime/REFERENCE.md)は比較専用。単一個体での探索と評価。収音、打鍵の強さと収録レベルは一致しない。連弾・近接マイクの右を使用。MIDI 38、76、115の強さで一音ずつ初期化して2.4秒保持した。録音44.1 kHz、合成48 kHz。

- [listen.py](listen.py) は[前回の測定](../registers1518/README.md)を使用。high は基準周波数の4.5倍〜16 kHzと0.5〜4.5倍の帯域パワーの比。edge は2.1〜12 kHzと60 Hz〜12 kHzの比。h2〜h6は各部分音の基音比。いずれも立ち上がりから20〜180 ms。tap は0〜30 msと80〜160 msの実効値の比。onset は最初の50 msの正規化した聴覚帯域分布の距離。t100〜t2100は160 ms窓の実効値を中心100 msに対するdBで示す。
- [report.py](report.py) は半音上の鍵から下の鍵の値を引き、録音との差を集計。high_step はこの変化の平均絶対誤差。decay は200〜2100 msの20時点を等しく扱う。検出した音の開始時刻や雑音床の差も含む。全体の音量差を測る評価には使わない。
- 1520〜1523の単独試験と最初の組合せは中打のみ。追加試験2案と1518・1524は各3強度。CIは公開済みの測定表から条件の重複と欠落を検査し、半音ごとの表と集計、図を再生成する。

## 再現

instruments/pianoから実行。集計にはPython標準ライブラリだけを使う。

```sh
d=live-wasm/study/treble1524
python3 "$d/report.py"
git diff --exit-code -- "$d"
```

再測定にはNumPy、Node、ffmpeg、IOWAに単音録音、CAPSULEに非公開試奏室の測定スクリプトが必要。測定値だけを保存する。

```sh
export RUSTC_WRAPPER=sccache RUSTFLAGS='-Ctarget-feature=+simd128'
wasm=live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml
python3 "$d/listen.py" "$wasm" "$CAPSULE" "$IOWA" 1518 > /tmp/base.csv
python3 "$d/listen.py" "$wasm" "$CAPSULE" "$IOWA" 1524 > /tmp/candidate.csv
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml --features phase-probe
for p in cross ring body joint strong light
do
  python3 "$d/listen.py" "$wasm" "$CAPSULE" "$IOWA" "$p" > "/tmp/$p.csv"
done
```

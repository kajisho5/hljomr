# Listening to C5 as it fades

[All studies](../) · [Piano overview](../../../)

The comparisons separate changes in the loudness of the tail from changes in the upper harmonics.

## Experiment log in Japanese

### C5で余韻の起伏と高い倍音を聴き分ける

2026年12月29日 JST ｜ I-037 ｜ [事前計画と追加条件](PLAN.md) ｜ [全条件](index.csv) ｜ [3鍵と周囲の集計](summary.csv) ｜ [打鍵ごとの誤差](errors.csv)

[試奏室でC5の中打を比較](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1512&note=72&strike=medium) ｜ [弱打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1512&note=72&strike=soft) ｜ [強打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1512&note=72&strike=bright) ｜ [和音](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1512&note=72) ｜ [1509と1500](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1509&note=72&strike=medium)

C5がピアノに聞こえないという試奏の指摘から、音の芯が細くなる時刻と、打った直後に上の倍音がどれだけ残るかを調べた。モデル1509では前者が改善したが、高い成分が強すぎた。1512では弦と駒が互いを動かす強さを周波数別に変えた。どちらもB4〜C♯5で同じ設定を使う比較候補。試奏室はアクセス制限あり。AとBの順は試奏ごとに変わる。

![中打C5の基音の推移と、第2〜第8部分音の基音比。黒は比較録音、橙は1500、緑は1512](comparison.svg)

## 1506〜1509　音の芯が戻る時刻

[前回](../c5/README.md)と同じ7鍵、3強度（38、76、115）、連弾条件の右近接マイク。B4〜C♯5の9条件で探索し、他の4鍵は波及の確認に使った。[録音](../realtime/REFERENCE.md)は比較専用で、音源は数値計算で鳴らす。録音と仮想ピアノの収音や打鍵力は同一とは限らない。

- 1506　[フェルトと駒](impact.csv)。剛性だけを±20%変えてもC5中打の最初の谷は1475 ms。駒への結合を一律1.2倍にするとH3の不足は6.29から4.56 dBに縮んだがH2の過剰が4.85から5.61 dBに増えた。剛性と復元時間は別で、後者は固定した。
- 1507　[複弦と直交方向](rotation.csv)。3本の基音の幾何平均を保って対の分離幅を3倍にした。第3弦と横方向の既存の打撃係数を±0.35 rad回転すると、C5中打の谷は正方向で−37.74 dB、逆方向で−25.29 dB。係数の二乗和を保つ。打撃の遅れや質量があるため全系のエネルギー保存を意味しない。横方向は一方向の応答で、2偏波の完全な相互結合は未実装。
- 1508　[直接放射](pickup.csv)。H2の読み出しを0.55倍にすると3鍵のH2の誤差が減る。H3〜H6をまとめて4倍にするとB4の弱打ではH3の誤差が−1.21から+8.19 dBに反転した。C♯5ではこの読み出しがゼロ。
- 1509　[組合せ](final.csv)。分離幅3.2倍、回転−0.35 rad、H2の直接成分0.5倍、H3〜H6の直接成分1〜4倍を強さで滑らかにつなぐ。周波数差の数値はこのモデルの内部係数で実際の調律手順には使えない。

## 1510〜1512　高い部分音をどこで抑えるか

[各部分音の基音比](partials.csv)と[各条件の平均絶対誤差](spectrum.csv)。0〜50 msと20〜180 msのハン窓。各整数倍を中心に基音周波数の±15%の範囲でエネルギーを積算した。residual は基音の0.5〜10.5倍の範囲から10帯域を除いた残り。雑音床付近の弱い成分ではdB差が大きくなりやすい。1504から続けたH2・H3の窓幅とは異なる。

1510でC5中打のH5〜H7が突出していたため、1511で[3条件](response.csv)を追加した。重みは 1 / √(1 + (f / fc)¹²)。fixed はハンマーの接触に1850 Hz固定、variable は同じ接触に1550 + 800 × velocity / 127 Hz、bridge は駒の結合に1850 Hz固定。[1512](candidate.csv)はbridgeを通常ビルドで再測定した。遮断周波数と傾きは探索用の仮説。駒の実測特性とは区別する。

|B4〜C♯5の9条件|出だし50 msの帯域分布の距離|H5〜H7の誤差（20〜180 ms）|基音の推移の誤差（125〜2100 ms）|
|---|---:|---:|---:|
|1500|0.1603|24.08 dB|7.57 dB|
|1509|0.1686|25.39 dB|4.05 dB|
|接触・固定|0.1413|11.91 dB|4.06 dB|
|接触・強さ依存|0.1433|14.09 dB|4.06 dB|
|駒・固定（1512）|0.1423|8.52 dB|4.05 dB|

[帯域分布の距離](../treble_p0/README.md)と各平均絶対誤差は小さいほど比較録音に近い。固定接触案は出だし50 msの距離で最小。駒の案は20〜180 msのH5〜H7が最も近く、打鍵ごとの追加計算も要らないので試奏に残した。基音の推移は録音が推定雑音床を10 dB以上上回る窓に限定。周囲4鍵の推移の誤差は4.6334→4.6335 dB。共有響板があるため周囲の出力も完全一致はしない。

### 残る違い

C5中打の谷は録音525 ms・−22.79 dB、1512は575 ms・−23.87 dB。戻り幅は6.35 dBに対して4.66 dB。B4では3強度とも前後に3 dBの差がある谷を検出できなかった。C5強打のH3はまだ14.28 dB不足し、3鍵の0〜50 msの残差の誤差も3.55から7.41 dBに増えた。次は初期の非周期成分と打撃位置を分けて検証する。定量比較は1台の録音に対する探索で、自然に聞こえるかは未判定。

## 再現

instruments/piano から実行。集計はPython標準ライブラリ。再測定は1504と同じローカル資料、NumPy、SciPy、Node.js、FFmpegを使う。CAPSULEは試奏室の収音スクリプト、IOWAは参照単音のディレクトリ。

```sh
d=live-wasm/study/c5_voice
python3 "$d/compare.py"
export RUSTC_WRAPPER=sccache RUSTFLAGS='-Ctarget-feature=+simd128'
wasm=live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml
python3 "$d/capture.py" 1509 "$wasm" "$CAPSULE" "$IOWA" > /tmp/final.csv
python3 "$d/capture.py" 1512 "$wasm" "$CAPSULE" "$IOWA" > /tmp/candidate.csv
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml --features phase-probe
python3 "$d/capture.py" 1506 "$wasm" "$CAPSULE" "$IOWA" > /tmp/impact.csv
for trial in rotation pickup
do
  python3 "$d/capture.py" "$d/$trial.json" "$wasm" "$CAPSULE" "$IOWA" > "/tmp/$trial.csv"
done
python3 "$d/capture.py" 1511 "$wasm" "$CAPSULE" "$IOWA" > /tmp/response.csv
python3 "$d/partials.py" "$wasm" "$CAPSULE" "$IOWA" > /tmp/partials.csv
```

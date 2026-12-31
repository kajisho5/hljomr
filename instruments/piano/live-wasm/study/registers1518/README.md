# Three listening problems across the keyboard

[All studies](../) · [Piano overview](../../../)

The study looks at the perceived pitch of C3, metallic tones above C4 and the short tail of F♯5.

## Experiment log in Japanese

### C3の音程感、C4からの金属感とF♯5の余韻

2026年12月29日 JST ｜ I-038 ｜ [計画と変更理由](PLAN.md) ｜ [主測定](index.csv) ｜ [音域別の集計](summary.csv) ｜ [鍵ごとの誤差](errors.csv) ｜ [余韻の集計](tails.csv)

試奏室で1512と1518を聴き比べる（アクセス制限あり）　[C3](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1518&note=48&strike=medium)・[F♯3](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1518&note=54&strike=medium)・[C4](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1518&note=60&strike=medium)・[A♯4](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1518&note=70&strike=medium)・[D5](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1518&note=74&strike=medium)・[F♯5](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1518&note=78&strike=medium)

C5付近は改善したとの試奏結果を受け、B4〜C♯5の設定を保ち、両隣を調べた。1518は試奏候補。共通の響板を通るため、設定を変えなかった鍵の出力にも小さな差がある。既定は1400。

![F♯5中打の相対レベル。黒は録音、橙は1512、緑は1518。点は0.7秒と1.9秒](comparison.svg)

## 観察と試作

- **1513**　[B2〜A5の35鍵×3強度](baseline.csv)。C3中打は録音、1512とも基音付近のピークが131 Hz。第2部分音は基音に対して録音+13.43、1512は+4.37 dB。第5部分音は−19.23、−1.77 dB。音程感の手掛かりとして、この偏りを調べた。音名の認識はこの測定だけでは判定できない。
- **1514**　[中打の減衰](decay.csv)。F♯5を押さえたままでも1.9秒に−34.31 dB、ペダルを踏んで0.2秒で離しても−34.43 dB。早い離鍵だけでは説明がつかない。ペダルなしで0.2秒で離すと−31.98 dB。保持時に完全な無音にはなっていない。
- **1515**　[経路を個別に変更](paths.csv)。D5中打の高域比の差は+24.37 dB。直接放射の試験では+24.38、駒の結合を変えると+5.21 dB。C4では駒の同じ試験で+3.45から−19.67 dBへ行き過ぎた。C3では直接放射を変えると第2部分音の不足が9.06から4.48 dBに縮んだ。
- **1516**　[F5〜G5の基音の対の間隔](spacing.csv)。F♯5の減衰誤差は0.8倍で4.12 dB、1.2倍で7.42 dB。2倍は1.9秒を改善するが別の時刻に深い谷ができる。分離幅の変更で谷が動くため、複弦の干渉が一因と考える。
- **1517**　[初案](pilot.csv)は[余韻](pilot_ring.csv)の1.5秒にF♯5が沈んだ。[次案](wide.csv)では駒の結合を中域で緩やかに変え、F5〜G5の分離幅と基音の損失を縮めた。[余韻](wide_ring.csv)は回復したが、G♯5とA5の高域比の平均絶対誤差が3.21から7.53 dBに増えた。
- **1518**　[最終候補](candidate.csv)はG♯5以降の駒の変更を外した。C3周辺で第2部分音を増やし、C3、F♯3、C4〜A♯4付近で第3〜6部分音の直接放射を弱めた。駒の往復の係数に同じ周波数重みを適用。F5〜G5は3本の基音の幾何平均を保ち、対の分離幅を0.8倍、基音の損失係数を0.83倍にした。[保持時のF♯5](after.csv)は1.9秒で−26.34、ペダルで−26.02、早い離鍵で−31.38 dB。録音は保持の比較にのみ使用。

## どこが近づき、どこが離れたか

録音との平均絶対誤差（dB）。部分音は基音比。F♯5の減衰は中打の20時点。他は3強度、全鍵の平均。

|範囲|指標|1512|1518|
|---|---|---:|---:|
|C3〜F♯3|第2〜4部分音|7.35|6.34|
|C3〜F♯3|高域比|7.12|8.06|
|C4〜A♯4|高域比|8.90|5.24|
|B4〜C♯5|第5〜7部分音|8.88|8.89|
|D5〜G5|第5〜7部分音|20.67|10.96|
|D5〜G5|第8〜10部分音|13.49|19.70|
|F5|減衰|4.61|5.01|
|F♯5|減衰|6.07|3.41|

C3中打の第2部分音は+9.67、第5部分音は−5.78 dB。第5部分音の過剰は残り、F♯5の0.7秒の膨らみも小さい。D5〜G5の後半の部分音は録音の雑音床も含む。金属感は高域比だけでは評価できない。特にC4中打は高域比の差が−5.15 dBへ反転した。音量を揃えた半音階でC4の暗さ、A♯4とB4のつながり、G5とG♯5の段差を確認したい。

## 測定と再現

[比較録音の条件](../realtime/REFERENCE.md)。同じ個体の測定値で探索と比較を行った。マイクと打鍵は一致しない。試奏室の連弾・近接マイク条件、MIDI 60未満は左、他は右。単音ごとに初期化。録音44.1 kHz、合成48 kHz。打鍵強度38、76、115。

- [survey.py](survey.py) は検出した立ち上がりから20〜180 msをハン窓で分析。各整数倍の前後に基準周波数の16%の幅を取り、帯域パワーを積算。edgeは2.1〜12 kHzと60 Hz〜12 kHzの比。highは4.5倍〜16 kHzと0.5〜4.5倍の比。peakは40〜440 msで基準周波数±5%内のピークを0.25 Hz刻みで探索した値。onsetは最初の50 msの正規化した聴覚帯域分布の距離。body、late、tailは200、440、880 msから160 msの実効値を初期に対するdBで示す。
- [ring.py](ring.py) は160 ms窓を100 msごとに移動。中心100 msを0 dBとし、200〜2100 msで平均絶対誤差を求める。離鍵条件は録音と直接比較しない。
- [report.py](report.py) はPython標準ライブラリで重複、欠測、有限性を検査し、集計表と図を再生成する。errors.csvは合成から録音を引いた値。summary.csvのallは強度をまとめた値。

instruments/pianoから実行。再集計には録音も試奏室も不要。

```sh
d=live-wasm/study/registers1518
python3 "$d/report.py"
git diff --exit-code -- "$d"
```

再測定にはNumPy、Node、比較用の単音録音（IOWA）と非公開試奏室の測定スクリプト（CAPSULE）が必要。公開リポジトリには波形を含めていない。

```sh
export RUSTC_WRAPPER=sccache RUSTFLAGS='-Ctarget-feature=+simd128'
wasm=live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml
for p in 1512 1518
do
  python3 "$d/survey.py" "$wasm" "$CAPSULE" "$IOWA" "$p" > "/tmp/survey-$p.csv"
  python3 "$d/ring.py" "$wasm" "$CAPSULE" "$IOWA" "$p" > "/tmp/ring-$p.csv"
done
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml --features phase-probe
python3 "$d/survey.py" "$wasm" "$CAPSULE" "$IOWA" pickupBand bridgeBand > /tmp/paths.csv
python3 "$d/ring.py" "$wasm" "$CAPSULE" "$IOWA" tailSpacing > /tmp/spacing.csv
for p in pilot wide
do
  python3 "$d/survey.py" "$wasm" "$CAPSULE" "$IOWA" "$p" > "/tmp/survey-$p.csv"
  python3 "$d/ring.py" "$wasm" "$CAPSULE" "$IOWA" "$p" > "/tmp/ring-$p.csv"
done
```

# Making neighboring piano keys sound consistent

[All studies](../) · [Piano overview](../../../)

This study uses nearby keys to estimate how tone should change across the keyboard.

## Experiment log in Japanese

### 隣り合う音から整音の係数を求める

2026年12月29日 JST ｜ I-040 ｜ [計画](PLAN.md) ｜ [試奏室で1524と1527を比較（アクセス制限あり）](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1527&note=80&strike=medium)

1524の試奏でもG5とG♯5の差が大きかった。中打でG♯5の第2部分音はG5より8.92 dB、A5より12.04 dB強かった。複数の整音処理が同じ放射経路に掛かる。そこで合成音の最終出力を測り、両隣を基準に必要な補正を逆算した。今回の目標は半音階の連続性。録音との一致度とは別の指標である。

## 1525　応答を測る

[測定表](response.csv)。連弾条件の近接マイク右、48 kHz、打鍵ごとに初期化。G5・G♯5・A5の鍵を保持し、打鍵後20〜180 msで第2部分音の基音比と、[前回と同じ帯域比](../treble1524/README.md)を測る。強さ38、57、76、96、115のG♯5は、打鍵設定後の第2部分音の直接放射だけを0.10、0.55、1.00倍にする。強さ48、66、86、106は校正に使わずに残す。

## 1526　[逆算](fit.py)と[検査](report.py)

同じ強さ v での各指標の値を dB で L(k,v) とする。目標を T(k,v) = (L(k−1,v) + L(k+1,v)) / 2 と置く。残差は L(k,v) − T(k,v)。両隣に自然な傾きがあれば、その傾きを残せる。

直接放射の倍率 g を変えたとき、ある周波数成分は固定経路 X と放射経路 gY の和になる。絶対値の二乗は |X|² + 2g Re(X*Y) + g²|Y|²。基音が一定と近似できるとき、目標に対する第2部分音のパワー比 10^((L−T)/10) は g の二次式で表せる。3点から係数を求め、単調に増える範囲でパワー比が1になる倍率を二分法で探索する。範囲外の目標は端で止め、単調増加を満たさないときは倍率1を返す。

駒の重みは打鍵強度に依存させない。1518の帯域比を B、1524との差を D = L − B として、係数 Σ[D(T−B)] / Σ[D²] を0.5〜2に制限する。両版で共通する3強度を使用。既存の駒の周波数重みの指数にこの係数を掛け、入出力に同じ値を使う。両版には他の違いもあり、この傾きは局所近似。実測した物性値ではない。

## 1527　[新しい出力](after.csv)と[両側の差](comparison.csv)

|中打の指標|1524のG5→G♯5|1527のG5→G♯5|1524のG♯5→A5|1527のG♯5→A5|
|---|---:|---:|---:|---:|
|第2部分音の基音比|+8.92|−1.57|−12.04|−1.56|
|上側帯域比|+12.13|+4.46|−3.59|+4.08|
|初期の実効値|+0.37|+0.16|+2.46|+2.67|

単位はdB。校正に使わなかった4強度で、中央の鍵が両隣の平均から外れる量の絶対値は、第2部分音が平均7.87→0.28 dB、上側帯域比が8.21→0.63 dB。初期の実効値は1.06→1.26 dBに増え、A5の方が大きく聞こえる可能性が残る。G♯5の第3部分音や最初の20 ms、長い減衰は最適化していない。元の録音にはG♯5の突出もあるため、音域全体を一律に平らにしない。適用した鍵はG♯5のみ。

[演奏時のRust処理](../../../physics/src/live/continuity.rs)では、初期化時に駒の係数を設定し、打鍵強度が変わったときに5点の間を線形補間する。両端の外では端の値を維持する。研究用の測定や数値探索は実行しない。以下は instruments/piano から実行。集計とRust係数の再生成は標準Pythonだけで行える。

```sh
d=live-wasm/study/continuity1527
python3 "$d/report.py"
git diff --exit-code -- "$d" physics/src/live/continuity_data.rs
```

再測定にはNumPy、Node、非公開試奏室の測定スクリプト（CAPSULE）が必要。実録音、MIDI、学習済みモデルは使わない。

```sh
export RUSTC_WRAPPER=sccache RUSTFLAGS='-Ctarget-feature=+simd128'
wasm=live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml --features phase-probe
python3 "$d/measure.py" "$wasm" "$CAPSULE" continuityProbe > /tmp/response.csv
cmp /tmp/response.csv "$d/response.csv"
python3 "$d/fit.py"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml
python3 "$d/measure.py" "$wasm" "$CAPSULE" 1527 > /tmp/after.csv
cmp /tmp/after.csv "$d/after.csv"
```

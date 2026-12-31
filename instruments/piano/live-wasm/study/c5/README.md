# Why C5 can sound hollow

[All studies](../) · [Piano overview](../../../)

This study looks for the moment when the main pitch loses strength relative to the surrounding sound.

## Experiment log in Japanese

### C5周辺で音の芯が抜ける時刻

2026年12月29日 JST ｜ I-036 ｜ [計画](PLAN.md) ｜ [打音と倍音](errors.csv) ｜ [基音の谷](valleys.csv) ｜ [減衰の比較](decay.csv)

試奏時にC5周辺がピアノに聞こえないという指摘があった。演奏時のモデル、強さ、マイクは不明。A4〜D♯5を対象に、1400と1500の両方で現れる違いを調べた。両モデルでB4、C5、C♯5の基音がいったん弱くなる時刻が、比較録音より遅かった。これが聴感の原因かはまだ分からない。

![B4・C5・C♯5を中打したときの基音レベル。黒が録音、橙が1500、緑が分離幅を3倍にした対照](valleys.svg)

## 1504　音の出だしと部分音の偏り

[観測値](observations.csv)は7鍵×3強度×6設定。1400、1500に加えて1500の補正を一つずつ外す。右の近接マイク、連弾条件。最初の50 msは[1501](../treble_p0/README.md)の距離、打音・倍音帯域比・減衰は[1500](../scale1500/README.md)の測り方を使う。録音との差は合成から録音を引いたdB値。H2、H3は整数倍の周波数の0.96〜1.06倍の幅で測った第2、第3部分音付近の成分を指す。H2、H3の初期比は基音に対する比、後の時刻の変化は各帯域の初期レベルに対する比。

- C5の中打で1500の初期H2は録音より4.85 dB強く、H3は6.29 dB弱かった。高い倍音をすべて一律に削ると、H3がさらに不足する。
- 最初の20〜180 msの全帯域レベルに対し、440〜600 msでは録音より5.75 dB大きく、880〜1040 msでは6.47 dB小さい。基音に限るとそれぞれ+8.31、−6.29 dB。全体の音量を揃えるだけでは両方のずれを直せない。
- noMiddle は paths の中域補正群を外す。C5の中打で約1秒の誤差が−9.53 dBへ拡大。noThirdTrim は第3弦の強度別損失補正を含む経路、noQuiet は弱打の読み出し補正を外す。[全21条件](summary.csv)で noQuiet は倍音帯域比の誤差が3.00→4.14 dBに増えた。noSecondTrim はMIDI 92以下で働かない第2部分音の損失補正を切る対照で、1500と比べて全帯域の打音・倍音帯域比・各時刻の相対レベルの差は最大0.001 dBだった。切り替えは全鍵に及ぶため、他の弦からの共鳴も含む。

## 1505　複弦の影響

[基音の推移](envelopes.csv)は7鍵×3強度×7条件。1400、1500、1500で基音の対の分離幅を0.5、2、3倍にした対照、study の UNISON を外した noThird と[参照単音](../realtime/REFERENCE.md)。noThird は第3弦のほか付随する振動経路と駒への荷重配分にも影響する。[分離幅の変更](../../../physics/src/live/phase.rs)は対の幾何平均周波数を保つ。第3弦の周波数も既存の式に従って変わる。単音を独立に初期化し、録音の波形は励振に使わない。

基音の0.955〜1.055倍の範囲を100 msのハン窓で25 msずつ移動して測る。100 msの値を0 dBとする。150〜1600 msで最初に前後各400 ms以内の最高レベルから3 dB以上落ち込んだ局所最小点を谷とした。見つからなければ空欄。時刻は窓中央の概算。時間変化の誤差には、125〜2100 msで録音の基音が打鍵前の推定雑音床より10 dB以上高い窓を使い、打鍵ごとに平均した。隣接窓は独立な標本ではない。

|中打で最初の谷に届く時刻|B4|C5|C♯5|
|---|---:|---:|---:|
|比較録音|600 ms|525 ms|525 ms|
|1400|1400 ms|1475 ms|1500 ms|
|1500|1400 ms|1475 ms|1475 ms|
|1500の2倍|800 ms|800 ms|825 ms|
|1500の3倍|575 ms|550 ms|575 ms|

C5の中打で基音の時間変化の平均絶対誤差は1500の7.18 dBから3倍の4.10 dBに縮小。B4〜C♯5は9条件すべてで縮小した。C5の谷の深さは録音−22.79 dB、1500で−38.73 dB、3倍で−29.80 dB。約7 dBの差が残る。C♯5では3倍にすると2秒付近に別の深い谷を作る。7鍵全体では11条件が改善、10条件が悪化した。

3倍は最初の2倍の結果を見て追加した探索条件。別個体への一般化や聴きやすさの保証はない。実際の調律差だけに原因を帰することもできない。駒の伝達、偏波、各弦の音量比やマイクの位置も谷の深さに関わる。新しい鍵別の係数は採用せず、次は周囲も含めた和音と単音で、谷の深さと戻り方を測る。

## 再現

instruments/piano から Python 3.10 以上で集計。製品の配布ビルドに分離幅の試験用関数は含めない。

```sh
d=live-wasm/study/c5
python3 "$d/chart.py"
```

再測定には試奏室の収音用スクリプト、ローカルの参照単音、Node.js、NumPy、SciPy、FFmpegを使う。通常ビルドは[こちら](../../README.md)。比較音はメモリ上で処理し、出力は数値のみ。

```sh
python3 "$d/measure_c5.py" "$wasm" "$CAPSULE" "$IOWA" > /tmp/c5-observations.csv
RUSTC_WRAPPER=sccache RUSTFLAGS='-Ctarget-feature=+simd128' cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml --features phase-probe
python3 "$d/beats.py" live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm "$CAPSULE" "$IOWA" > /tmp/c5-envelopes.csv
```

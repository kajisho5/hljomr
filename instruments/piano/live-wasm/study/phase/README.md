# Why D6 loses strength

[All studies](../) · [Piano overview](../../../)

This study checks how timing differences between paths affect the tail of a high D.

## Experiment log in Japanese

### 実験1201〜1300　D6の余韻はどこで弱まるか

[設計の前提と寸法図](DESIGN.md) ｜ [測定計画](PLAN.md) ｜ [100件の対応表](index.csv) ｜ [全鍵の比較](keys.csv) ｜ [処理時間](../../../../../docs/PERFORMANCE.md)

## 弦からマイクまで

[前回](../frame/README.md)はD6強打の初期の倍音比が録音に近づいた一方、200 ms後には倍音が不足した。今回はハンマーを据え置き、各弦が振動を続けたまま駒で互いの力を打ち消す可能性を調べた。

[1201〜1218の位相](before.csv)と[調整後の再測定](after.csv)は単音3種と和音3種、強度38・76・115。打鍵ごとに右マイクで立ち上がりを検出し、同じ標本から始まる160 msのハン窓を各経路に掛ける。最初の窓で弦の速度2本のスペクトル振幅和が最大になる周波数を部分音ごとに選び、以降の窓でもその周波数で複素振幅を求めた。周波数はモデル間で変わり得る。位相は同一窓内で比較し、振幅が小さい成分の角度は不安定になる。

実験1203は強打したD6。200〜360 msの第2部分音はどちらも2371 Hzで比較できる。

|モデル内の指標|1200|1300|
|---|---:|---:|
|弦の速度2本の位相差|178.74°|111.80°|
|速度和の相殺量|−39.19 dB|−5.03 dB|
|駒反力の初期窓に対するレベル|−41.80 dB|−6.40 dB|
|響板の放射成分の初期窓に対するレベル|−26.02 dB|−6.95 dB|
|マイクに届く響板と弦の成分の位相差|−75.47°|−97.51°|
|マイクで全経路を足したときの相殺量|−23.21 dB|−22.73 dB|

角度は列名の前者を後者に対して測った偏角。pair は2本目を1本目と比較。motion はモデル内の駒の動きに比例する値。相殺量は複素和の絶対値を各成分の絶対値の和で割り20 log₁₀にした。弦、響板、残りの経路を同じマイクに通して独立に足し戻した残差は全条件で−90 dB未満。残りには最終段のフィルター処理も含む。マイクでの相殺量の変化は小さく、大きく変わったのは弦から駒に入る力だった。実機内部の位相は録音からは確定できない。

## どこを動かしたか

[基音30条件](fundamental.csv)と[第2部分音16条件](second.csv)で、振動数の二乗の中心に対する分離幅と損失係数を個別に振った。各3強度。第2部分音の走査中は基音を2倍・0.42倍に固定。[1261の再探索](refine.csv)を[2.36秒まで延長](long.csv)し、さらに[第2部分音を880 msまで再点検](follow.csv)した。これらの追試は新たな実験番号に数えない。

[採用値](../../../physics/src/live/phase.rs)はD6の基音の分離幅2.15倍、損失1.10倍。第2部分音は分離幅1.35倍、損失は据え置き。幾何平均周波数を保ち初期化時に設定する。第2部分音を1.50倍・0.35倍にすると、強打の200 ms後はよく合うが、880 ms後には第2部分音が録音より14.74 dB強く残るため棄却した。調整したのはモデル内の振動モードで、調律師が3本の弦に与えるセント値には直接変換できない。

[単音の帯域別測定](band.csv)では録音と各モデルの最初の基音をそれぞれ0 dBとした。下表はD6強打。時刻は窓の開始。基音は理論周波数の0.96〜1.06倍、第2部分音は1.94〜2.08倍、倍音比は1.5倍から20 kHzまでと同じ窓の基音との電力比。単一周波数での相殺量とは別の指標。

|dB|録音|1200|1300|
|---|---:|---:|---:|
|20 ms 倍音比|−43.94|−38.96|−38.23|
|200 ms 基音|−17.57|−10.39|−18.02|
|200 ms 第2部分音|−44.15|−55.37|−51.28|
|200 ms 倍音比|−26.39|−41.58|−31.37|
|440 ms 倍音比|−38.34|−41.22|−47.92|
|880 ms 第2部分音|−66.99|−73.58|−67.26|

200 ms後に倍音比が近づいた理由は、基音の谷が深くなり、第2部分音の相殺も弱まったこと。発音直後と440 ms後の倍音比は悪化した。打音、余韻、複弦の周波数差を同時に決める余地が残る。

## 和音と位置

[1265〜1282](chords.csv)は6和音×3強度で2モデルと3位置を比較。連弾の人体条件、20 ℃、湿度50%、48 kHz。ステレオのコンデンサーを上20.32 cm、上40 cm、下20.32 cmに置いた。rmsは左右、residualは同時打鍵と同時刻の独立した単音和の差を単音和で割った実効値比。D6列は右の1150〜1204 Hzの窓付きスペクトル電力であり、他の音の成分も入る。

[集計](chord_summary.csv)は各和音のD6帯域を20 ms窓で正規化した。D6を含む15条件で上20.32 cmの平均変化は200 msで−6.70 dB、440 msで+3.01 dB、880 msで−9.19 dB。上40 cmでは順に−5.23、+2.72、−10.98 dB。下では−6.74、+3.14、−9.44 dB。同じ向きの変化が3位置に残った。D6を含まない対照和音の全体実効値の変化は最大0.00005 dB。

試奏室のD6・F♯6・A6を強度76で弾いた条件1266では、近接マイクのD6帯域が200 ms窓から440 ms窓までに1200で7.99 dB下がり、1300で1.90 dB戻る。和音全体の音量はどちらも下がる。実機の同条件の和音録音と聴感評価がないため、自然さの判定は保留。

## 全鍵の確認と限界

[全528行](all.csv)は88鍵×3強度×左右。実験1299では従来と同じ側を使い、[録音の選定条件](../reduction/BALANCE.md)を満たす255組だけを[集計](summary.csv)した。鍵ごとの実効値は3強度の順に増加。全鍵の集計は[従来の帯域定義](../reduction/measure.py)を用いるため、D6単独の分析とは基音の下限や丸めが異なる。tailは880〜1040 msと20〜180 msの全帯域の実効値比。F5〜C8の95条件でこの誤差は6.00→6.23 dB。D6弱打では録音−8.80、1200で−16.07、1300で−25.52 dB。弱打の最後の響きが短すぎる。

[高域95条件](treble.csv)は[録音由来の測定値](../soft/ref.csv)と照合。[基音の減衰誤差](metrics.csv)は初期窓を基準に100〜2200 msから始まる19窓で測った。D6の57窓では6.74→4.64 dB、強打19窓では6.72→4.20 dB。min_contrast_db が10の行は[録音の雑音床](../soft/floor.csv)に対して10 dB以上の余裕がある窓を採った。同じ個体の録音を調整にも使った結果である。次は弱打で880 ms前後に生じる谷が、複弦の位相の再接近と損失のどちらによるかを検査する。

[固定連打](timing.csv)と[周期・強度を変えた連打](speed.csv)では、音色を1300に固定して高速化の前後を比較した。[6レート](clock.csv)は連打用の時計と基準出力、[25条件](perform.csv)はペダル・消音を検査した。試奏室の[音量をそろえた比較](room.csv)、[88鍵連打](burst.csv)、[MIDI](midi.csv)は仮想出力。実機での遅延や音切れは未確認。

## 再現

instruments/piano で実行する。保存済みの表からの集計と作図は Python 3 標準ライブラリのみ。集計には前回の測定表も使用する。

```sh
r=live-wasm/study/phase
python "$r/drawing.py"
python "$r/report.py"
```

再測定には[通常ビルド](../../README.md)の WASM と、同じビルドに --features phase-probe を加えた PROBE を別々のファイルに保存。REF は採用版9721a70、TRIAL は不採用案06e52a0、OLD は0466e5fの通常ビルド。Node、NumPy、SciPy、ffmpeg を使う。CAPSULE は別管理の試奏室第41版 tests/capsule.cjs の絶対パス、LIB は使用許諾のある単音録音のローカルディレクトリ。試奏室と録音を要する再測定は公開コードだけでは完結しない。

```sh
export RUSTC_WRAPPER=sccache
cargo run --release --locked --manifest-path physics/Cargo.toml --features live --example scale_sheet > "$r/scale.csv"
node "$r/verify.cjs" "$WASM" "$PROBE"
python "$r/identical.py" "$REF" "$TRIAL"
python "$r/trace.py" "$PROBE" "$CAPSULE" 1200 > "$r/before.csv"
python "$r/trace.py" "$PROBE" "$CAPSULE" 1300 > "$r/after.csv"
python "$r/grid.py" fundamental "$PROBE" "$CAPSULE" > "$r/fundamental.csv"
python "$r/grid.py" second "$PROBE" "$CAPSULE" 2 .42 > "$r/second.csv"
python "$r/grid.py" refine "$PROBE" "$CAPSULE" > "$r/refine.csv"
for p in long follow; do
  python "$r/$p.py" "$PROBE" "$CAPSULE" > "$r/$p.csv"
done
python "$r/band.py" "$WASM" "$CAPSULE" "$LIB" > "$r/band.csv"
python "$r/chords.py" "$WASM" "$CAPSULE" > "$r/chords.csv"
python "$r/all.py" "$WASM" "$CAPSULE" > "$r/all.csv"
python live-wasm/study/soft/listen.py 1300 "$WASM" "$CAPSULE" |
  awk -F, 'BEGIN{OFS=","} NR>1{$1=1299}1' > "$r/treble.csv"
node "$r/timing.cjs" "$REF" "$TRIAL" > "$r/timing.csv"
node live-wasm/study/deadline/clock.cjs "$WASM" "$OLD" --1300 > "$r/clock.csv"
node live-wasm/study/reduction/perform.cjs "$WASM" --1300 > "$r/perform.csv"
node live-wasm/study/reduction/perform.cjs "$TRIAL" "$REF" --1300 > "$r/speed.csv"
python "$r/report.py"
```

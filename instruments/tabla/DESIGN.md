# タブラ / Tabla

[楽器一覧](../) · 太鼓・膜鳴楽器 / Drums and membranes · `EXP-TBA` · 単音試作 / Single-note prototype

## EXP-TBA-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 57、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.416、最初の1秒の実効値は-22.92 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- tabla | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

膜に付く重りの質量分布と部分音の整数比への近づき方を調べる。

## 計算案

黒い塗布部の追加面密度を同心環で与え、質量行列を作り直して膜の振動を解く。左右の太鼓で中心の偏りを別に設定する。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

追加質量0、基準、2倍で上位5ピークが基音の整数倍から何セントずれるか測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

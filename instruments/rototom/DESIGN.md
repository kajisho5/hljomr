# ロートタム / Rototom

[楽器一覧](../) · 太鼓・膜鳴楽器 / Drums and membranes · `EXP-RTM` · 単音試作 / Single-note prototype

## EXP-RTM-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 55、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.450、最初の1秒の実効値は-24.53 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- rototom | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

胴のない膜で演奏中の張力変化と音高の追従を測る。

## 計算案

開放された膜の周囲に一様な張力変化を与え、回転角をねじピッチで軸方向移動に換算する。変更前の変位と速度を維持する。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

打撃100 ms後に張力を200 msで1.2倍にし、周波数の平方根則からのずれと出力の飛びを測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

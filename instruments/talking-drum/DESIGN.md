# トーキングドラム / Talking drum

[楽器一覧](../) · 太鼓・膜鳴楽器 / Drums and membranes · `EXP-TKD` · 単音試作 / Single-note prototype

## EXP-TKD-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 53、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.445、最初の1秒の実効値は-23.66 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- talking-drum | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

締め紐を絞る動きと発音中の張力・音高の推移を調べる。

## 計算案

両面の縁を結ぶ紐の横変位から経路の伸びを求め、張力を両膜に配分する。握りを緩めたときの復帰を別の時定数で表す。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

発音から100 ms後に紐の変位を0、10、20 mmとし、音高の上昇幅と復帰時間を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

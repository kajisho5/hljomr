# ジャンベ / Djembe

[楽器一覧](../) · 太鼓・膜鳴楽器 / Drums and membranes · `EXP-DJM` · 単音試作 / Single-note prototype

## EXP-DJM-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 52、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.448、最初の1秒の実効値は-23.06 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- djembe | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

中央と縁の打ち分けで膜と開口の放射量を比べる。

## 計算案

膜の下に大きな空洞と細い喉を持つ開口を接続する。手の衝撃を円形と細長い領域に分け、膜の放射と開口流量を分離する。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

半径比0、0.5、0.9の打点で同じ力積を与え、200 Hz以下の電力と高次モードの強さを測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

# コンガ / Conga

[楽器一覧](../) · 太鼓・膜鳴楽器 / Drums and membranes · `EXP-CNG` · 単音試作 / Single-note prototype

## EXP-CNG-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 55、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.453、最初の1秒の実効値は-23.84 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- conga | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

手のひらで膜を押さえる範囲とスラップ時の高次振動を調べる。

## 計算案

手のひらと指先を別の接触領域とし、手のひらで制振中に指の衝撃を加える。開放した下端からの流量を併記する。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

指の打点を固定し、手のひらの接触面積を0、20、40平方cmで変えて発音50 msの高域比を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

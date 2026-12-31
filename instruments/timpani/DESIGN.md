# ティンパニ / Timpani

[楽器一覧](../) · 有音程打楽器 / Tuned percussion · `EXP-TMP` · 単音試作 / Single-note prototype

## EXP-TMP-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 41、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.344、最初の1秒の実効値は-21.60 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- timpani | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

膜と空気室の結合によるモード比の変化をペダル張力ごとに測る。

## 計算案

円形膜の同心・節直径モードと釜内の空気を結合し、ペダル操作で周方向の張力を同時に更新する。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

膜張力を0.8、1、1.2倍とし、釜を外した計算と比べて強い5つの部分音の比と減衰率を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

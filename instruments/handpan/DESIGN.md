# ハンドパン / Handpan

[楽器一覧](../) · 有音程打楽器 / Tuned percussion · `EXP-HDP` · 単音試作 / Single-note prototype

## EXP-HDP-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 50、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.273、最初の1秒の実効値は-21.52 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- handpan | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

中央音と周囲の音区が裏面の開口共鳴を介して結合する量を調べる。

## 計算案

中央と外周の振動面の体積速度を合算し、裏面の開口と内部空気の共鳴へ入力する。空洞圧を全音区に戻す。

計算式と状態の更新手順は[振動モード](../../docs/acoustics/#modes)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

開口面積を100、75、50%とし、中央を打った後の外周の速度と空洞共鳴周波数を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

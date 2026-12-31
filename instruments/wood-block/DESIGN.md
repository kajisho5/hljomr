# ウッドブロック / Wood block

[楽器一覧](../) · シンバル・小物打楽器 / Cymbals and auxiliary percussion · `EXP-WBL` · 単音試作 / Single-note prototype

## EXP-WBL-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 74、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.443、最初の1秒の実効値は-28.09 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- wood-block | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

切り込みの寸法と空洞の体積による木片と空気の共鳴の変化を調べる。

## 計算案

切り込みの上下を厚さの違う梁として表し、隙間から放射する空気と内部圧を曲げ振動へ戻す。

計算式と状態の更新手順は[振動モード](../../docs/acoustics/#modes)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

スリット幅を1、3、5 mmにし、内部体積を固定した場合と半分にした場合で2つの主共鳴の間隔を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

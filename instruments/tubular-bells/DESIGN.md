# チューブラーベル / Tubular bells

[楽器一覧](../) · 有音程打楽器 / Tuned percussion · `EXP-TBL` · 単音試作 / Single-note prototype

## EXP-TBL-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 60、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.342、最初の1秒の実効値は-21.53 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- tubular-bells | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

管の打点と非整数倍の振動群が生む打音の音高を調べる。

## 計算案

吊り下げた中空管を曲げモードで表し、上端付近の打撃を各モードの形状で重み付けする。長手と曲げの振動を別に保存する。

計算式と状態の更新手順は[振動モード](../../docs/acoustics/#modes)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

打点を上端から長さの2、5、10%とし、最初の200 msの強い部分音群から推定する仮想基音を比較する。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

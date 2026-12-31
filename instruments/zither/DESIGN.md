# ツィター / Concert zither

[楽器一覧](../) · 撥弦楽器・ギター / Plucked strings and guitars · `EXP-ZTH` · 単音試作 / Single-note prototype

## EXP-ZTH-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 64、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.335、最初の1秒の実効値は-21.64 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- zither | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

旋律弦をはじいたときに伴奏弦へ移るエネルギーを測る。

## 計算案

フレット付きの旋律弦と開放の伴奏弦を異なる点で同じ表板に接続し、各点の振動速度を弦端へ返す。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)を参照。

## 比較計画

旋律弦を1本はじき、伴奏弦を全制振、同音だけ解放、全解放の3条件で積算電力と減衰時間を比べる。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

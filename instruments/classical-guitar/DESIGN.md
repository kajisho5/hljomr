# クラシックギター / Classical guitar

[楽器一覧](../) · 撥弦楽器・ギター / Plucked strings and guitars · `EXP-CGT` · 単音試作 / Single-note prototype

## EXP-CGT-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 57、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.289、最初の1秒の実効値は-21.75 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- classical-guitar | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

ナイロン弦を爪と指腹ではじき、離れる時間と高次倍音の関係を測る。

## 計算案

指腹と爪を軟硬2つの接点として弦の上を順次通過させる。離弦時の弦の変位と速度を保持し、表板に伝える。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

第1弦で爪だけの接触時間を0、1、3 msに設定し、発音50 ms内の2〜8 kHzの電力比を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

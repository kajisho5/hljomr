# 琵琶 / Biwa

[楽器一覧](../) · 和楽器 / Japanese instruments · `EXP-BWA` · 単音試作 / Single-note prototype

## EXP-BWA-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 48、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.320、最初の1秒の実効値は-26.89 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- biwa | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

高い柱の間で弦を押し込む深さと撥が離れた直後の音高を追う。

## 計算案

高い柱の間で押し込まれる距離を弦長の伸びに変換し、幅のある撥と弦の接触を複数点で解いて解放する。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

押し込み深さを0、2、4 mmとして、撥の離れる時刻と離弦後100 msの基音の変化を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

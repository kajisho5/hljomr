# マンドリン / Mandolin

[楽器一覧](../) · 撥弦楽器・ギター / Plucked strings and guitars · `EXP-MDL` · 単音試作 / Single-note prototype

## EXP-MDL-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 62、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.349、最初の1秒の実効値は-22.60 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- mandolin | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

複弦の調律差とピックが2本を通過する時間差を分けて測る。

## 計算案

一対の弦は独立した位相を持ち、共通の駒を介して結合する。弦間距離をピック速度で割って2本目の離弦を遅らせる。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)を参照。

## 比較計画

調律差0、3、6セントと離弦差0、2 msを交差させ、初期ピークと4秒間の包絡変調を分離する。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

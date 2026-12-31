# バンジョー / Banjo

[楽器一覧](../) · 撥弦楽器・ギター / Plucked strings and guitars · `EXP-BNJ` · 単音試作 / Single-note prototype

## EXP-BNJ-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 59、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.351、最初の1秒の実効値は-26.28 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- banjo | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

ヘッドの張力を変え、駒を通した弦の減衰と膜の共鳴を比べる。

## 計算案

2本の駒脚がヘッドに加える力を膜モードの形状で重み付けし、両脚の平均速度を弦へ戻す。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)、[膜と空気](../../docs/acoustics/#membrane)を参照。

## 比較計画

張力を基準の0.8、1、1.2倍に変え、同じ開放G3の減衰時間と膜の第1共鳴を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

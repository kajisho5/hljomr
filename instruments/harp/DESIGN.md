# ハープ / Concert harp

[楽器一覧](../) · 撥弦楽器・ギター / Plucked strings and guitars · `EXP-HRP` · 単音試作 / Single-note prototype

## EXP-HRP-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 60、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.252、最初の1秒の実効値は-21.21 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- harp | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

ペダルで有効弦長を切り替え、隣り合う弦の共鳴と止音を比べる。

## 計算案

固定端近くのディスク接触位置で弦長を段階変更する。切替時に残る変位を新しい区間のモードに射影し、響板速度を両隣へ戻す。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)を参照。

## 比較計画

半音上げる時刻を発音前と発音200 ms後に設定し、切替のピーク差と隣弦の積算電力を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

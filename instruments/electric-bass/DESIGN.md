# エレキベース / Electric bass

[楽器一覧](../) · 撥弦楽器・ギター / Plucked strings and guitars · `EXP-EBS` · 単音試作 / Single-note prototype

## EXP-EBS-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 33、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.261、最初の1秒の実効値は-21.60 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- electric-bass | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

弦高を変え、強くはじいたときのフレットとの衝突を測る。

## 計算案

開放E1の弦の下に各フレットの位置と高さを置く。間隙を越えた点だけ接触反力を弦へ戻し、磁気出力を得る。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)、[接触と反発](../../docs/acoustics/#contact)、[磁気ピックアップ](../../docs/acoustics/#pickup)を参照。

## 比較計画

12フレットで弦高1、2、3 mm、変位3 mmのときの衝突回数と最初の80 msの高域比を比べる。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

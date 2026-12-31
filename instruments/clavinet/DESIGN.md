# クラビネット / Clavinet

[楽器一覧](../) · 鍵盤・自由簧 / Keyboards and free reeds · `EXP-CLV` · 単音試作 / Single-note prototype

## EXP-CLV-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 57、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.366、最初の1秒の実効値は-28.01 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- clavinet | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

ゴム先端と弦の接触、離鍵時の制振がピックアップ出力へ与える影響を測る。

## 計算案

弦をゴム先端で金属の受けに押し付けて発音区間を作り、解放時に制振糸へ伝わる損失を増す。

計算式と状態の更新手順は[接触と反発](../../docs/acoustics/#contact)、[弦の進行波と駒](../../docs/acoustics/#pluck)、[磁気ピックアップ](../../docs/acoustics/#pickup)を参照。

## 比較計画

ゴムの剛性3段階と制振糸の有無で、接触からの立ち上がりと離鍵後100 msの残留電力を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

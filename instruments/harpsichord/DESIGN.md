# チェンバロ / Harpsichord

[楽器一覧](../) · 鍵盤・自由簧 / Keyboards and free reeds · `EXP-HPS` · 単音試作 / Single-note prototype

## EXP-HPS-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 60、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.349、最初の1秒の実効値は-22.82 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- harpsichord | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

ジャックの爪のしなりと離弦位置が音の立ち上がりに与える影響を調べる。

## 計算案

ジャックの移動で弾性爪を曲げ、爪先が弦の側面を越えた瞬間に解放する。戻りは爪を逃がし、制音布だけを接触させる。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

爪の剛性を0.5、1、2倍で変え、同じジャック速度で離弦時の変位と離鍵時の二重発音を検査する。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

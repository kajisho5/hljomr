# クラヴィコード / Clavichord

[楽器一覧](../) · 鍵盤・自由簧 / Keyboards and free reeds · `EXP-CVD` · 単音試作 / Single-note prototype

## EXP-CVD-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 60、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.391、最初の1秒の実効値は-23.21 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- clavichord | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

タンジェントが接触したまま鍵を押し込んだときの音高変化を追う。

## 計算案

タンジェントを動く弦端として扱い、押し込みで増えた弦長から張力を更新する。反対側の区間はフェルトで減衰させる。

計算式と状態の更新手順は[接触と反発](../../docs/acoustics/#contact)、[弦の進行波と駒](../../docs/acoustics/#pluck)を参照。

## 比較計画

発音後に押し込みを0.1、0.3、0.5 mm追加し、基音偏差と接触が途切れる時刻を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

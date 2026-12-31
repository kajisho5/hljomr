# チェレスタ / Celesta

[楽器一覧](../) · 鍵盤・自由簧 / Keyboards and free reeds · `EXP-CEL` · 単音試作 / Single-note prototype

## EXP-CEL-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 72、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.285、最初の1秒の実効値は-22.11 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- celesta | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

打弦機構のハンマーが金属板を打ったときの共鳴箱と余韻の関係を調べる。

## 計算案

フェルトハンマーで鋼板を励振し、板の変位と共鳴箱の空気の変位を相対変位ばねで結ぶ。離鍵時に板へ制振力を加える。

計算式と状態の更新手順は[接触と反発](../../docs/acoustics/#contact)、[振動モード](../../docs/acoustics/#modes)を参照。

## 比較計画

共鳴箱を主モード比0.95、1、1.05に設定し、保持時と制音時の減衰時間を比べる。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

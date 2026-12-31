# ヴィオラ・ダ・ガンバ / Viola da gamba

[楽器一覧](../) · 擦弦楽器 / Bowed strings · `EXP-VDG` · 単音試作 / Single-note prototype

## EXP-VDG-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#bow) · [出力測定](../../docs/disclosure/I-055/results.csv)

弓の固着と滑走、弦の反射、胴の共鳴を1本の弦で計算します。移弦や他弦からの戻りは未実装です。

`shared/voices` で以下を実行すると、基準音（MIDI 50、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.417、最初の1秒の実効値は-18.40 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- viola-da-gamba | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

ガット弦がフレットに触れたときの減衰と開放弦の共鳴を調べる。

## 計算案

フレットを押弦点の片側ばね、指を損失付きの支持として離して配置する。隣の開放弦とは駒の速度で結ぶ。

計算式と状態の更新手順は[弓の固着と滑走](../../docs/acoustics/#bow)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

支持点間隔を3、6、9 mmとし、フレット接触回数と開放弦の離弓後300 msの電力を比べる。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

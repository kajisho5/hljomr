# アコーディオン / Accordion

[楽器一覧](../) · 鍵盤・自由簧 / Keyboards and free reeds · `EXP-ACC` · 単音試作 / Single-note prototype

## EXP-ACC-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pipe) · [出力測定](../../docs/disclosure/I-055/results.csv)

周期的な励振、非線形な流量変化、気柱の共鳴を近似します。運指、発音閾値、管形状から音程を求める計算は未実装です。

`shared/voices` で以下を実行すると、基準音（MIDI 65、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.212、最初の1秒の実効値は-20.48 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- accordion | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

蛇腹を反転した直後のリードの切り替わりと残響を調べる。

## 計算案

蛇腹の流れの符号に応じて対向リードの一方の弁を開く。弁が閉じてもリードの自由振動を保持する。

計算式と状態の更新手順は[自由簧](../../docs/acoustics/#free)、[気室と流量](../../docs/acoustics/#wind)を参照。

## 比較計画

圧力の符号を20、100、300 msで反転し、両リードの包絡が交差する時刻と谷の深さを測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

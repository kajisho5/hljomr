# E♭クラリネット（エスクラ） / E-flat clarinet

[楽器一覧](../) · 木管楽器 / Woodwinds · `EXP-ECL` · 単音試作 / Single-note prototype

## EXP-ECL-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pipe) · [出力測定](../../docs/disclosure/I-055/results.csv)

周期的な励振、非線形な流量変化、気柱の共鳴を近似します。運指、発音閾値、管形状から音程を求める計算は未実装です。

`shared/voices` で以下を実行すると、基準音（MIDI 74、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.144、最初の1秒の実効値は-20.14 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- eb-clarinet | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

短い管でリードの硬さと高音の発音閾値を測る。

## 計算案

E♭管の短い円筒部を固定し、同じ初期開口で単簧の等価ばね定数を変更する。

計算式と状態の更新手順は[簧の開口](../../docs/acoustics/#reed)を参照。

## 比較計画

ばね定数0.8、1、1.2倍で上のレジスターが100 ms持続する最小圧力を求める。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

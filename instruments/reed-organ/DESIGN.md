# リードオルガン / Reed organ

[楽器一覧](../) · 鍵盤・自由簧 / Keyboards and free reeds · `EXP-ROR` · 単音試作 / Single-note prototype

## EXP-ROR-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pipe) · [出力測定](../../docs/disclosure/I-055/results.csv)

周期的な励振、非線形な流量変化、気柱の共鳴を近似します。運指、発音閾値、管形状から音程を求める計算は未実装です。

`shared/voices` で以下を実行すると、基準音（MIDI 60、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.178、最初の1秒の実効値は-20.48 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- reed-organ | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

足踏みの周期と空気溜めの容量が各リードの音量に与える影響を測る。

## 計算案

吸気式を想定し、足踏みで吸い出す流量と空気溜めの圧力から各弁を通る流れを求める。外気を基準圧にする。

計算式と状態の更新手順は[自由簧](../../docs/acoustics/#free)、[気室と流量](../../docs/acoustics/#wind)を参照。

## 比較計画

毎秒1、2回の足踏みと容量0.5、1、2倍を組み合わせ、出力包絡の変調幅と圧力リップルを測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

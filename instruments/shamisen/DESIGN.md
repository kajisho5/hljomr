# 三味線 / Shamisen

[楽器一覧](../) · 和楽器 / Japanese instruments · `EXP-SHM` · 単音試作 / Single-note prototype

## EXP-SHM-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 50、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.283、最初の1秒の実効値は-31.35 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- shamisen | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

サワリ山への断続接触と皮張りの胴の放射を分けて測る。

## 計算案

一の糸の上端近くにサワリ山を置き、間隙を越えた部分だけ反力を加える。駒を通った力で表裏の皮膜を駆動する。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)、[接触と反発](../../docs/acoustics/#contact)、[膜と空気](../../docs/acoustics/#membrane)を参照。

## 比較計画

サワリ山の隙間0、0.1、0.3 mmで撥の変位を固定し、接触回数と皮膜放射の高域比を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

# 尺八 / Shakuhachi

[楽器一覧](../) · 和楽器 / Japanese instruments · `EXP-SKH` · 単音試作 / Single-note prototype

## EXP-SKH-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pipe) · [出力測定](../../docs/disclosure/I-055/results.csv)

周期的な励振、非線形な流量変化、気柱の共鳴を近似します。運指、発音閾値、管形状から音程を求める計算は未実装です。

`shared/voices` で以下を実行すると、基準音（MIDI 62、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.258、最初の1秒の実効値は-19.76 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- shakuhachi | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

メリ・カリによる歌口の遮蔽と気流角度の変化を分けて測る。

## 計算案

頭部の傾きから歌口の開放面積と噴流入射角を別々に算出し、端補正とエッジへの流量配分に反映する。

計算式と状態の更新手順は[気流とエッジ](../../docs/acoustics/#jet)を参照。

## 比較計画

傾き±10度で開口だけ、角度だけ、両方を変えた3経路の音高差と息成分の割合を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

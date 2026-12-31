# スネアドラム / Snare drum

[楽器一覧](../) · 太鼓・膜鳴楽器 / Drums and membranes · `EXP-SNR` · 単音試作 / Single-note prototype

## EXP-SNR-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 56、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.454、最初の1秒の実効値は-27.27 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- snare-drum | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

裏面の膜とスナッピーの断続接触が弱打と強打でどう変わるか調べる。

## 計算案

裏面に沿う響き線を両端固定の弦群で表し、各弦の8点で裏面との隙間を評価する。接触ごとに膜と線に反対向きの力を加える。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

響き線を外した場合と隙間0、0.2、0.5 mmで打撃速度を1、3 m/sに変え、衝突数と2〜10 kHzの残響を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

# ボンゴ / Bongos

[楽器一覧](../) · 太鼓・膜鳴楽器 / Drums and membranes · `EXP-BNG` · 単音試作 / Single-note prototype

## EXP-BNG-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 62、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.421、最初の1秒の実効値は-26.68 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- bongos | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

連結された大小の太鼓で片方を打ったときの振動伝達を測る。

## 計算案

大小の膜を別々の胴に載せ、連結木部だけを通じて2つの枠の速度差を減らす力を与える。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

小太鼓を1回打ち、連結の剛性を0、基準、2倍として大太鼓の最初のピークと伝達電力を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

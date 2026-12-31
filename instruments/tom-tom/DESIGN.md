# タムタム（ドラム） / Tom-tom

[楽器一覧](../) · 太鼓・膜鳴楽器 / Drums and membranes · `EXP-TOM` · 単音試作 / Single-note prototype

## EXP-TOM-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 50、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.456、最初の1秒の実効値は-23.01 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- tom-tom | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

上下ヘッドの調律差と打撃後の音高の曲がりを測る。

## 計算案

2枚の膜に独立の張力を与え、変位勾配の二乗に応じた追加張力と胴内圧を計算する。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

裏面と打面の張力比0.8、1、1.2で、最初の30 msと200 ms後の主ピーク差を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

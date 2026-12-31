# ハイハット / Hi-hat

[楽器一覧](../) · シンバル・小物打楽器 / Cymbals and auxiliary percussion · `EXP-HHT` · 単音試作 / Single-note prototype

## EXP-HHT-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 76、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.366、最初の1秒の実効値は-28.22 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- hi-hat | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

ペダルで変わる上下板の隙間と接触による制振を調べる。

## 計算案

上下板の初期角度と隙間をペダル位置から決め、周縁の8点で局所的な閉鎖を判定する。ペダルの仕事と板間の散逸を分離する。

計算式と状態の更新手順は[薄板の非線形振動](../../docs/acoustics/#plate)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

隙間0、2、8 mmで同じ強さで叩き、150 ms後に閉じたときの減衰と接触回数を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

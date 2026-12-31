# タムタム（銅鑼） / Tam-tam

[楽器一覧](../) · シンバル・小物打楽器 / Cymbals and auxiliary percussion · `EXP-TTM` · 単音試作 / Single-note prototype

## EXP-TTM-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 40、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.364、最初の1秒の実効値は-20.35 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- tam-tam | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

低い振動から高域へエネルギーが広がる時間と打撃強度の関係を調べる。

## 計算案

吊り位置の速度比例損失を含め、中心の深さと周縁の曲げを別のモード群として非線形結合する。低次だけを直接励振する対照を置く。

計算式と状態の更新手順は[薄板の非線形振動](../../docs/acoustics/#plate)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

マレットの運動エネルギーを1、2、4倍にし、重心周波数が最大になる時刻と高域への移行量を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

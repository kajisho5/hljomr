# シロフォン / Xylophone

[楽器一覧](../) · 有音程打楽器 / Tuned percussion · `EXP-XYL` · 単音試作 / Single-note prototype

## EXP-XYL-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 72、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.420、最初の1秒の実効値は-24.01 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- xylophone | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

木製音板の裏面の削り込みによる曲げモード比の変化を調べる。

## 計算案

音板を長手方向に32区間へ分割し、中央の削り込み量から区間ごとの断面二次モーメントと質量を更新して曲げ固有値を解く。

計算式と状態の更新手順は[振動モード](../../docs/acoustics/#modes)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

中央の厚さを元の100、80、60%とし、自由端条件で第2、第3曲げモードと基音の比を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

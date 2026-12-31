# ビブラフォン / Vibraphone

[楽器一覧](../) · 有音程打楽器 / Tuned percussion · `EXP-VIB` · 単音試作 / Single-note prototype

## EXP-VIB-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 65、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.238、最初の1秒の実効値は-21.40 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- vibraphone | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

回転翼で共鳴管の開口が変わるときの音量と位相の揺れを測る。

## 計算案

回転翼の角度から共鳴管の有効開口を周期更新し、板と管の結合係数に反映する。最終出力への一括変調は加えない。

計算式と状態の更新手順は[振動モード](../../docs/acoustics/#modes)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

翼の回転を停止、毎秒2、4回とし、放射の包絡周波数と瞬時位相の振れを測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

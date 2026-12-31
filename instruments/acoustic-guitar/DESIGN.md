# スチール弦アコースティックギター / Steel-string acoustic guitar

[楽器一覧](../) · 撥弦楽器・ギター / Plucked strings and guitars · `EXP-AGT` · 単音試作 / Single-note prototype

## EXP-AGT-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pluck) · [出力測定](../../docs/disclosure/I-055/results.csv)

撥弦位置と部分音損失を振動モードに反映します。指や撥の接触形状の時間発展は解いていません。

`shared/voices` で以下を実行すると、基準音（MIDI 52、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.245、最初の1秒の実効値は-21.47 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- acoustic-guitar | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

ピックの位置を変え、駒から表板へ伝わる倍音の谷を調べる。

## 計算案

有限幅のピックを弦上に投影し、弦ごとの駒力を表板の曲げと空洞の圧力に配分する。弦と放射を別出力にする。

計算式と状態の更新手順は[弦の進行波と駒](../../docs/acoustics/#pluck)を参照。

## 比較計画

開放E2の長さの1/5、1/7、1/9をはじき、各位置に対応する第5、7、9部分音の谷の深さを測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

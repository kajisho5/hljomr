# ライドシンバル / Ride cymbal

[楽器一覧](../) · シンバル・小物打楽器 / Cymbals and auxiliary percussion · `EXP-RDC` · 単音試作 / Single-note prototype

## EXP-RDC-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 63、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.387、最初の1秒の実効値は-20.57 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- ride-cymbal | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

カップとボウの打ち分けによる明瞭な打音と余韻の比を測る。

## 計算案

カップと外周の板厚と曲率を別に指定し、境界で変位と傾きをつなぐ。スティック先端の接触半径を固定する。

計算式と状態の更新手順は[薄板の非線形振動](../../docs/acoustics/#plate)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

半径の15、55、85%を叩き、最初の20 msと200〜500 msの電力比を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

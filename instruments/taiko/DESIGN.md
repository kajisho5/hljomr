# 和太鼓 / Taiko

[楽器一覧](../) · 和楽器 / Japanese instruments · `EXP-TAI` · 単音試作 / Single-note prototype

## EXP-TAI-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 38、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.350、最初の1秒の実効値は-22.16 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- taiko | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

鋲留めの両面膜と木胴の結合が打点によってどう変わるか調べる。

## 計算案

両面を鋲の位置で木胴につなぎ、胴の呼吸モードと内部の空気圧を分ける。撥の先端を有限面積の接触として扱う。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

打点の半径比0、0.5、0.8で胴を固定した対照と比較し、反対面の速度と胴の放射電力比を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

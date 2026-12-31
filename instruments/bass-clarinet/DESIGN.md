# バスクラリネット / Bass clarinet

[楽器一覧](../) · 木管楽器 / Woodwinds · `EXP-BCL` · 単音試作 / Single-note prototype

## EXP-BCL-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pipe) · [出力測定](../../docs/disclosure/I-055/results.csv)

周期的な励振、非線形な流量変化、気柱の共鳴を近似します。運指、発音閾値、管形状から音程を求める計算は未実装です。

`shared/voices` で以下を実行すると、基準音（MIDI 48、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.153、最初の1秒の実効値は-19.87 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- bass-clarinet | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

低音域の音孔の漏れとタンギング後の立ち上がりを比べる。

## 計算案

低音孔の閉鎖時にも小面積の漏れ分岐を残し、舌を離す動作を開口制限の解除で表現する。

計算式と状態の更新手順は[簧の開口](../../docs/acoustics/#reed)を参照。

## 比較計画

漏れ面積0、0.1、0.5平方mmで同一の5 msの開放操作から発音までの時間を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

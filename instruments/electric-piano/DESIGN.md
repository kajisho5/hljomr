# エレクトリックピアノ / Electric piano

[楽器一覧](../) · 鍵盤・自由簧 / Keyboards and free reeds · `EXP-EPN` · 単音試作 / Single-note prototype

## EXP-EPN-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 60、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.294、最初の1秒の実効値は-22.54 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- electric-piano | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

金属タインとトーンバーの結合が打鍵後の倍音変化に与える影響を測る。

## 計算案

打撃されたタインをトーンバーにばねで結合し、タイン先端と磁石の間隔から磁束を求める。結合を切った経路も保存する。

計算式と状態の更新手順は[接触と反発](../../docs/acoustics/#contact)、[振動モード](../../docs/acoustics/#modes)、[磁気ピックアップ](../../docs/acoustics/#pickup)を参照。

## 比較計画

2振動子の共鳴差を0、5、15 Hzで変え、発音直後と500 ms後の第2部分音比と包絡変調を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

# ハーモニカ / Harmonica

[楽器一覧](../) · 鍵盤・自由簧 / Keyboards and free reeds · `EXP-HCA` · 単音試作 / Single-note prototype

## EXP-HCA-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pipe) · [出力測定](../../docs/disclosure/I-055/results.csv)

周期的な励振、非線形な流量変化、気柱の共鳴を近似します。運指、発音閾値、管形状から音程を求める計算は未実装です。

`shared/voices` で以下を実行すると、基準音（MIDI 67、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.184、最初の1秒の実効値は-20.11 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- harmonica | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

口腔容積を変えたときの吹音・吸音リード間の結合とベンドを調べる。

## 計算案

1つの穴に吹音・吸音の簧を置き、共通の口腔空洞と狭い流路を接続する。反対向きの簧も圧力で受動的に動かす。

計算式と状態の更新手順は[自由簧](../../docs/acoustics/#free)、[気室と流量](../../docs/acoustics/#wind)を参照。

## 比較計画

口腔容積を30、60、90 mLに変え、片方の簧を固定した場合と両方を動かす場合のベンド幅を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

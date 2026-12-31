# コントラバスクラリネット / Contrabass clarinet

[楽器一覧](../) · 木管楽器 / Woodwinds · `EXP-CCL` · 単音試作 / Single-note prototype

## EXP-CCL-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#pipe) · [出力測定](../../docs/disclosure/I-055/results.csv)

周期的な励振、非線形な流量変化、気柱の共鳴を近似します。運指、発音閾値、管形状から音程を求める計算は未実装です。

`shared/voices` で以下を実行すると、基準音（MIDI 36、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.192、最初の1秒の実効値は-19.71 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- contrabass-clarinet | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

長い管の周波数依存損失が最低音の倍音に及ぼす影響を調べる。

## 計算案

長い円筒管を折り返しごとに分割し、各区間長に比例した粘性・熱損失を反射波に適用する。

計算式と状態の更新手順は[簧の開口](../../docs/acoustics/#reed)を参照。

## 比較計画

管長を固定して損失係数0.5、1、2倍で最低音の第3、第5、第7部分音の基音比を比べる。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

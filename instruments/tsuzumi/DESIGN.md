# 小鼓 / Kotsuzumi

[楽器一覧](../) · 和楽器 / Japanese instruments · `EXP-TZM` · 単音試作 / Single-note prototype

## EXP-TZM-001　最初の発音

2026年12月31日 JST · [楽器固有の設定](voice.rs) · [計算と再生](../../shared/voices/#strike) · [出力測定](../../docs/disclosure/I-055/results.csv)

打撃幅と固有振動の比、減衰から打音を計算します。接触面の空間分布や材質定数は未校正です。

`shared/voices` で以下を実行すると、基準音（MIDI 63、操作強度0.72）を2秒間試聴できます。試験時の48 kHzの出力ピークは0.432、最初の1秒の実効値は-24.63 dBFSです。打楽器のMIDI番号はモード群の基準です。

```sh
cargo run --offline --locked --release -- tsuzumi | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

## 次の研究課題

以下はI-054の設計案です。提案した比較実験は未実施です。

調緒を握って張力を変え、打撃直後の音高と減衰を測る。

## 計算案

調緒の締め込みを両面の張力へ変換し、中央のくびれを空気の慣性として2つの空洞をつなぐ。張力変更時に変位を引き継ぐ。

計算式と状態の更新手順は[膜と空気](../../docs/acoustics/#membrane)、[接触と反発](../../docs/acoustics/#contact)を参照。

## 比較計画

打撃の50 ms前、同時、50 ms後に同じ量だけ締め、発音100 msの音高推移と減衰を測る。

[初期化と比較手順](../../docs/acoustics/)に沿って入力条件と出力を記録し、操作中の過渡応答と操作後の変化を分けて評価する。

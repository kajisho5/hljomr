# HLJOMR Violin · EXP-VLN-001

[I-059](../../docs/disclosure/I-059/)では弾いていない3本の開放弦から駒に戻る振動を追加しました。以下の数値は初版です。

G3・D4・A4・E5のうち1本を弓で鳴らすRustの実験です。同じラでも、A線の開放とD線を押さえたときで何が変わるかを聴けます。外部録音、マイク、残響処理は使っていません。音声生成部は外部クレートに依存しません。

## 試聴

このディレクトリでRust 1.85以降とFFmpegのffplayを使います。出力は48 kHz、モノ、32ビット浮動小数点の生データです。再生音量は小さめから始めてください。

```sh
cargo run --release --offline --locked --example listen | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

| 開始 | 弾き方 |
| --- | --- |
| 0秒 | G・D・A・Eの開放弦。各音は1.6秒弾いて0.9秒弓を離す |
| 10秒 | A4のまま駒から18、35、50 mmの順。弓圧と弓速は固定 |
| 17.5秒 | D線を7半音上で押さえたA4。後半の20秒から左手を5.6 Hz、最大±18セントで揺らす |

[試聴例](examples/listen.rs)の `Violin::new` で出力レート、弦、押弦位置（0〜12半音）、基準音、接点を指定します。`Bow` の弓速は符号で向きが変わります。弓速0で押しつけたまま止める場合と、弓圧0で離す場合は余韻が異なります。音声処理中の確保はありません。

## 測定

```sh
cargo test --locked --offline
# Python 3 + NumPy
cargo run --release --offline --locked --example probe | python3 measure.py > /tmp/violin.csv
```

- 48 kHz・A4=440 Hz、44.1 kHz・440 Hz、96 kHz・442 Hzの3組。各弦を開放から12半音上まで弾きます。標準は弓圧0.65 N、弓速0.32 m/s、駒から35 mm。距離は押弦後の弦長に比例させ、下限12 mmとします。
- 開放・7・12半音では弓圧（0.40、0.90 N）、弓速（0.22、0.45 m/s）、距離（開放換算18、50 mm）を1項目ずつ変えます。合計は3組 × 4弦 × (13 + 3 × 6) = 372条件です。
- 各音は1秒後に弓を離します。300〜970 msをHann窓で切り出し、65,536点FFTで目標±7%の範囲にある最大ピークを対数放物線で補間します。推定基音と整数倍の±10 Hzに入る電力の割合を `harmonic` とします。発音直後の `attack_harmonic` は0〜200 ms、32,768点FFT、目標基音と整数倍の±15 Hzで別に計算します。
- 検査基準は絶対誤差6セント未満、定常部の倍音比率80%超、実効値−60 dBFS超、離弓350〜450 msの実効値が定常部より5 dB超低く、全体の絶対ピークが1未満であることです。

[実出力の測定値](results.csv)では372条件の音高の絶対誤差は中央値0.49セント、最大5.03セント（48 kHz、開放G線、駒から18 mm）。開放A線を48 kHzで弾くと、接点18、35、50 mmで定常部の電力重心は約1,905、964、950 Hzでした。駒に近い音は標準より約2.1 dB小さく、高い倍音の比率が上がりました。

これらは調整に使った条件での数値です。実器との一致、聴感上の自然さ、全パラメータの組み合わせに対する安定性は未確認です。重音、隣の弦の共鳴、持続したままの運指、MIDI、プラグインはまだありません。[設計メモ](DESIGN.md)

## Listening guide

Run the first command above from this directory with Cargo and ffplay. The 22.5-second mono example starts with the four open strings. At 10 seconds it repeats A4 at bow contacts of 18, 35 and 50 mm from the bridge. At 17.5 seconds it plays the same pitch on the D string, first straight and then with finger vibrato. This is a single-string research model with a provisional body filter. The figures in the CSV describe synthesized output only.

# I-055　単音試作98種類の実出力

2026年12月31日 JST · [実装・再生](../../../shared/voices/) · [楽器別索引](../../../instruments/) · [測定392件](results.csv) · [照合表](../I-055.sha256)

## 公開内容

I-054で未実装だった98種類について各 `EXP-XXX-001` の発音実験を公開する。XXX はCSVの code 欄。各楽器の計算入力は `instruments/<slug>/voice.rs`、比較計画は同じ場所の DESIGN.md。既存のピアノとバイオリンは含めず、独立の実験を維持する。

この版で実装したのは擦弦5、撥弦近似19、管・自由簧41、打撃33種類の単音。共通のRustライブラリが各楽器固有のパラメータを解釈する。録音は使用しない。物理系を簡略化し、周期的な励振や共鳴モードの近似を含む。初版のすべての仮説を実装したわけではない。実器の測定から係数を同定する作業、奏法の連続変化、合奏、プラグイン、実機遅延、第三者による聴感評価は未実施。

## 再現条件

Linux x86-64、Cargo 1.101.0、NumPy 2.3.5。各音を静止状態から1秒発音、1秒解放。打撃音は自然減衰。サンプルレートと操作強度は48 kHz・0.72、48 kHz・0.36、44.1 kHz・1.0、96 kHz・0.72の4組。A4=440 Hz。モノラル、f32le。擬似乱数は各音で1234567から開始。試聴用の末尾フェードは測定時には無効。実行はリポジトリのルートから行う。

```sh
export OPENBLAS_NUM_THREADS=1
cargo run --offline --locked --release --manifest-path shared/voices/Cargo.toml -- probe | python3 shared/voices/measure.py > /tmp/voices.csv
cmp /tmp/voices.csv docs/disclosure/I-055/results.csv
```

- peak は全区間の絶対ピーク。rms_dbfs、offset、centroid_hz は最初の1秒の実効値、絶対平均値、窓なしの電力重心。tail_dbfs は最後の200 msの実効値。下限は−180 dBFS。pcm_sha256 はヘッダーなしの2秒分の標本に対する値。環境や数学関数の違いでビットが変わり得るため、他環境のCIは出力条件を検査する。
- 64ビット精度で集計。全標本が有限、ピークが0.001超かつ1未満、実効値が−60 dBFS超、offset 0.005未満、余韻の実効値が最初の1秒未満かを確認する。48 kHzで各音をノルム1に揃え、強度間と標準強度の楽器間の内積絶対値が0.99999未満か調べる。テンポ、音高、位相の違いでも変化し、知覚的な識別性能を測る指標ではない。
- fundamental_cents は打撃以外の65種類のみ。160〜910 msのHann窓、131072点FFT、目標周波数±8%の最大ピークを対数放物線で補間。全体最大の100万分の1以下に相当する微弱な電力や局所ピークがない場合を検出し、誤差6セント未満を検査する。全音域や音高の知覚を保証しない。

## 結果と失敗

- 392件の発音、余韻、有限値の検査が合格。最大ピーク0.665793、最小実効値−38.93 dBFS。標準強度98音で波形の内積絶対値は最大0.96901。打撃以外の260件で基音の最大絶対誤差2.111セント。調整に使った条件での結果である。
- 当初アルトフルートと尺八は同じMIDI 62で波形が近く、最初の1秒の内積絶対値が0.9914だった。エッジの偏りと雑音の直接経路を加えた。直流除去の導入前にはチェロの1秒平均が約0.023に達した。
- 弓の接触位置と摩擦係数の調整前はコントラバスで−6.288セント、ヴィオラ・ダ・ガンバで+9.467セント。ウードの複弦差は−4.8から−2セントへ変更。基準音付近の結果から選んだため、次回は調整に使っていない音域で検証する。
- 既知の制約として、打楽器の固有周波数比、弓の荷重、管のフォルマントは仮定。長い余韻は2秒では測り切れない。リリース後のエネルギーを過小評価しないよう今後は長窓を追加する。

## Scope

This record covers 98 first-sounding prototypes and 392 isolated note renders. Individual parameters, shared Rust sources, CLI, tests and the measurements are included in the manifest. These are reduced models without instrument recordings. Passing the signal checks does not establish acoustic realism or patent status.

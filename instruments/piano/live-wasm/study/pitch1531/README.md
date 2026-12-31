# Checking the pitch of every key

[All studies](../) · [Piano overview](../../../)

These measurements compare the lowest partial of each note against equal temperament.

## Experiment log in Japanese

### 1531　全88鍵の基音を12平均律に合わせる

[試奏室で1527と比較](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1531&note=69&strike=medium) ｜ [全88鍵の結果](keys.md) ｜ [調整前の診断](../pitch1530/README.md)

A4の設定値を a、MIDI番号を k として、全鍵の基音を a × 2^((k−69)/12) Hz にそろえた。試奏室では1531を初期選択にした。ストレッチ調律は1527で比較できる。A4で基準を確認してから、A♯3、C5とC6、C♯6、C7とC8を比べると、音程と余韻の変化を切り分けやすい。

## 何を変えたか

1. 弦の寸法、気温、湿度、従来の調律と整音の係数が決まった後に、[各弦の周波数を換算](../../../physics/src/live/register_voice.rs)する。上の部分音にも同じ周波数倍率を掛けて、弦の曲げ剛性に起因する非整数倍の関係を残す。第2部分音の分裂は残し、基音は全弦を同じ周波数にする。温湿度による音色の変化は残るが、基音の変化は打ち消す。
2. 打鍵による一時的な張力の上昇、直交振動の1.0017倍、実験57の補助振動の約0.31 Hzのずれを基音から取り除いた。特に低音では小さなHz差もセントに換算すると大きくなる。
3. 基音が駒を動かす力を保ちながら、駒から基音へ戻る力を従来の1 %にした。戻りに対応する静的な反力補正も縮小。上の部分音の双方向結合は残した。これは音程の安定を優先した近似で、基音での相反性や他の弦から受ける共鳴は弱まる。1 %は物性の実測値ではない。
4. 係数の変更は設定時だけに行う。サンプルごとの音程検出、再生速度の変更、後段のピッチシフトを使わない。従来の音源は切り替え時に同じ設定値に戻る。

## 設定値と実出力

[検査](../../../physics/src/live/paths.rs)では44.1、48、88.2、96、176.4、192 kHzのそれぞれで、440 Hz（20 ℃、50 %RH）と442 Hz（23 ℃、65 %RHで3時間）を指定した。離散ばね係数から逆算した基音の差は全88鍵で0.0001セント未満。比較元の1527を再選択してばね、駒の係数、補助振動の復帰も検査する。

[収音した352打](1531.csv)は[1529と同条件](../pitch1530/README.md)。48 kHz、20 ℃、50 %RH、連弾の人体モデル、近接マイク2本、ペダルなし。50〜1140 msのスペクトルの基音付近のピークを測る。基音が弱い最低域や打音が残る短い区間では推定値が動く。すべての瞬間に出力波形のピークが完全に一致するという意味ではない。

- A4＝440 Hzの中打で、絶対偏差の中央値は2.825から0.034セント、最大は42.295から0.348セントになった。A♯3の前半と後半の差は +11.37から +0.52セント。
- 同じ中打で初期（20〜180 ms）の変化の中央値は +0.12 dB、後半（180〜450 ms）は +0.57 dB。後半ではA5が +6.66 dB、C♯6が +6.68 dB、F6が−3.04 dB。複弦がそろうと干渉で弱まっていた音も残る。音程に対する好みと余韻の好みを別々に確かめたい。
- 12平均律では、下の弦の第2部分音と上の弦の基音に差が残る。和音のうなりをすべて消す設計ではない。音程規則の選択は利用者の意向による。録音の調律曲線を模倣する目的ではない。

## 再計算

instruments/piano から実行。CAPSULE は試奏室の tests/capsule.cjs。音声はメモリ上で処理する。集計はPython標準ライブラリのみ。

```sh
cargo test --locked --all-features --manifest-path physics/Cargo.toml --lib exact_pitch_all_keys
RUSTFLAGS=-Ctarget-feature=+simd128 cargo build --locked --release --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml
wasm=live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm
python3 live-wasm/study/pitch1530/capture_pitch.py 1531 "$wasm" "$CAPSULE" > /tmp/1531.csv
python3 live-wasm/study/pitch1531/report.py
node live-wasm/study/deadline/clock.cjs "$wasm" --1531
node live-wasm/study/reduction/perform.cjs "$wasm" --1531
```

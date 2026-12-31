# The sound of a key strike

[All studies](../) · [Piano overview](../../../)

A single high note and a fast repetition can reveal different problems. This study examines their attacks separately.

## Experiment log in Japanese

### 1533〜1750　高音の打音と連打を分けて整える

[試奏室でD♯6の中打を比較](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1750&note=87&strike=medium) ｜ [D♯7の強打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1750&note=99&strike=bright) ｜ [測定結果](results.md) ｜ [実験索引](index.csv)

試奏室は所有者限定。初期音は1531。1750を選んで「1531と1750を聴き比べる」を押すと、音量を合わせた単音で比較できる。連打は同じ鍵の反復か既存MIDIで聴く。A4、マイク、ペダル、音量を固定する。打ち始めの硬さ、音の伸び、前の音と重なった時の突出を別々に判断してほしい。

[1532の調査](../metal1532/README.md)で、D♯6は打撃に応じた共鳴、D♯7は基音そのものの立ち上がりと連打に反応した。1750では両方を同じフィルターに通す方法を見送った。以下の係数は試聴用の仮説。実物の部品を測定した値や、聴感上の優劣を示す数値ではない。

![初打と4打目のレベル差。左がD♯6、右がD♯7](phase.svg)

180 msではD♯6の4打目と初打の差が+4.75から+4.26 dBへ、D♯7では+5.43から+4.12 dBへ縮まった。D♯6で約0.40 ms延ばすと−2.50から−3.01 dBへ谷が深くなる。横軸はそれぞれ基音の約1周期分。点が実測、線は見やすくするため点を結んだもの。

## 何を変えたか

- **1533〜1550**　中高域の1640 Hz放射経路を残す割合3段階と、最初の16 msを時定数とする直接音の正の増幅を残す割合2段階を組み合わせ、強さ38、72、105で比較。両経路とも最大半減。前者はMIDI 78〜85、後者は89〜99で滑らかに調整する。既存の抑制や持続部は保った。[設定処理](../../../physics/src/live/action.rs)
- **1551〜1570**　ハンマーと弦の間隔は接触中に再評価される。MIDI 77以上では打鍵時点の弦速度で約12 ms先のハンマーを補正する処理を外した。同じ鍵を再打鍵したとき、基音の周期数と最寄りの整数の差が0.25周期以上なら追加損失はゼロ。0.08周期以下なら最大、220〜420 msで減少し、420 ms以後はゼロ。打撃計算開始後の約0.8 msだけ、既存の損失項を基音換算で最大510 /s増やす。音域の重みは78〜85で増す。ダンパーのない鍵にも適用する数値的な近似であり、弦の変位や音声を切らない。
- **1571〜1650**　鍵盤とアクションの80条件は[研究用コード](../../../physics/src/live/action/study.rs)だけで動く。機構ノイズも発音遅延も追加しなかった。
- **1651〜1700**　5鍵で打鍵関連の処理を一つずつ外した。離鍵後7 ms以上で必ず1になる係数の計算を省いた。速い離鍵では元の式を保つ。[性能と制約](../../../../../docs/PERFORMANCE.md)
- **1701〜1750**　全88鍵を低い方から隣接2鍵ずつ44組で比較し、最後に6つの検証を行う。218個の番号は条件や検証の識別子で、別々の音源の数ではない。

## 鍵盤の材質と隙間

[計算表](bench.csv)は指先に相当する位置に5 Nを加える仮定。支点から前へ230 mm、後ろへ220 mm、幅22 mm、厚さ21 mmの梁の慣性と曲げを計算する。木材と上貼り、ウィペン、ハンマーの等価質量を鍵盤前端へ換算し、支点とガイドの摩擦、荷重、曲げに要する仕事を差し引く。ハンマーがジャックを離れてからのシャンク損失と重力を含めた打弦前の収支を balance_j に記録した。ピアノ全体のエネルギー保存を証明する検査ではない。

|条件|設定と解釈|
|---|---|
|1571〜1600|標準は密度430 kg/m³、ヤング率10 GPa、上貼り4 g、隙間0.6 mm、摩擦係数0.16。material 1〜4は順に木材550 kg/m³・12 GPa、上貼り7 g、隙間0.3 mm、摩擦係数0.26へ変更。湿度30・50・70 %と横変位0.1・0.5 mmを組み合わせる。|
|1601〜1650|variant 0は標準、1〜9は順にレバー比、ウィペン慣性、レットオフ、シャンク損失、バックチェック距離、反復ばね、ジャック復帰距離、底付きフェルト剛性、支点摩擦を変える。反復間隔50・56・58・60・100 ms。35 msで指を離す仮定。復帰が間に合わないと launch_m_s はゼロ。実機の連打限界とは別。|

湿度50 %、横変位0.5 mmで隙間を0.6から0.3 mmへ狭めると、隣の鍵の反力は0から0.42 N、打弦速度は2.822から2.801 m/sへ変わった。底付きフェルトを硬くすると押し込み量は1.015から0.772 mmへ変化し、打弦速度は同じだった。レットオフ以後に底付きする設定から予想される結果。摩擦音や接触音の大きさはこの計算から決められない。同じMIDI強度を既にハンマー速度の代理としているため、二重に補正しない。

## 測定条件と読み方

[経路別の表](paths.csv)は48 kHzの収音前3出力。first_db と last_db は各打鍵の0〜35 ms、body_db は最終打の40〜110 ms。hammer_j は予定打撃の運動エネルギー、before_j と after_j は12、13 ms時点の主弦基音1モードの推定エネルギー。弦とハンマーが交換する全仕事は含まない。

- 1533〜1550の mode は0〜2が放射の削減0、50、100 %、3〜5は同順で直接音の初期増幅も最大半減。
- 1551〜1570は180 msに基音周期の0、1/4、1/2、3/4を足して標本へ丸める。mode 0から順に1531、整音のみと先行速度補正の解除、これに位相を問わず340 /s追加、同相側だけ340 /s、同相側だけ510 /s。位相は打鍵時刻からの推定で、衝突時の観測値ではない。
- 1651〜1700は120 ms間隔、強さ105で4回。mode 0が1750、1〜6は打鍵時の実験68、69、70、71、72、101を個別に無効化。7は追加損失なし、8は機構音量ゼロ、9は硬さ−0.7。中立設定で差が出ない場合も別の環境では変わる。

1745は6鍵、2強度、2間隔、各4打。1746は2鍵各9間隔。両方とも近接マイク2本、連弾の人体条件、離鍵80 ms。[1747](clock.csv)は6レートで1750の直接計算と高速経路および旧1531の出力をそれぞれビット単位で照合。[1748](pedal.csv)は5パターン×5ペダルで23・128標本ずつ処理して一致と完全消音を検査。idは既存テストのケース番号。[1749](burst.csv)は88鍵同時連打。1750は同梱演奏の[全曲集計](performance.txt)。収音前50 msでの基音付近のレベルで、各群は件数、下位四分位、中央値、上位四分位の順。連打は250 ms以内の中打。和音やペダル、前の音の強さが交絡する。

## 再計算

instruments/piano で実行。単音と連打のマイク計測には非公開試奏室の CAPSULE（tests/capsule.cjs）、演奏集計には ROOM（dist）、旧版比較には OLD（1531のWasm）を指定する。記録済みの表の検査と集計は Python 標準ライブラリのみ。

```sh
a=live-wasm/study/action1750
r=live-wasm/study/metal1532
python3 "$a/report.py"
cargo test --locked --all-features --manifest-path physics/Cargo.toml --lib live::action:: -- --include-ignored --nocapture --test-threads=1
RUSTFLAGS=-Ctarget-feature=+simd128 cargo build --release --locked --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml
w=live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm
python3 live-wasm/study/pitch1530/capture_pitch.py 1750 "$w" "$CAPSULE"
PIANO_PROFILE=1750 python3 "$r/measure.py" "$w" "$CAPSULE" --normal
PIANO_PROFILE=1750 python3 "$r/phase.py" "$w" "$CAPSULE"
node live-wasm/study/deadline/clock.cjs "$w" "$OLD" --1750
node live-wasm/study/reduction/perform.cjs "$w" --1750
for n in 1531 1750 1750 1531 1531 1750; do
  PIANO_BURST_ONLY=1 node live-wasm/study/reduction/perform.cjs "$w" --"$n"
done
node "$r/score.cjs" "$ROOM" m215 1750 "$w"
```

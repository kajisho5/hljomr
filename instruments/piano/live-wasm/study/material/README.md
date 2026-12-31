# Piano dimensions and the sound of soft playing

[All studies](../) · [Piano overview](../../../)

The study explores how changes in the dimensions and materials of a grand piano affect the fading sound.

## Experiment log in Japanese

### グランドピアノの寸法と弱打の余韻

2026年12月29日 JST ｜ I-032 ｜ [計画](PLAN.md) ｜ [実験1301〜1400の索引](index.csv) ｜ [試奏室・D6弱打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400&strike=soft)

D6の弱打で、打鍵の約1秒後に音が沈む。打弦時にどの成分を励起したかと、その後に複弦から駒へ力が伝わる過程を分けて調べた。1400は比較候補。録音に対する誤差と弾き手の音の好みは別に評価する。

## 1301〜1336　部品を一つずつ変える

[設計の基礎と文献](../phase/DESIGN.md)・[226本の弦の公称寸法](../phase/scale.svg)を出発点に、A2、C4、D6で強さ38、115を測った。毎回1300を初期化し、12要因に低・基準・高の3水準を設定。計216打鍵。[全条件](sweep.csv) / [高水準から低水準を引いた差](sensitivity.csv)。

弦長 L、線密度 μ、基準周波数 f に対し張力 T = μ(2Lf)² を保つように張り直す。丸い鋼線の非調和係数は E d⁴/(T L²) に比例する。E はヤング率、d は芯線径。長さだけ変えるときは打弦点までの距離を固定し、張力は長さの2乗、非調和係数は長さの負の4乗で変える。巻線は芯線と巻材を区別する。[実装](../../../physics/src/live/material.rs)

響板は板厚 h に対して有効質量が h、曲げモードの周波数が h√(E/ρ) に比例すると近似した。密度 ρ と各モードの Q を固定し、9モードを同時に動かす。木目方向別の剛性、響棒、クラウン、駒の接着、残留応力を個別に同定するには実物の測定が必要。以下はモデル内の感度で、製造公差や加工の推奨値を示すものではない。

| D6 弱打、基準からの振り幅 | 初期の倍音比の差 dB | 約1秒後の相対音量の差 dB |
|---|---:|---:|
| 弦長 ±3% | +0.941 | −0.504 |
| 線径 ±3% | +0.555 | −0.776 |
| 鋼のヤング率 ±6% | −0.805 | +0.003 |
| 線密度 ±3% | +1.208 | −0.383 |
| ハンマー質量 ±8% | −2.207 | −0.005 |
| フェルトの接触剛性 ±18% | +1.547 | +0.012 |
| 打弦点までの距離 ±7% | −0.929 | +0.251 |
| 接触幅 ±20% | +0.006 | +0.002 |
| 駒の結合 ±10% | +1.469 | +2.525 |
| 響板厚 ±5% | +0.270 | −3.669 |
| 響板の有効ヤング率 ±10% | +0.316 | −3.014 |
| 3本目からの反力 ±50% | −0.015 | +6.935 |

ハンマーの重さを変えてもD6の消え際はほぼ動かなかった。反力だけを変えると大きく動くが、往復の力の釣り合いを崩す。診断専用に留めた。共通の板厚を1鍵のために変更する案も見送った。

## 1337〜1382　変更を絞る

- [基音](base.csv)の分離幅6段階と損失5段階を強さ38、76、115で測定。[第2部分音](upper.csv)の4×4条件では基音を1.62倍、損失1倍に固定。追加で[打弦点と質量](voicing.csv)、[組み合わせ](confirm.csv)、[第2部分音の出力](partials.csv)を比較した。
- D6の基音の分離幅と損失は2.15、1.1倍から1.62、0.9倍へ。第2部分音は1.35、1倍から1.95、1倍へ。打弦点までの距離は約16.05 mmから17.18 mmへ。C♯6とA6の弱打の損失も調整した。
- 第2部分音は初期のずれが1.7 dB以上、推定雑音床から10 dB以上の候補を選び、強度に応じ出力係数を連続的に変えた。これは録音に合わせた整音で、実測した材質定数とは区別する。校正と評価で同じ録音を使うため、別個体への汎化は未確認。

## 1383〜1400　出力と負荷

[88鍵×3強度](keys.csv)のうち欠測・保留9条件を除き、従来と同じ255条件で比較した。左右両方を保存し、評価はMIDI 60未満を左、それ以外を右に固定。相対音量は20〜180 msを基準に880〜1040 msの実効値を比較する。[帯域別集計](summary.csv) / [部分音別集計](metrics.csv)

| 録音との平均絶対誤差 | 1300 | 1400 |
|---|---:|---:|
| D6弱打、約1秒後の相対音量（1条件） | 16.72 | 6.71 |
| F5〜C8、初期倍音比（95条件） | 4.8557 | 4.4487 |
| F5〜C8、約1秒後（95条件） | 6.2265 | 5.9383 |
| 全域、初期倍音比（255条件） | 4.7863 | 4.6345 |
| 高音の弱打、基音が雑音床より10 dB以上の386窓 | 5.3923 | 5.2898 |
| D6の基音、1秒以降の33窓 | 4.4478 | 5.1555 |
| 高音の倍音比、200 ms時点（95条件、部分音解析） | 12.5462 | 12.5969 |

単位はdB。D6弱打の約1秒後は録音 −8.796、1300 −25.517、1400 −15.505。基音だけならD6の57窓平均は4.6374から4.6777に悪化した。高域の初期倍音比は改善41、悪化25、同値29。[和音の差](chord_summary.csv)はマイク3条件で旧版との差を測った。実録の和音に対する優劣は未判定。

[時系列](observation.csv)では9個の160 ms窓で各ピークの位相を測った。D6弱打の相対位相の集中度 |mean(exp(i(φ₂−2φ₁)))| は録音0.279、1300で0.402、1400で0.285。雑音や非調和性も影響し、音の自然さを直接測る指標ではない。E1強打は第5〜8倍音と第2〜4倍音の帯域比が録音で−3.63から−1.46 dB、1400で+2.81から+3.44 dB。最低域の時間変化には差が残る。残響や環境音を足す前に、同一のマイクと演奏で離鍵と和音を聴き比べたい。

[連打10組](timing.csv)と[可変条件25組](speed.csv)で同じ音色の高速化前後の標本が一致。[6標本化周波数](clock.csv)の検査も通過。仮想出力で[88鍵の連打](burst.csv)は補間ゼロでも36秒の演奏に37秒以上かかった。[性能記録](../../../../../docs/PERFORMANCE.md)を参照。実機の連続再生と聴感評価は未確認。

## 再現手順

instruments/piano から実行。保存済みの表の再集計はPython標準ライブラリで動く。新規測定にはNumPy、Node.js、[SIMD版](../../README.md)のWASM、試奏室のマイク処理 CAPSULE の絶対パスと許諾済みの単音資料 LIB を使う。PROBE は同じビルドに --features phase-probe を追加した測定専用版。REF は高速化前の74d0d7e、OLD は32e3eb6。

```sh
r=live-wasm/study/material
python "$r/report.py"
# 以下は個別測定。標準出力を各CSVと照合する
python "$r/sweep.py" "$PROBE" "$CAPSULE"
python "$r/search.py" base "$PROBE" "$CAPSULE"
python "$r/search.py" upper "$PROBE" "$CAPSULE" 1.62 1
python "$r/voicing.py" "$PROBE" "$CAPSULE" voicing
python "$r/voicing.py" "$PROBE" "$CAPSULE" confirm
python "$r/partials.py" "$PROBE" "$CAPSULE"
python "$r/detail.py" "$WASM" "$CAPSULE" "$LIB"
python "$r/observation.py" "$WASM" "$CAPSULE" "$LIB"
python "$r/chords.py" "$WASM" "$CAPSULE"
python "$r/all.py" "$WASM" "$CAPSULE"
python live-wasm/study/soft/listen.py 1400 "$WASM" "$CAPSULE" | awk -F, 'BEGIN{OFS=","} NR>1{$1=1399}1'
node "$r/timing.cjs" "$REF" "$WASM"
python "$r/identical.py" "$REF" "$WASM" 1400
python "$r/identical.py" "$OLD" "$WASM" 1300
node live-wasm/study/deadline/clock.cjs "$WASM" "$OLD" --1400
node live-wasm/study/reduction/perform.cjs "$WASM" --1400
node live-wasm/study/reduction/perform.cjs "$WASM" "$REF" --1400
```

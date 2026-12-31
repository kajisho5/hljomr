# What changes when part of the piano model is switched off?

[All studies](../) · [Piano overview](../../../)

These tests isolate a wound bass string and the fading sound of a high D. They help identify which parts of the model contribute to each sound.

## Experiment log in Japanese

### 実験1401〜1410　低音のミの巻線と高音のレの余韻

2026年12月29日 JST ｜ [計画](PLAN.md) ｜ [10条件](index.csv) ｜ [集計](summary.csv) ｜ [録音と計算の各窓](observations.csv)

[弱打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1410&strike=soft)・[強打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1410&strike=bright)・[和音](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1410)。1400と1410で差が出るのはE1を直接打鍵したとき。音量合わせを有効にすると再生順を伏せて比較できる。聴取者による評価は未実施。

## 何を減らすか

基準は1400。既存の近接マイク2本、連弾の人体条件、48 kHzで個別に合成。アイオワの単音資料の録音を従来の開始検出に合わせた。強さ38と115で係数を決め、76で照合した。中打は過去の実験でも使った同一個体であり、独立の検証資料ではない。

- 1401〜1406　D6の基音の分離幅だけを1300に戻すと、弱打で1秒以降の基音の平均絶対誤差は6.10から4.66 dBに減った。一方、880〜1040 msの相対音量誤差は6.71から15.76 dBに増えた。基音損失、打弦点、第2部分音の変更をそれぞれ外しても改善は一貫せず、D6は1400を維持した。
- 1407〜1409　E1の巻線からの追加放射を切ると、強打の第5〜8倍音の帯域比の誤差が5.34から8.07 dBに増えた。半分にすると0.92 dBまで縮まったが、弱打では逆に0.94から1.38 dBに増えた。
- 1410　E1だけ、強さ38以下で元の75%、76以上で50%を残す。間は t = (v−38)/38 として 0.75−0.25 t²(3−2t) でつなぐ。既存の放射係数を打弦時と設定変更時に再計算する。響板・他の弦への反力、固有振動数、減衰、マイクを保ち、音声処理の各標本にフィルターを追加せずに比較した。

| E1の録音との平均絶対誤差（9窓） | 1400 | 追加放射なし | 半分 | 75% | 1410 |
|---|---:|---:|---:|---:|---:|
| 弱打 | 0.94 | 4.51 | 1.38 | 0.69 | 0.69 |
| 中打 | 3.67 | 5.48 | 0.65 | 2.10 | 0.65 |
| 強打 | 5.34 | 8.07 | 0.92 | 3.40 | 0.92 |

単位はdB。E1は左チャンネルで第5〜8倍音帯域（基準周波数の4.5〜8.5倍）のエネルギーを第2〜4倍音帯域で割った比。開始20、100、200、320、440、560、680、800、880 msの各160 ms。D6は右チャンネルで基音の20〜180 msに対する減衰を1000〜2200 msまで120 ms間隔の11窓で比較。表の曲線と全体の音量は区別する。

## 残る差

強打の最初の20 msと20〜180 msの音量比の誤差は6.14から7.04 dBへ悪化した。弱打の約1秒後の音量誤差も2.08から2.11 dBへわずかに増えた。したがって1410は選択式とし、初期設定は1400を維持する。

[離鍵の比較](release.csv)では800 msで離鍵し、その前のステレオ実効値を揃えた。強打のE1は1410に+3.10 dB必要で、離鍵後500〜1200 msの差は+3.07 dB。音量合わせの影響を強く受ける。E1・G♯1・B1の和音の同区間は+0.76 dB。隣のD♯1、F1とD6・F♯6・A6の和音は左右全標本が一致した。残差の表示下限は−240 dB。離鍵の結果は両モデル間の差で、録音との優劣は未評価。

[試奏版の再測定](candidate.csv)で上の係数を確認。[発音と消音の25条件](perform.csv)は従来の751〜775を再使用。128標本と23標本で出力が一致し、強制消音後はゼロ。時間制限のある実機の負荷試験は別途必要。

## 再現

instruments/piano で実行。保存済みの再集計はPython標準ライブラリのみ。合成は[通常のSIMD版](../../README.md)を WASM、同じビルドに --features phase-probe を加えた測定版を PROBE とする。マイク処理 CAPSULE は本人限定の試奏室の tests/capsule.cjs、LIB は従来と同じ単音資料のディレクトリ。再測定にはNumPy、ffmpeg、Node.jsとマイク処理の依存ライブラリも使う。測定版の巻線の切替は初期状態からE1単音だけを打鍵した直後に使用する。

```sh
x=live-wasm/study/ablation
python "$x/report.py"
python "$x/trials.py" "$PROBE" "$CAPSULE" "$LIB" > "$x/observations.csv"
python "$x/verify.py" "$WASM" "$CAPSULE"
node live-wasm/study/reduction/perform.cjs "$WASM" --1410 > "$x/perform.csv"
python "$x/report.py"
```

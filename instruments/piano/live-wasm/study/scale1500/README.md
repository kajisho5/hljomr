# Balancing the piano across registers

[All studies](../) · [Piano overview](../../../)

Compare the measured loudness, harmonics and decay of notes from the lowest to the highest key.

## Experiment log in Japanese

### 音域をまたいで聴くグランドピアノの整音

2026年12月29日 JST ｜ I-034 ｜ [計画](PLAN.md) ｜ [全90件の索引](index.csv) ｜ [鍵ごとの誤差](keys.csv) ｜ [音域と強さ別の集計](summary.csv)

1500は試奏用の候補。標準は1400。強く弾いた低音のミが前後の音に埋もれないか、弱い高音の芯が消えた後に硬い音だけが残らないかを確かめる。採用の判断には実際に弾いた人の評価が必要。

## 試奏室での聴き方（所有者限定）

1. [C7の弱打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1500&note=96&strike=soft)や[C7・E7・G7の和音](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1500)で「1400と1500を聴き比べる」を押す。音量合わせを有効にし、順番が表示される前に、どちらの音が自然にほどけたか、または区別できなかったかを記録する。マイク、姿勢、ペダルは固定する。
2. [両端の8鍵・1500](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1500&song=extremes)と[同じ打鍵・1400](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400&song=extremes)を同じ再生音量で聴く。A0、D♯1、E1、F1、D6、C7、G7、C8を強さ38、76、115で繰り返す。打鍵から約1秒の残り方に注目する。
3. [半音階・1500](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1500&song=scale88)と[半音階・1400](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1400&song=scale88)は全鍵を強さ76で鳴らす。鍵間の段差を調べるときは個々の音量を揃えない。

## 1411〜1498　88鍵の比較

1件は1鍵。各鍵を3強度、左右2本の近接マイクで測定した。48 kHz、連弾の人体条件。基準の[1400](../material/all.csv)、[初案](trial.csv)、[修正後の1500](all.csv)で各528行。[録音から得た数値](../reduction/ref.csv)はUniversity of IowaのSteinway Bの単音に由来する（[出典](../realtime/REFERENCE.md)）。録音のpp、mf、ffに対応させた速度は仮定。調整と評価に同じ個体を使った。

[実験801](../reduction/BALANCE.md)以降の欠測と保留9条件は録音との比較から除外した。A0は3強度とも合成と試奏のみ。代表マイクはMIDI 60未満が左、60以上が右。符号付き誤差は合成から録音を引いた値で、図はその絶対値の平均。条件数は鍵数と強度の組み合わせを表す。

![録音との差を音域別に示す。棒が短いほど平均絶対誤差が小さい](comparison.svg)

- 音量は発音後20〜180 msの実効値。各強度で合成と録音の差の[中央値](offsets.csv)を差し引いた。絶対音圧や強弱間の幅は評価できない。
- 倍音帯域比はMIDI 45未満では基準周波数の4.5倍以上と1.5〜4.5倍の比、それ以上の鍵では1.5倍以上と基音付近の比。上端は20 kHz。[従来の解析](../reduction/measure.py)を固定した。
- 打音は0〜20 ms、余韻は880〜1040 msの実効値を同じ鍵の20〜180 msに対して測った。単一の窓だけで減衰曲線全体や聴感を決められない。

### 何を変えたか

[整音の実装](../../../physics/src/live/scale_voice.rs)は既存の振動・放射経路を使う。音域の境界で傾きが急変しないよう、隣り合う設定値を滑らかにつないだ。係数は初期化と打鍵強度の変更時に計算する。

- 低域では巻線の直接放射を周囲の鍵と合わせた。E1の強打で残す割合は1410の50%から60%へ変更した。D♯1は50%、F1は67%。[50〜800 msのE1と隣の2鍵の平均との差](neighbors.csv)は1400で−0.331 dB、1410で−3.431 dB、1500で+0.052 dB。近くの音も下がっている。A0〜B1の37条件で倍音の誤差は3.17→2.65 dB、最初の20 msの誤差は1.77→1.85 dB。
- 中域では音の出だしとその後の放射量、第2部分音と高次成分の比、弦の損失を調整。F3〜E5の音量誤差は8.08→5.10 dB。全域の[隣接鍵の音量差](steps.csv)の絶対値平均は1.12→1.20 dB。左右が切り替わる箇所を除いた258組の最大は弱打のF♯4→G4で5.31→5.65 dB。同じ録音の差は8.76 dBあり、段差を残す方が好ましいとは限らない。
- 高域では基音の減衰を弱打中心に遅くした。初案では最高域の初期放射を抑えすぎたため、差し引く係数の上限を1.14から0.48に戻し、一部の第2部分音を強度別に調整。A6〜C8の打音の誤差は1400、初案、1500の順に2.05、2.51、2.17 dB。弱打16鍵の余韻は全鍵で誤差が縮んだが、倍音帯域比は12鍵で悪化した。
- F5以上で[推定雑音床](../soft/floor.csv)から10 dB以上離れた条件を[別集計](floor.csv)した。出だしの上側帯域 u20 で選んだ65条件の倍音の誤差は2.66→2.53 dB。880 msの基音 f880 で選んだ79条件の余韻は4.23→3.76 dB。後者は全帯域の信号対雑音比を保証しない。

## 1499〜1500　計算量と試奏室

[連打の試験](timing.csv)では同じ1500の音で、寄与がゼロの項だけを省いた。10組の全出力が一致。平均時間の中央値は短くなったが時間超過も残る。[前案の棄却と測り方](../../../../../docs/PERFORMANCE.md)を参照。[6周波数の演奏時計](clock.csv)と[25条件の発音と強制消音](perform.csv)も確認した。後者の番号は再利用した試験パターンを示す。

[試奏室の比較](room.csv)は仮想環境で1400と1500を同じ収音条件に設定。4単音と1和音で両方が有限、非無音で互いに異なることを検査した。半音階は2,612,160フレーム、両端の8鍵は2,009,280フレームを両モデルで末尾まで生成。人の聴感、実端末の出力不足、別個体への適用は未確認。

## 再集計

instruments/piano から、保存した数値とPython標準ライブラリだけで表と図を作れる。

```sh
d=live-wasm/study/scale1500
python3 "$d/report.py"
python3 "$d/chart.py"
```

再測定には[Wasmのビルド](../../README.md)、Node.js、NumPy、SciPy、試奏室側の収音スクリプトが必要。次はデータを上書きせずに実行する例。before は同じ1500の flight.rs だけを4154ddcに戻したビルド。測定時には音声ファイルを作らない。

```sh
python3 "$d/all.py" "$wasm" "$CAPSULE" > /tmp/scale1500.csv
python3 "$d/neighbors.py" "$wasm" "$CAPSULE" > /tmp/scale1500-e1.csv
node "$d/timing.cjs" "$before" "$wasm"
```

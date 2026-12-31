# Grand　接触力から音圧までの検算

[実験記録](../../nocturne-response/RESEARCH-13.md) ／ [単音の誤差](scores.csv) ／ [連打の誤差](repeat-errors.csv) ／ [連打の条件別内訳](repeat-summary.csv)

## 公開した数表の検算

grand-experiment に移動して `python path_verify.py`。Python 3.12以降、標準ライブラリのみ。assertを無効にしない。前回の108行、条件数、数値の有限性、集計値、力を再入力したときの一致、固有値問題と放射の誤差を検査する。聴感の判定は含まない。

## 再計算

Rust 2024、Python 3.13、NumPy、SciPy。下記はシェル例。Windowsでは実行名に .exe を付ける。new は未使用の作業ツリー外のディレクトリ。OpenBLASのスレッドを1に制限。研究用のオフラインビルド。

~~~sh
rustc --edition 2024 --cfg fine --cfg pair -O --test main.rs -o grand-test
./grand-test
rustc --edition 2024 --cfg fine --cfg pair -O -C target-cpu=native main.rs -o grand
OPENBLAS_NUM_THREADS=1 python -B path_suite.py ./grand ../new
python path_verify.py ../new
~~~

[一括手順](../path_suite.py)は今回分けて走らせた各処理をまとめたもの。Grandを再計算し、Pianoteqは既存の集計前の各打の数値を参照する。数表を新規集計する場合は未集計フォルダに対して `python path_verify.py ../new --write`。既存集計表は上書きしない。CPUや数値ライブラリの違いで丸め差が出る。matrix の固有ベクトルは符号が変わり得る。個別再計算では環境変数 GRAND_BASIS に path_basis.py の生成先を指定する。

### 比較音源を再測定する場合

Windows、ライセンス済みPianoteq 9 PRO VST3、Python 3.12、DawDreamer、NumPy、mido。環境変数 PIANOTEQ_VST3 にVST3の場所、GRAND_DATA にローカルの新しい保存先を指定。今回は前回の本体および設定のハッシュと照合した。公開コードはバッチ内の設定一致を確認する。MIDI、音声、設定と照合用の情報は手元に留める。

1. `python path_capture.py` で初期15鍵。別の GRAND_DATA に切り替えて `python path_capture.py --extra` で追加14鍵。各保存先の ref が A と B。
2. SciPy 環境で `python path_study.py Pt pt.csv A`、`python path_study.py Pt extra-pt.csv B --extra`。保存先は未使用のパスを指定する。
3. 連打は[前回の検査](../release_tables/)の ref と[単音対照](../impact_study/)に用いた ref を順に C、D とする。`python path_repeat.py ./grand C D compare.csv Pt Full Inset Angle BR_Angle`。過去収録の再現には同じ条件のローカル原本が必要。新規収録に置き換えた場合は旧表との一致検査と区別する。

## 単位と対応

- [条件一覧](../path_study.py)。key は MIDI 鍵番号、velocity は打鍵速度、start と end は Note On からの ms。scores だけは velocity=0 が3速度の合算。fit は最初の8鍵、other は7鍵、initial は両者、fresh は後から追加した14鍵、all は29鍵。Mean は各条件の Grand − Pt の平均、MAE は絶対差の平均、Change は Full に対する MAE の増減。窓長が揃う組だけ比較する。
- [base](base.csv) の strike は打弦点速度3本のパワー平均、arrival は中央弦の入射速度、active は打鍵弦の到来波に対応する合力、sympathetic は受動弦からの入力、bridge は駒の法線反力総和、speed は接合部速度、board はすべりを除いた第1弦側の板速度、rotation は回転ポート速度。normal、roll、bed、direct は法線、回転、機構から板、直接機構の各音圧。panel は直接機構以外、wires は法線と回転、total は全経路。波形を加算してから測る。異なる物理量の level を相互に差し引かない。
- *-hits は接触力のピーク N、力積 mN s、重心と非ゼロ合計時間 ms、弦にした仕事 mJ、F2〜7 は基音に対する比 dB。[node](node.csv) の r2〜12 も基音比。pulse は最初の12 msの矩形窓で公称周波数に直接投影。他の段は帯域積分。その他の表の H1〜7、upper、air はその窓の総エネルギーに対する dB、centroid は Hz。
- [cross](cross.csv) は力履歴 Via 放射設定、[images](images.csv) は反射の複素和、[modes](modes.csv) はモード間干渉。firstShare は各モードの左右複素振幅の二乗和を分母とする最大成分の比。coherence_dB は複素和の二乗ノルムと各二乗ノルム和の比。相関係数とは異なる。
- [return](return.csv) は復帰の介入。F3phase は打鍵時刻基準のラジアン。 [force](force.csv) と [share](share.csv) は外力で駆動する診断。接触力の履歴は保存しない。repeat-summary の Late は第4〜9打の平均、Change はその平均と初打との差、SD は後半の母標準偏差、BandChange は帯域比と全体レベルの変化量の和。repeat-errors は全6条件×6打の集計。linear は単音を時刻だけずらして重ねた対照で、Ptでは空ペダルの出力を1回だけ加える。

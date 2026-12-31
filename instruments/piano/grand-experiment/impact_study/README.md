# Grand Impact　EXP-PNO-1863〜1870の再現

[結果と判断](../../nocturne-response/RESEARCH-11.md) ｜ [集計](tables/Errors.csv)。オフライン専用。音声を含まない。Pythonは最適化フラグを付けず検査用assertを有効にする。

## 音源なしの検算

grand-experiment を作業ディレクトリにする。Python 3.12以降の標準ライブラリのみ。

~~~sh
python impact_study/verify.py
~~~

左右音圧の比と相関から区間比と干渉量を再計算し、接触力から求めた3本の仕事の合計とハンマーの積算値、48 kHzの短縮計算と全長計算を比較する。標準出力は Errors.csv に対応。角度誤差は±180°に折り返す。第一引数に表のディレクトリを指定可能。

## 再計算

Rust 2024、NumPy、SciPyを使用。以下はシェル例。Windowsでは出力を grand.exe などにし、実行パスを合わせる。未使用の保存先を指定する。観測圧は seat、17入力と直接圧、板の128分割設定。個別の生データは一時ディレクトリで処理する。

~~~sh
rustc --edition 2024 --cfg fine --cfg pair -O --test main.rs -o test-grand
./test-grand
rustc --edition 2024 --cfg fine --cfg pair -O -C target-cpu=native main.rs -o grand
python impact_study.py ./grand - new
python impact.py ./grand new/Fork.csv new/Shift.csv
python impact_work.py ./grand new/Work.csv
python impact_rates.py ./grand new/Rates.csv
~~~

第2引数のハイフンはGrand単独の実行。比較対象を含める場合は下記収録後、そのrefディレクトリの絶対パスに置き換える。処理は最大5並列。短縮時は第3打後115 msまで。接触の開始はMIDI後の最初の正の力の標本。発射から25 msの機械仕事を照合する。Rustのforces出力は時刻→弦→力N、入射速度m/s、Z kg/sの順で倍精度リトルエンディアン。対応する実験は全て3弦。

## 比較対象を手元で再収録する場合

Windowsで導入済みのPianoteq 9 PRO VST3、Python 3.12、DawDreamer、mido、NumPyを使用。環境変数 PIANOTEQ_VST3 にライセンス済みVST3のパス、GRAND_DATA にリポジトリ外の新規保存先を設定。既存の motion_study/ref/host.py を読み込み、独立したインスタンスのFXをオフにする。設定が違えば値の一致は保証できない。実験時は旧収録と設定・音源のハッシュを手元で照合した。公開版の収録スクリプトは全件を再生成し、同一実行内の設定の一致を確認する。公開用に整理した収録スクリプトによる全件の再収録は未実施。

~~~sh
python impact_study/ref/capture.py
python impact_study/ref/verify3.py
python impact_study/ref/decay3.py
python impact_study/ref/phase12.py
~~~

48 kHzステレオ、4秒、CC64=127を開始時に送信し3220 msで解除。150 msから速度76、120 ms保持、離鍵速度64。比較用にペダル単独、1打、2打、9打、時刻を合わせた単打を収録。新しい環境で旧4組の照合に失敗した場合は差を調査し、基準表を上書きしない。比較対象を含む再計算で new に8つの検証表もコピーした後、python impact_study/verify.py new で検算できる。

## 表の読み方

- [Capture](tables/Capture.csv) は当時の台帳から設定やハッシュを除いたもの。grand11 は再利用、grand12 は新規。第2打の時刻対照用に別途読み込んだ8本は含めない。
- [Fork](tables/Fork.csv) は4組×8条件。Stop は両偏振の進行波状態を消す。受動弦や損失制御の履歴は残す。Board は板のモードと過去の畳み込み入力を消すので直前窓の onset は比較対象外。Felt は残存圧痕だけを消す。No2/No3 は発射時点で支持部の位置と速度だけを消す。[Shift](tables/Shift.csv) は第2打の仮想変位。いずれも原因調査専用。
- [Pilot](tables/Pilot.csv) は11条件。Full は1860。Old は第2打だけ支持部を初期化。Fixed、Low、Height、HeightHalf は発射位置への倍率0、0.23、−1、−0.5。Back は捕捉時の速度インパルスを反転、BackHalf はさらに位置倍率0.5。Slow、Med、Fast は離鍵時に反発速度の絶対値の−2.8%を与え、2、3.5、5 Hz相当の臨界減衰で復帰。Brake は Back の発射直後に支持部の変位・速度を25%残す。全て研究用の推定値。
- [Long](tables/Long.csv)、[Brake](tables/Brake.csv)、[Extra](tables/Extra.csv) は同一条件のPt行を重複排除して145行。fit は鍵67、68の232〜234、250〜252 ms。test は既知の別7組。extra は鍵59、62、64、66、74の250、252 ms。delta は第3打あり対なし、y と r は残留と増分の初打比、cross は干渉成分、cor は正規化内積。onset は直前−38〜−8 msに対する直後35 msのレベル差。late_mean と late_std は4〜9打目の直後35 msの初打比平均と母標準偏差、late_min と late_rise は各打の onset の最小と平均。first と peak の絶対値はモデル間で未校正。
- early、late の angle2 は時間移動した単打に対する第2打増分の基音位相差、angle12 は初打に対する第2打増分。第2打後5 msと第3打時点から各35 ms。shift2 は対応する基音レベル差。phase12-* はペダル単独を引き、一部を同時刻単打で照合した別集計。residual-* は第1〜5部分音、third-* と windows-* は第3打と窓長の検査。差ゼロの対数は −inf になりうる。
- [Work](tables/Work.csv) は弦番号0〜2で分けた積算値。[Rates](tables/Rates.csv) は計算レートを変更し同じ観測レートで比較したもの。全表で時刻は明記がなければms、音圧比はdB、位相は度、仕事はmJ。h2time、h3time、contact1〜3、Workのfirstは標本番号。

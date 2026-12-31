# Grand　離鍵と復帰機構の検査手順

[実験別の結論](../../nocturne-response/RESEARCH-12.md) ／ [比較集計](scores.csv) ／ [部分音の検査](spectra.csv)

## 数表だけで検算

grand-experiment で以下を実行。Python 3.12以降。検査用assertを有効にする。結果は標準出力。音源、MIDI、NumPyは不要。

~~~sh
python release_verify.py
python release_verify.py --timbre
~~~

音圧差・相関の恒等式、条件数、比較対の事前一致、48 kHz全長と短縮計算、第3打仕事、旧形式と新形式の出力を照合。表の相互整合性を調べる検査であり、音の良さを判定しない。

## 再計算

Rust 2024、Python、NumPy、SciPyを使う。以下はシェル例。Windowsでは実行名を grand.exe などに変更する。計算中の音圧や波動の状態は一時ディレクトリで処理。new は新しい保存先とする。

~~~sh
rustc --edition 2024 --cfg fine --cfg pair --test -O main.rs -o checks
./checks
rustc --edition 2024 --cfg fine --cfg pair -O -C target-cpu=native main.rs -o grand
python release_matrix.py ./grand new
python release_rates.py ./grand new/rate.csv
python release_timbre.py ./grand - new/timbre.csv
python release_prior.py ./grand - new
~~~

上のハイフンはGrand単独の計算。比較対象を含める場合は timbre に今回の ref の絶対パス、prior に[前回収録](../impact_study/)の ref の絶対パスを代入する。研究用の seat 観測を使用。peak や first の絶対値は未校正で、正規化したDAWのdBFSに相当しない。値が1を超えても浮動小数点のまま計算。

## 比較対象を使うとき

Windows、ライセンス済みPianoteq 9 PRO VST3、Python 3.12、DawDreamer、mido、NumPy。環境変数 PIANOTEQ_VST3 にインストール先、GRAND_DATA に作業ツリー外の空の保存先を指定。以下で BASE は最初の GRAND_DATA の値を表す。新規収録は同じ設定の独立インスタンスを使う。既存スタンドアロンには触れない。

1. GRAND_DATA を BASE として python release_capture.py を実行。続いて BASE/extra に変更して python release_capture.py --challenge を実行。各 ref に生データとローカル照合用台帳ができる。実験時はVST3本体および設定のハッシュを前回と照合した。公開スクリプトは同一バッチ内の設定一致を検査する。
2. python release_qc.py BASE initial.csv で打鍵を省いた対照とのずれを調べる。MIDI第3打の10 ms前までの左右最大絶対差が1e−6以上の組は、そのまま集計に入れない。比較対象の出力スケールに対する検査閾値であり、聴覚閾値ではない。
3. 再収録が必要な組だけ、基本組は GRAND_DATA=BASE/rep1、追加組は BASE/repeatB とし、新しいプロセスで python release_repeat.py 鍵 間隔 初打保持 後続保持 CC64 を実行。追加組のみ末尾にベロシティも付ける。元ファイルを置き換えない。今回の rep2、rep3 は同じ検査を独立に反復したもの。
4. python release_qc.py BASE new/qc.csv と python release_matrix.py Pt new BASE を実行。python release_verify.py new で表を再集計。タイミングや初期状態に依存するため、新規収録で全値の一致は保証しない。

## 表と条件

- [pt](pt.csv)、[full](full.csv)、[pad](pad.csv)、[stable](stable.csv) は各44組。先頭150 ms、同一鍵9打、速度76、離鍵速度64。各打鍵の時刻を間隔 gap で固定し、第1打の保持 firstGate と第2〜9打の保持 gate を変更。ペダルは開始時に指定し3220 msで解除。時間はms。最小の解放時間8 msはMIDIイベントの差で、実鍵がその時間で戻ったという意味はない。
- [qc](qc.csv) は初回60対と再検査7対。[ptcheck](ptcheck.csv)、[challenge](challenge.csv)、[late](late.csv) は鍵60、66、67、68の追加16組。間隔・保持・CC64・速度を同時に変えて頑健性を調べた。単独要因の推定には使わない。Drive と Pivot90 は先行3モデルの結果を確認した後の追加検査。[prior](prior.csv) と [priorpt](priorpt.csv) は今回の組と重ならない既知の23組。
- [med](med.csv)、[pilot](pilot.csv)、[elastic](elastic.csv) は第3打+115 msまでの短縮比較。[lift](lift.csv) と [pedals](pedals.csv) はペダル0・64。[rebound](rebound.csv) と [bracket](bracket.csv) はペダル全開、保持120 msでの追加検査。[rate](rate.csv) は48、96、192 kHzで内部計算し48 kHzで観測。設定は [release_study.py](../release_study.py) に集約。
- 第3打後35 msの左右平均二乗をEとし、実連打x、2打で止めた同じ時刻の残留y、r=x−y。deltaは10 log10(E(x)/E(y))、crossは10 log10(E(x)/(E(y)+E(r)))、yとrの列は初打比。corは正規化内積。phiは初打から見たrの基音の相対位相（度）。rには相互作用も入る。onsetは第3打前38〜8 msに対する直後の変化。hit2/3は接触開始標本、mJ2/3は仕事、mm2/3は発射位置、speed2/3は発射速度m/s。
- 後半は第4〜9打直後80 msの初打比レベルの平均・母標準偏差・幅をlateMean、lateStd、lateSpanとした。similarityは各窓を単位ノルムにして隣接打の内積を平均。時間合わせや符号反転はしない。scoresのstdMean・simMeanは条件平均、末尾MAEは対応するPianoteqとの差の絶対値の平均。条件間で相殺される平均の近さだけでは判断しない。
- [timbre](timbre.csv) は別窓。各打後5〜80 ms、Hann窓、8192点FFT。H1〜3は公称倍音の周囲±max(30 Hz, 倍音周波数の1.5%)のエネルギーを全帯域に対するdBで示す。upperは3 kHz以上、centroidはHz。後半の各条件内で母標準偏差を求めてから6条件で平均。弦ごとの分離や単独打弦の推定はしていない。

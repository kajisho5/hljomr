# EXP-PNO-1853〜1862 ｜ Grand の測定と再現

[実験の経緯と採否](../../nocturne-response/RESEARCH-10.md) に対応するローカルの測定表と解析処理。作業用に分かれていた条件別の実行ファイルを [run.py](run.py) と [variants.py](variants.py) に統合した。公開対象は合成検査の数値とコード。実演、音声、試聴用データ、プラグイン本体、個人設定は含めない。

## 測定結果を読む

- [Third.csv](tables/Third.csv) と [Second.csv](tables/Second.csv) は再打鍵から35 msのエネルギー。3打目を加える効果は totalOverPrev、前2打の残りと増分との干渉は cross_dB。残留振動への影響も増分に含む。G4・233 msの totalOverPrev は1860で−1.91 dB、比較対象で+8.73 dB。
- [Gap.csv](tables/Gap.csv) と [Gap-Events.csv](tables/Gap-Events.csv) は間隔を1 msずつ変えたときの後半中央値と各打の値。rise は直後0〜35 ms対直前38〜8 ms。これは3打目を省いた対照とは別の量。初打の直前は無音になりうるため、初打の rise は評価に使わない。
- [Keys29.csv](tables/Keys29.csv) は29鍵×4条件。H1〜4は50〜150 msに対する2〜4秒の比、worst は第3部分音の最大600 ms落差、end はその終点。 [Repeats10.csv](tables/Repeats10.csv) は10条件×4音源。比較対象の単打加算に個別のMIDI時刻で録った単打を使用。 [Attacks.csv](tables/Attacks.csv) は9打ごとの変化。
- [Paths.csv](tables/Paths.csv) は放射と反力を交差させた測定。Mechanicalは力だけ609モード、Radiationは放射だけ609モード。H2〜7は先頭2秒の基音比。[Dense.csv](tables/Dense.csv) は探索時の別集計。こちらは小文字の h2〜7 が基音比。
- [Runs.csv](tables/Runs.csv) と [Hits.csv](tables/Hits.csv) は367ログを run 列で結合する数値表。2,551打の接触開始サンプル、最大力、接触時間、仕事を保存。energy_integral は出力圧の二乗時間積分で、弦の機械エネルギーではない。以前の試行から再利用した出力はこのログ件数に含まれない。
- [MotionChecks.csv](tables/MotionChecks.csv) は1859のレートと96連打検査。Checks.csv は調律幅1.18の別対照。sim_sec は並行ジョブがある状態での時間。検査用オフライン処理の値。
- train、held、unseen、one、six、rep、rept は探索時の集計。rep、rept の単打加算は単純な時間移動。pt-*、fit-*、control-*、partials-*、timing-* は比較対象の再打弦、利得と遅延の当てはめ、時刻対照と位相。qc、timed、gaps、two は収録の点検表から設定・音声・MIDIのハッシュを除いたもの。無音の残差は −inf になりうる。

Body = 1850、Motion = 1859、Full = 1860、Pt = Pianoteq 9 PRO FX off。鍵番号はMIDI、時間間隔は ms、レベル差は dB。全CSVは [tables](tables/) にある。

## 数値の検算

このディレクトリで Python 3 の標準ライブラリだけで実行できる。元波形の再生成は不要。ログの打数、増分と干渉の恒等式、間隔ごとの中央値、29鍵の平均絶対差を照合する。検査には assert を使うため Python の最適化は無効にする。

~~~sh
python validate.py
~~~

## Grand を再計算する

Rust 2024、Python 3.13、NumPy、SciPy で検証。下は PowerShell の例。新しい作業先を選び、既存の測定先を上書きしない。内部計算のためステレオ48 kHzの一時データをローカルに生成する。GRAND_DATA は必ずリポジトリ外を指定する。

~~~powershell
$env:GRAND_DATA = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $env:GRAND_DATA | Out-Null
$env:GRAND_EXE = Join-Path $env:GRAND_DATA 'grand.exe'
rustc --edition 2024 --cfg fine --cfg pair -C target-cpu=native -O ../main.rs -o $env:GRAND_EXE
python run.py third Body Full
~~~

third はG4・232/233/234 msとG♯4・251 msについて、Two 系列と R 系列を生成する。従来、別のソースコピーで打数だけを変更した試験を field.rs の Two232 などのイベント列として再現した。9打と同じペダル、収録時間、保持時間を使う。全測定は run.py all Body Motion Full を使用。hybrid.py で交差試験、verify.py で1859の負荷検査を行う。入力に対する登録済み条件は run.py --help を参照。実行時間とディスク使用量を抑えるには対象のグループだけを生成する。

## 比較対象がある場合

ローカルにインストール済みのVST3を使用。検査用イベントはコード内で生成する。収録は Python 3.12、DawDreamer、NumPy、mido。環境変数 PIANOTEQ_VST3 にインストール済みVST3の絶対パスを設定し、同じ GRAND_DATA で次を実行する。FX の番号は検査したバージョンに依存し、該当スイッチを確認できなければ停止する。個人設定を共有していないため別環境で同じ数値になる保証はない。

~~~sh
python ref/capture.py
python ref/exact.py
python ref/gap.py
python ref/two.py
python ref/notes.py
python ref/control.py
python ref/novelty.py
python ref/restrike.py
~~~

解析は Grand と対応する比較対象の両方を生成した後に実行する。third.py は third と ref/gap.py、ref/two.py のみで足りる。全体の summary.py は all、hybrid.py、比較対象一式を先に実行する。再集計は GRAND_DATA/results に出力し、公開済みの表を上書きしない。

~~~sh
python third.py
python phase.py
python gap.py
python attack.py
python diag.py
python summary.py
~~~

freq.py、atk.py、peaks.py は探索用の周波数・立ち上がり・ピーク表示。plot.py は Windows の游ゴシックと Matplotlib を使う。過去の実行秒数や機種依存の設定を再現する検査ではない。

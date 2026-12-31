# EXP-PNO-1805〜07　再打鍵を分解する

[事前判定と再設計](PLAN.md)に従い、親履歴44a55e4の物理コアの読み取り用コピーに計測器を追加。プラグイン、過去の基準ファイル、ホスト設定は変更しない。研究用のスカラー処理限定。高速同時打鍵の経路は対象外。以下はリポジトリ内のこのディレクトリからの例。Rust stable、Python 3.12、NumPy、Windows検証時はstable-x86_64-pc-windows-gnuを使用する。出力ディレクトリは既存のCSVと重ならない名前を選ぶ。

~~~text
python -B build.py PATH_TO_R4_PHYSICS NEW_SCRATCH
python -B run.py NEW_SCRATCH/target/release/examples/action6.exe NEW_OUT paths
python -B run.py NEW_SCRATCH/target/release/examples/action6.exe NEW_OUT cuts
python -B run.py NEW_SCRATCH/target/release/examples/action6.exe NEW_OUT touch
python -B run.py NEW_SCRATCH/target/release/examples/action6.exe NEW_OUT seq
python -B run.py NEW_SCRATCH/target/release/examples/action6.exe NEW_OUT revisit
python -B verify.py NEW_OUT
~~~

pathsの末尾に任意のローカル比較先を指定すると、Live-68.npyとLive-71.npyを読み、初打3秒を比較する。入力は48 kHzステレオのfloat32、先頭の遅延576標本のみ取り除いた配列で、初打が7200標本。比較先がなければNA。revisitはtouchの後に実行。入力命令のSHA-256はInput-*.csv。初回4バッチ後に追加した1807bの条件分岐で再ビルドすると実行ファイルのハッシュは変わる。mask 15の再計測では全156条件でピーク力が初回と同一であることを検査する。

## 計算範囲

- Stage、Pair、Timber、Field、History Live相当。履歴の下位4ビットは既存定義。Pianoのプロファイル1761、アクション0.25、Direct、Drive 0。48000 Hz、打弦内部192000 Hz。初打は150 ms。各比較窓はMIDI命令から576標本後を0とし、実際の接触開始を動かして整列しない。
- 1805のSnapshotsは打鍵命令起点で抜粋。Fbridgeは対象鍵の反力、Xbridgeは位置、Vbridgeはその後退差分。P0〜8は往復連成する板速度、B0〜9は別の正規化された追加放射。panelとcaseは対応する増分出力、directは補助4モードの加算前。low、high、boardは最後の放射3系統。駒の位置・力はフレーム冒頭、弦・板は更新後、接触はそのフレームの最終サブステップ。接触外のセンサー最後値を新たな仕事として数えない。
- モードはH1のa/bと第三弦、H2のa/b、H3とH4の副偏振、H5以上の共通座標。第三弦のH1は遅延された力積入力で、ハンマーに直接反力を返す独立の接触面を持たない。第三弦の接触力、縦振動、個々のH3以上の細分は未同定。Dispersionは駒の負荷を除いた単弦中心のモデル固有値14点から、(f_n/n)²をn²に切片付き回帰。切片の平方根と傾き/切片をf_starとBにする。調律のずれはf1_modelとA440平均律との差、H1a〜cは自由振動のばね係数からの換算。実測ではない。
- SpectraはHann窓の片側パワー、平均律の整数倍±min(0.4 f0,11+0.075 f0) Hz、窓二乗和で補正。Stage / Playerは左右電力合算、monoは平均。sum_modalは主バンクH1a〜H6速度の電力和で全弦の総エネルギーではない。単位は当該モデル単位の二乗を基準としたdBで、異種行の絶対値を直接比較しない。35 ms窓は過渡の参考。ゼロはNA。後期の微小な内部量はモデルの数値で、別音源との有効性判定や聴感を表さない。dragは対象の主バンクの内部損失、loadは対象の主弦と駒の双方向係数およびその静的補正のみ変更。80/120はパーセント。Playerは同じ放射を既存の4タップで読み、Stageからの浮動小数点丸め差を含む。
- 1806は対象直前の状態を複製し、同じ操作で対象ありとなしを再生。前打のない対照でもペダルを同じだけ動かす。Residualのresid_dBは両方−先行−対象＋無打鍵の電力を、対象−無打鍵の電力で割った比。effect_dBは状態消去後とbaseの残差の差を同じ分母で評価。liftは打弦なしにダンパーだけを開く。limit=1は四列の各出力を±0.95で制限した後。-infは差ゼロ。Contactsの末尾7列は消去前後の差。state5と同じ局所差分法で、第四副振動は主弦と等質量と仮定。caseとcourseは単位質量の代理量。圧縮、支持位置、時刻履歴の消去エネルギーは定義なし。局所量の0は全物理系の消去エネルギーがゼロという意味を持たない。
- 1807のmask 15はR4、31は旧発射補正、30は旧圧縮のみ、14は旧両方。47は左右二面、79は連続復帰、111は併用。175は二面の差動変位とその随伴力を0.3倍にした案。207は接触探索を2 ms前倒しした復帰案。全案で元の有限幅のモード投影を用いる。二面では左右の正圧縮を2.45乗して平均し、等価な一面圧縮を求める。履歴と除荷ヒステリシスは共通、左右への分配は各面の2.45乗に比例。双方の面の仕事を別積分し、次打の圧縮更新には共通座標の仕事を用いる。従って二面の仕事和と履歴仕事は一致を保証せず、総エネルギーの合格判定には使えない。R4のA/B分配は平均力を二等分した診断量。
- 復帰案は前打離脱後の位置と速度からチェック、レバー、ジャックの回復を計算。駆動10 msを位置・速度連続の三次曲線、残り2 msを重力下の自由飛行で近似。鍵盤軌道、ばね定数、時定数、復帰端43 mm、チェック12 mm、レバー9 mmはA。MIDIから観測不能。戻りは最大250 ms分の数値積分、長い休止で静止近似。移植用の性能保証なし。
- start_sは576標本後から最初の正の力まで。0は開始時にすでに圧縮がある場合も含むためgap0_mと照合。hitsとtouchesは再接触を含む回数、timeは正の力の合計秒数。workは正圧縮の増分への台形積分、loadはその正の部分。Approachはサブステップ末の抜粋、0.25標本単位の最大値判定はRust側。Sequencesの1〜8群はstrike5/gap.pyと同じ順の連続した履歴、9〜15群は新規開始。Seventhとともにinterval_samplesは次打まで。強弱のカラムはMIDI速度。Summaryの集計単位は記録行で、独立試行とみなした信頼区間は作らない。

## 追加検証

- 1807cは207の探索開始に伴って早まった打切りだけを絶対時刻で揃える実験。revisitのあと、別の作業先でR4を使う。
- 1807dは独立したDuplex対応の実験。ここだけビット16の意味が変わり、15がR4、175が左右二面の縮約、31がDuplex、191が併用。対象のlive.rsは改行正規化後SHA-256 fd5f3d7d889f10906f5dc3a90a703d1c82537f7422698156bd5bdcbba437ced0。階乗試験ではA−B形式ラベルの前者を後者と比較する。交互作用は(191−31)−(175−15)の波形電力を15の電力で割る。比較音はテスト打鍵だけ、4秒、48 kHzステレオ16ビット。匿名順序とAI用16 kHzモノ版は別の私的ディレクトリだけに保存。波形に乱数は使わない。

~~~text
python -B build.py PATH_TO_R4_PHYSICS NEW_EXTENDED --extended
python -B run.py NEW_EXTENDED/target/release/examples/action6.exe NEW_OUT retire
python -B build.py PATH_TO_DUPLEX_PHYSICS NEW_DUPLEX --duplex
python -B factorial.py NEW_DUPLEX/target/release/examples/action6.exe NEW_BLIND PRIVATE_SCRATCH
~~~

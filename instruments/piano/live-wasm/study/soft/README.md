# Soft strikes and bright overtones

[All studies](../) · [Piano overview](../../../)

These tests investigate why a quiet high note can still have a metallic edge.

## Experiment log in Japanese

### 実験1001〜1100　弱打の余韻と高域の金属感

[100件の索引](index.csv) · [88鍵の比較](keys.csv) · [余韻と高域の集計](metrics.csv) · [全音域の集計](summary.csv) · [計画](PLAN.md)

## 聴き比べ

アクセス制限付きの試奏室で「1000と1100を聴き比べる」を押す。最初は音量合わせを有効にして、順序を伏せた2音を聴く。再生後にモデル名を表示する。マイクと奏者、ペダルをそろえ、音量自体を確認するときは音量合わせを外す。

- [G6・強さ38](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1100)　1秒を過ぎた後の余韻に注目する。隣のG♯6でも試す。
- [D6・強さ115](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1100&strike=bright)　出だしの鋭さと、その後に細い音が残るかを比べる。F♯5でも試す。
- [88鍵の同時連打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1100&listen=duet&live=burst)　連弾の条件で「88鍵連打」を押す。

## 1001〜1032　32鍵のどこで響きが変わるか

アイオワ大学の[単音録音の選定基準](../reduction/BALANCE.md)を引き継いだ。F5〜C8の各鍵を1実験とし、強さ38・76・115の有効な95条件を評価。合成は48 kHz、A4 440 Hz、20 ℃、湿度50%、連弾、弦の中心から20.32 cm上の右マイク。演奏時には録音を使わない。調整と評価に同じ録音を使用した。

[録音](ref.csv)、[1000](before.csv)、[1100](after.csv)の列名の末尾は打鍵からの経過ms。窓は160 ms、Hann窓で電力を計算した。

- f は基音周波数の0.96〜1.06倍の帯域のレベル。各打鍵の20〜180 msを基準に19区間を追う。最後は2200〜2360 ms。一部の窓は重なる。
- u は基音周波数の1.5倍以上、h は2.5倍以上から20 kHzまでを同じ時間窓の基音帯域に対するdBで表した。h は第3部分音以上のほかに機構音や雑音も含む。金属感の手がかりとして用いた。聴感の点数ではない。
- [背景との差](floor.csv)は発音20 ms前までの80 ms窓を最大4個使い、帯域ごとの電力の中央値を取った。発音後は同じ80 ms窓2個の平均と比較した。前置きが短い音は空欄。10 dB以上の対照集計では空欄を除く。最高域の弱打で背景との差が小さい場合は減衰の根拠にしなかった。

[駒の外側の短い弦](BOUNDARIES.md)も4鍵×3強度で切り分けた。

## 1033〜1056　弱打で残る複弦

[8鍵の損失の試験](loss.csv)は最初の2本の基音損失 a を6段階、3本目の損失 b を4段階。G6で19区間の誤差だけを最小にする組み合わせは1.25倍と1.5倍だったが、約1秒の時点で録音より約3 dB小さくなる。最終的には最初の2本を維持して3本目を1.5倍にした。弱打と中打の間は滑らかに切り替え、同じ鍵を繰り返し弾いても係数が累積しないよう元の値から設定する。

## 1057〜1080　高い成分の発生と減衰

8鍵ずつの4音域で6条件ずつ。対象の12鍵は[読み出し](color.csv)で弱・強を測った。a は第2部分音、b は第3部分音以上の直接放射の倍率。高域では後者の経路が既にゼロで、b だけを下げても変化しなかった。

追加対照は6鍵の中・強打。[打弦位置での結合](felt.csv)を弱めると、F♯5の強打などで高い成分の比率が逆に上がった。[弦の損失](filter.csv)を変える試験では a を第2部分音の読み出し、b を第3部分音以上の損失に使った。[初案](uniform.csv)で上の部分音をまとめて減衰させると、一部で200 ms後の成分が消えすぎた。[第3部分音の損失を0.75倍にする対照](split.csv)を経て、鍵ごとに第3部分音の減衰を分けた。[実装](../../../physics/src/live/soft.rs)では設定時と強さの変更時に係数を更新する。これらの倍率は単一個体を参考にした仮説で、測定された材料定数ではない。

|録音との平均絶対誤差|1000|1100|
|---|---:|---:|
|弱打の基音、32鍵×19区間|8.33 dB|7.74 dB|
|同じ測定のうち背景と10 dB以上離れた386区間|6.16 dB|5.43 dB|
|弱いG6の基音、全19区間|4.73 dB|3.47 dB|
|同じG6のうち1秒以降の11区間|5.07 dB|2.84 dB|
|弱いG♯6の基音、全19区間|4.41 dB|4.33 dB|
|F5〜F♯6、h、20〜180 ms|7.59 dB|5.86 dB|
|F5〜F♯6、h、200〜360 ms|8.90 dB|9.20 dB|

最後の行は初案の11.67 dBから改善したが、1000には及ばない。弱いG6も880〜1040 msだけで見ると録音−12.45 dB、1000は−12.89 dB、1100は−13.94 dBである。1点だけを合わせず、後半を含む曲線を優先した。

## 1081〜1100　処理負荷と試奏室

- [1081〜1090](timing.csv)　打鍵直後の処理を10組比較。[25条件の追試](speed.csv)は726〜750の打鍵条件を再利用した。ピーク指標が2.16→2.05 ms。期限超過は10組で増加、25条件では減少。[最適化の内容と時間の定義](../../../../../docs/PERFORMANCE.md)を参照。
- [1091〜1096](clock.csv)　6周波数で再生時の出力と逐次計算が一致。1000は旧ビルドとも照合。[25演奏](perform.csv)では751〜775と同じ鍵とペダルを使い、23標本と128標本の分割一致と全消音を確認。
- [1097](burst.csv)　連弾時の2本・4本のマイクで各23,760打を仮想出力へ送った。[別の集計処理と並行した試験](contended.csv)では、4本で約36秒の音を出すのに64.66秒を要した。補間や無音がゼロでも、実時間を守れるとは限らない。
- [1098](midi.csv)　試験用MIDIの23,760音を72区間で終端まで再生。停止、再開、シーク、モデル変更も検査。
- [1099](all.csv)　88鍵×3強度×左右。強弱の音量順を全鍵で維持。従来の[全鍵測定](../decay/README.md)と同じ方法で255条件を比較。MIDI 60未満は左、ほかは右。高域95条件の倍音比誤差は5.90→5.20 dB。入力は単音でも共通の響板を通り、MIDI 76以下の5指標も最大0.344 dB変化した。
- [1100](room.csv)　A/B、手弾き、完全消音、標準・個別設定の初期化16条件。試奏室の検査はjsdomとNodeの仮想音声出力で実施。プレビュー中継の時間切れにより実ブラウザは未検証。実機と聴感の評価も残る。

## 再現手順

instruments/piano から実行する。集計にはPython 3のみが必要。再測定にはNumPy、SciPy、FFmpeg、Node、単音録音のディレクトリ LIB と別管理の試奏室 tests/capsule.cjs の絶対パス CAPSULE を使う。[通常ビルド](../../README.md)を WASM、同じ手順に --features decay-probe を追加したものを PROBE、4961df3のビルドを OLD とする。計時比較の REF は1100のソースのうち physics/src/live/treble.rs と live-wasm/src/clock.rs だけを4961df3時点に戻して別の作業ツリーでビルドする。試作の uniform.csv と split.csv は選定の経過を示す記録。

```sh
t=live-wasm/study/soft
python "$t/report.py"
python "$t/listen.py" ref "$LIB" - > "$t/ref.csv"
python "$t/floor.py" "$LIB" > "$t/floor.csv"
python "$t/listen.py" 1000 "$OLD" "$CAPSULE" > "$t/before.csv"
for mode in loss color felt filter; do
  python "$t/listen.py" "$mode" "$PROBE" "$CAPSULE" > "$t/$mode.csv"
done
python "$t/listen.py" 1100 "$WASM" "$CAPSULE" > "$t/after.csv"
python "$t/listen.py" duplex "$WASM" "$CAPSULE" > "$t/duplex.csv"
python "$t/all.py" "$WASM" "$CAPSULE" > "$t/all.csv"
node "$t/timing.cjs" "$REF" "$WASM"
node live-wasm/study/deadline/clock.cjs "$WASM" "$OLD" --1100
node live-wasm/study/reduction/perform.cjs "$WASM" "$REF" --1100
```

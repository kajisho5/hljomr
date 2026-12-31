# 楽器共通のマイク処理

[マイクの計算とWeb Audioの直接音処理](microphones.js)をここで管理する。試奏室はこのファイルを同じ内容で配布する。音声・画面・楽器別の配置は含まない。ピアノでは高音弦側と低音弦側の2点を評価し、蓋・響板下面による補正をしてから直接音を混ぜる。別の例として [スネア上下の配置](snare.js) を用意した。数値は試作用で、実機の測定や録音を再現するものではない。

## 他の楽器から使う

通常の script で microphones.js、snare.js の順に読み込む。次の例では ac が AudioContext、source が楽器のモノラル出力。出力先には楽器別のミキサーも使える。

```js
const rack = Microphones.createRack(ac, source, ac.destination);
const pair = snarePair(Microphones);
rack.apply(pair);                    // 上12 cm、下16 cm
rack.apply([{...pair[1], pan: 0}]);  // 下だけを中央で聴く
rack.apply(pair, false);             // 直接音をミュート
rack.dispose();                      // この経路だけを切断
```

- 座標はメートルで x が右、z が奥、h が上。方位 yaw は奥が0°、右が90°。仰角 pitch は水平が0°、上が90°、下が270°。軸周りの roll を含め、角度は度数法。既定の指向性は軸対称。
- `capsule(pose, profile)` に位置・角度を渡す。標準の pose.model は cardioid、omni、figure8、wide、narrow。独自機種は第2引数に `{name, response(cosine, pose, point), bass, high}` を渡す。response は正面を1とした符号付き感度。双指向性の背面は反転する。bass と high は低域・高域のシェルフの補正値（dB）。
- `capsule(...).pickup(point)` は距離 distance、到達時間 delay（秒、音速343 m/s）、指向性 response、近接時の発散を抑えた amplitude（感度を距離＋0.24 mで割った値）を返す。音源点の配置、複数点の合成や遮蔽は楽器側で決める。
- `rack.apply(channels)` に各チャンネルの delay（0〜1秒）、direct（符号付き線形ゲイン）、pan（−1〜1）、bass と brightness（330 Hzと1.8 kHzのシェルフ補正、dB）を渡す。合計レベルと残響は呼び出し側で管理する。初回と本数の増加時だけ必要な経路を作り、減らした分は消音して再利用する。操作時に呼び、サンプルごとには呼ばない。試奏室のスタンド4本という上限は画面側で決める。

## 距離・向きによる音色

広角 wide とスーパー narrow は一次指向性 `1 − g + g cos θ` で、g は0.25と0.65。背面の感度はそれぞれ+0.5と−0.3。試作の低域補正は `10 log10(1 + (g cos θ × 343 / (2π × 330 × 距離))²)` dBを上限6 dB、距離下限3 cmに制限。高域補正は正面で0、背面で−3または−6 dBになるよう余弦で補間する。音源の位置を変更したときに計算する。実際の位相応答や周波数ごとの指向性までは再現しない。

`pickup(point)` の bass、high は点ごとの加算量（dB）。従来の3種類は両方0。独自の特性には `tone(cosine, distance)` で同じ2値を返す関数も指定できる。1点の場合は rack に渡す bass を `mic.bass + p.bass`、brightness を `mic.high + p.high` とする（mic は capsule の戻り値、p は pickup の戻り値）。ピアノでは放射点ごとの補正量を振幅の絶対値で重み付けし、1本につき既存の2つのフィルターを共用する。

[権利確認の範囲と未確認事項](RIGHTS.md)

## 検査

リポジトリ直下で `node --test shared/microphones/microphones.test.js` を実行する。追加パッケージは不要。向き・極性・独自特性・スネアの上下・6経路までの増減・他経路の保護を確認する。接続検査には模擬ノードを使う。実際のWeb Audio出力の確認は別途行う。

## EXP-MIC-01　スタンドごとの音色

`rack.apply()` に渡す各チャンネルの `voicing` で切り替える。指向性、距離、角度、極性、遅延と独立している。例はスネアの上をムービングコイル、下をリボンにする場合。

```js
rack.apply([{ ...pair[0], voicing: "dynamic" }, { ...pair[1], voicing: "ribbon" }]);
```

|voicing|想定|330 Hz低域 dB|1.8 kHz高域 dB|ピーク Hz / Q / dB|
|---|---|---:|---:|---|
|flat|従来通り|0|0|3200 / 1 / 0|
|condenser|コンデンサー|−0.4|+2.7|6800 / 0.90 / +1.6|
|dynamic|ムービングコイル|−2.8|−3.8|3100 / 1.15 / +5.5|
|ribbon|リボン|+1.6|−6|650 / 0.80 / +1.1|

シェルフ2段は既存の位置補正と共用し、1本にピーキングフィルター1段を追加した。切替時はフィルターを作り直さず、時定数26 msで設定を変更する。単体の `toneStage(context)` も同じ特性を利用する。input と output は Web Audio ノード。初期化時は `stage.apply({voicing:"ribbon"}, (param,value) => { param.value = value; })` のように設定する。

これは方式ごとの音色を比較する仮説の例。実際は同じ方式でも周波数応答に幅がある。振動板やコイル、リボンの運動を解いたモデルではなく、過渡応答はフィルター由来で、自己雑音・飽和は含めない。[設計](DESIGN.md) と [権利メモ](RIGHTS.md) も参照。

## 実験50の収音

[capture.js](capture.js) はマイクに届く3つの直接音と8つの反射・回折近似を合成してから、振動板とプリアンプを通す。音源の波形やDOMに依存しない。既存の [microphones.js](microphones.js) の軸方向、距離、指向性と音域補正を使用する。入力はメートル、摂氏、相対湿度（%）。室内の音速と高域の距離減衰は近似で、材料定数は実測していない。

|方式|固有周波数の仮定|Q|
|---|---:|---:|
|コンデンサー|15500 Hz|0.85|
|ダイナミック|8900 Hz|0.74|
|リボン|6400 Hz|0.61|

振動板の正規化変位を2次ローパスで近似する。Web AudioのローパスのQはデシベルに変換して設定。方式ごとの電磁変換や負荷回路を個別には解かない。プリアンプは入力 x とドライブ d に対し x / √(1 + (8dx)²) の静特性を2倍のオーバーサンプリングで適用。実製品の特性を示す値ではない。確認はこのディレクトリから `node --test *.test.js` で実行する。

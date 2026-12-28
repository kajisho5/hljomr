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
- `capsule(pose, profile)` に位置・角度を渡す。標準の pose.model は cardioid、omni、figure8。独自機種は第2引数に `{name, response(cosine, pose, point), bass, high}` を渡す。response は正面を1とした符号付き感度。双指向性の背面は反転する。bass と high は低域・高域のシェルフの補正値（dB）。
- `capsule(...).pickup(point)` は距離 distance、到達時間 delay（秒、音速343 m/s）、指向性 response、近接時の発散を抑えた amplitude（感度を距離＋0.24 mで割った値）を返す。音源点の配置、複数点の合成や遮蔽は楽器側で決める。
- `rack.apply(channels)` に各チャンネルの delay（0〜1秒）、direct（符号付き線形ゲイン）、pan（−1〜1）、bass と brightness（330 Hzと1.8 kHzのシェルフ補正、dB）を渡す。合計レベルと残響は呼び出し側で管理する。初回と本数の増加時だけ必要な経路を作り、減らした分は消音して再利用する。操作時に呼び、サンプルごとには呼ばない。試奏室のスタンド4本という上限は画面側で決める。

## 検査

リポジトリ直下で `node --test shared/microphones/microphones.test.js` を実行する。追加パッケージは不要。向き・極性・独自特性・スネアの上下・6経路までの増減・他経路の保護を確認する。接続検査には模擬ノードを使う。実際のWeb Audio出力の確認は別途行う。

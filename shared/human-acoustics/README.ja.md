# 人体の反射・遮蔽・吸音

音源と受音点の間に人を置くための Rust ライブラリ。楽器名、演奏データ、マイク、壁、サンプルレートには依存しない。静止した人からの一次散乱を扱う。係数は研究用の仮説で、人体の実測値や個人の聴覚特性を示さない。

## 組み込み方

Cargo の依存に `human-acoustics = { path = "…/shared/human-acoustics" }` を加える。無拡声の会場なら音源に各楽器の位置、受音点に客席の位置を渡す。[舞台の例](examples/stage.rs) は、ヴァイオリン・チェロ・ピアノの3トラックと聴取位置2か所を扱う。SMIDJA に組み込むときの呼び出し例。録音なら同じ受音点をマイクに置き換える。[チェロと双指向性マイクの例](web.test.js) では背面の極性も検査する。

1. 軸は右に x、前に z、上に h。長さは m、角度は度。原点は任意。Person.floor に椅子・立ち位置直下の床の座標を置く。正面は +z、yaw_deg が90度で +x。lean_deg は前傾が正。
2. 身長 1.20〜2.25 m、肩幅 0.28〜0.70 m、前傾 −25〜55度。範囲はモデル上の入力制限。姿勢は Seated、Standing、Listening（立った見学者）、衣服は Light、Regular、Heavy。性別を入力に使わない。
3. 姿勢変更時に `Person::prepare` で体幹、頭、両腕、下半身の楕円体を作る。`Body::trace(source, receiver)` は直達音の透過率と、体幹、頭、腕からの3経路を返す。下半身は遮蔽にのみ使う。静止した配置を再計算する必要はない。
4. 各経路の到着時刻は metres を室内音速で割る。gain は距離減衰を含む低・中・高域の**音圧比**。マイクの極性を保った方向応答を centre に対して掛ける。距離減衰を二度掛けない。受音点が無指向なら方向応答は1。cutoff_hz は高域を落とす目安。
5. 複数人の透過率は帯域ごとに乗算し、散乱音は遅延後に加算する。壁反射は各線分に `Body::transmission` を適用する。楕円体同士の重複は人ごとに最大の遮蔽だけを使う。部屋の吸音は `Body::absorption()` の等価吸音面積（m²）を会場全体で一人一度だけ加算する。
6. 音源やマイクを動かしたら経路を更新する。Web 版の `human.js` は同じ Rust の Wasm を呼び、結果をコピーして返す。配列・オブジェクト生成は制御側だけで行う。音声スレッドには係数を渡す。

## 検査と配信用ビルド

このディレクトリで実行する。sccache を利用できる環境では `RUSTC_WRAPPER=sccache` を設定する。

```sh
cargo test --locked
cargo run --locked --example stage
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
node --test web.test.js
node bundle.cjs > /tmp/hljomr-human.js
```

配信ファイルは別管理の試奏室で human.js として使う。ソースの human.js には上書きしない。[ピアノでの実験](../../instruments/piano/live-wasm/study/humans/README.md) に測定方法とアダプターを収録した。

## 近似と限界

人体を貫く線分の中心からの距離で遮蔽を近似する。体幹の正面・背面と側面で反射の重みが異なる。頭の重みは衣服に依存しない。面積は身長と肩幅に比例させている。散乱と吸音は独立の近似で、エネルギー保存を保証する境界条件ではない。人体同士の多重反射、回折波の位相、耳介・頭部伝達関数、身体の連続運動、椅子や床への力の伝達は扱わない。

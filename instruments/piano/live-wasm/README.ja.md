# Nocturne Live ｜ 88鍵のリアルタイム物理計算

[研究一覧](study/README.md) ｜ [試奏モデル1400](study/material/README.md) ｜ [比較モデル1500](study/scale1500/README.md) ｜ [全鍵の比較](study/scale1500/keys.csv) ｜ [処理時間](../../../docs/PERFORMANCE.md)

試奏室と同じRust音源をWasmにビルドする。手弾き、MIDI、A/Bの比較に使う画面は別管理。次のコマンドは instruments/piano から実行する。Node.js、sccache、Rustと wasm32-unknown-unknown ターゲットを使用する。

```sh
export RUSTC_WRAPPER=sccache
RUSTFLAGS='-Ctarget-feature=+simd128' cargo build --locked --release \
  --target wasm32-unknown-unknown --manifest-path live-wasm/Cargo.toml
wasm=live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm
node live-wasm/study/paths/verify.cjs "$wasm"
node live-wasm/study/deadline/clock.cjs "$wasm" --1400
node live-wasm/study/reduction/perform.cjs "$wasm" --1400
node live-wasm/study/deadline/clock.cjs "$wasm" --1500
node live-wasm/study/reduction/perform.cjs "$wasm" --1500
```

## 実験33〜51の記録

試奏室の50と51に使う計算器。33の旧版はコミット311e008に保存。[音域別の検査、測定表と改善候補72項目](study/README.md) を参照。従来のモデル14を比較用に残し、手弾きとSMFのイベント列から88鍵を同時に進める。鍵別の波形、音声ファイル、乱数は使用しない。音声を出力するサイトは別管理。

## 再現

instruments/piano から、Rust 1.85以上、wasm32-unknown-unknown ターゲット、sccache、Node.jsがある環境で実行する。標準ライブラリと隣の物理計算器のみを使う。

```sh
export RUSTC_WRAPPER=sccache
cargo test --release --offline --locked --manifest-path physics/Cargo.toml \
  --features live,motion-probe --lib --test regression --test response --example unison
cargo run --release --offline --locked --manifest-path physics/Cargo.toml \
  --features live --example live_probe
RUSTFLAGS='-Ctarget-feature=+simd128' cargo build --offline --locked --release \
  --manifest-path live-wasm/Cargo.toml --target wasm32-unknown-unknown
node live-wasm/check.cjs
wasm=live-wasm/target/wasm32-unknown-unknown/release/nocturne_live.wasm
node live-wasm/check.cjs "$wasm" 7
node live-wasm/registers.cjs "$wasm" 0
node live-wasm/registers.cjs "$wasm" 7
cargo run --release --locked --offline --manifest-path physics/Cargo.toml --features live --example compass -- 0
cargo run --release --locked --offline --manifest-path physics/Cargo.toml --features live --example compass -- 7
```

- live_probe は48 kHzの出力を1秒間計算し、冒頭50 msを除いた区間で基音付近の最大成分、実効値、1階差分実効値を波形実効値で割った値を比較する。周波数は基準の前後1 Hzを0.025 Hz間隔で走査。有限の観測窓・複弦・他鍵の応答を含む。差分比は高域への感度がある指標で、聴感や各部分音の一致を保証しない。
- check.cjs は実際のWasmで全鍵、A4、消音、メモリ増加の有無を検査する。単音の検査後に8鍵を1秒間鳴らし、8鍵8秒と全鍵強打1秒の128フレームごとの処理時間を集計する。任意の配信用ファイルも引数に指定できる。単体の時間にはWeb Audioのマイクや残響、描画、実機の入出力を含めない。

## 計算

[Live](../physics/src/live.rs) は [Piano](../physics/src/lib.rs) の打鍵時刻、質量、音域別の剛性、部分音の配置と駒の接触を再利用する。高レート版は48 kHz出力時に192 kHzで更新する。Liveは弦の変位と前フレームからの変位差を単精度で持ち、自由振動の復元係数を 4 sin²(ωΔt/2) として出力レートで更新する。外力の係数は静的な変位に合わせる。これは単独・無損失時に周期を保つ変換で、接触や減衰を含む系の厳密解ではない。50と51では、打った鍵だけハンマー移動後の12 msを高い内部レートで計算し、その間の響板の位置は出力フレーム内で一定とする。打ち直しは弦の現在位置から最大0.35 mm、残りの接近時間が1 ms以内になる位置から始める。

相互作用に使う弦は各鍵最大14部分音、MIDI 31以上は下2部分音に複弦差を持たせる。18 kHzを超える部分音は除外する。打っていない鍵も9つの響板モードを通じて相互作用する。支持部は響板を介して間接的に反映する。音の放射は低音弦側・高音弦側・響板の3点で近似する。マイク、蓋、部屋は試奏室側が処理する。実機の空間音場の再構築や実測校正は未実施。

## 呼び出し

AudioWorkletごとに1インスタンスを所有する。初期化後のRust側の打鍵、係数変更、区間計算は固定サイズの記憶域を再利用する。SIMD対応のWebAssemblyが必要。

|関数|仕様|
|---|---|
|init(rate, spread, coupling)|44100・48000・88200・96000・176400・192000 Hz。複弦差0〜3セント、結合0〜1。試奏室は2と1。成功時は128×3の交互配置f32の先頭バイト位置。失敗時は0。再初期化時はビューを作り直す。|
|environment(temp, rh, hours, pitch)|毎回20°C・50%から指定室内条件に置いた時間を計算する。10〜35°C、25〜80%、0時間以上、440か442 Hz。成功時1。帯域外になった部分音を除き振動を維持。|
|action(hardness, wear, level)|整音−1〜1、弦の摩耗・機構音0〜1。初期値は全て0。試奏室では機構音を初期値0.25で使用。|
|registers(mask)|0は実験50。51は低音1・中音2・高音4を足した整数。全ての仮説で7。直前の環境を保つ。低音の第15〜30部分音は打弦からの片方向の応答で、他の弦を励起しない。|
|event(kind, key, value)|1は打鍵、0は離鍵でvalueが速さ。鍵は21〜108。強さ0は無打撃でダンパーを上げる研究入力。SMFの強さ0は先に離鍵へ変換する。64・66・67・120・121・123は各CC。値は0〜127。120は振動とペダルを即時リセット。|
|render(start, end)|0以上128以下の半開区間を処理。その長さだけ時間を進める。同一ブロック内のイベントで区間を分ける。3出力の順はMIDI 63以下の弦と駒、64以上の弦と駒、響板。|

環境変更は弦・鋳鉄フレーム・響板の温度および含水率の仮説を再評価する。自動で暦日を進める処理はない。連続的に試聴する場合と違い、途中から再生するときはペダルと発音中の鍵を復元し、共振の位相は最初から計算し直す。音声の保存は利用者が明示的に選んだ場合のみ。

# Nocturne Live ｜ 実験33〜44

試奏室の「33　統合物理・リアルタイム」に使う計算器。従来のモデル14を比較用に残し、手弾きとSMFのイベント列から88鍵を同時に進める。鍵別の波形、音声ファイル、乱数は使用しない。音声を出力するサイトは別管理。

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
```

- live_probe は48 kHzの出力を1秒間計算し、冒頭50 msを除いた区間で基音付近の最大成分、実効値、1階差分実効値を波形実効値で割った値を比較する。周波数は基準の前後1 Hzを0.025 Hz間隔で走査。有限の観測窓・複弦・他鍵の応答を含む。差分比は高域への感度がある指標で、聴感や各部分音の一致を保証しない。
- check.cjs は実際のWasmで全鍵、A4、消音、メモリ増加の有無を検査する。単音の検査後に8鍵を1秒間鳴らし、8鍵8秒と全鍵強打1秒の128フレームごとの処理時間を集計する。任意の配信用ファイルも引数に指定できる。単体の時間にはWeb Audioのマイクや残響、描画、実機の入出力を含めない。

## 計算

[Live](../physics/src/live.rs) は [Piano](../physics/src/lib.rs) の打鍵時刻、質量、音域別の剛性、部分音の配置と駒の接触を再利用する。高レート版は48 kHz出力時に192 kHzで更新する。Liveは弦の変位と前フレームからの変位差を単精度で持ち、自由振動の復元係数を 4 sin²(ωΔt/2) として出力レートで更新する。外力の係数は静的な変位に合わせる。これは単独・無損失時に周期を保つ変換で、接触や減衰を含む系の厳密解ではない。ハンマーと弦への力は接触中に中点で反復計算する。

各鍵は最大14部分音、MIDI 31以上は下2部分音に複弦差を持たせる。18 kHzを超える部分音は除外する。打っていない鍵も9つの響板モードを通じて相互作用する。支持部は響板を介して間接的に反映する。音の放射は低音弦側・高音弦側・響板の3点で近似する。マイク、蓋、部屋は試奏室側が処理する。実機の空間音場の再構築や実測校正は未実施。

## 呼び出し

AudioWorkletごとに1インスタンスを所有する。初期化後のRust側の打鍵、係数変更、区間計算は固定サイズの記憶域を再利用する。SIMD対応のWebAssemblyが必要。

|関数|仕様|
|---|---|
|init(rate, spread, coupling)|44100・48000・88200・96000・176400・192000 Hz。複弦差0〜3セント、結合0〜1。試奏室は2と1。成功時は128×3の交互配置f32の先頭バイト位置。失敗時は0。再初期化時はビューを作り直す。|
|environment(temp, rh, hours, pitch)|毎回20°C・50%から指定室内条件に置いた時間を計算する。10〜35°C、25〜80%、0時間以上、440か442 Hz。成功時1。帯域外になった部分音を除き振動を維持。|
|event(kind, key, value)|1は打鍵、0は離鍵。鍵は21〜108。強さ0は無打撃でダンパーを上げる研究入力。SMFの強さ0は先に離鍵へ変換する。64・66・67・120・121・123は各CC。値は0〜127。120は振動とペダルを即時リセット。|
|render(start, end)|0以上128以下の半開区間を処理。その長さだけ時間を進める。同一ブロック内のイベントで区間を分ける。3出力の順はMIDI 63以下の弦と駒、64以上の弦と駒、響板。|

環境変更は弦・鋳鉄フレーム・響板の温度および含水率の仮説を再評価する。自動で暦日を進める処理はない。連続的に試聴する場合と違い、途中から再生するときはペダルと発音中の鍵を復元し、共振の位相は最初から計算し直す。音声の保存は利用者が明示的に選んだ場合のみ。

# HLJOMR

日本語 · [English](README.en.md)

HLJOMR（ヒョームル）は、楽器が音を生み出す仕組みをRustで再現する研究プロジェクトです。名前は古ノルド語で音や旋律を意味する [hljómr](https://oldnorsedictionary.com/home/word/hljomr) に由来します。最初の楽器は88鍵のグランドピアノ **Nocturne Lab** です。

鍵を一つ押すと、ハンマーが弦を打ち、振動が駒から響板へ伝わります。その振動は、打っていない弦にも伝わります。Nocturne Lab ではこの相互作用を計算し、マイクの位置や奏者の姿勢によって聴こえ方がどう変わるかを調べています。実際のピアノの録音は、合成した音との比較に使います。

[実験一覧](instruments/piano/live-wasm/study/README.md) · [全88鍵の測定データ](instruments/piano/live-wasm/study/soft/keys.csv) · [リアルタイム処理の検証](docs/PERFORMANCE.md)

## 研究結果

### 弱く弾いた音は、どう消えていくか

G6を弱く弾くと、モデル1000では打鍵から約1秒で録音に近い音量になるものの、その後の余韻が長く残りました。モデル1100では、同じ鍵で鳴る3本の弦のうち、弱打時に3本目の減衰を速めました。1秒以降に測った11区間すべてで基音のレベルが録音に近づきました。

高い音の金属的な響きについては、打鍵直後とその後の倍音を分けて調べました。高次の部分音を一律に速く減衰させると、出だしの鋭さが和らぐ一方で、余韻まで薄くなります。そこで一部の鍵では第3部分音をより長く残すようにしました。

| 録音との平均絶対誤差 | モデル1000 | モデル1100 |
|---|---:|---:|
| G6の弱打、1秒以降の基音 | 5.07 dB | 2.84 dB |
| F5〜C8の弱打、基音の減衰 | 8.33 dB | 7.74 dB |
| F5〜C8の倍音比、3段階の打鍵 | 5.90 dB | 5.20 dB |
| 全音域の倍音比、3段階の打鍵 | 5.18 dB | 4.92 dB |

小さいほど録音に近い値です。弱打の減衰は32鍵で各19区間、打鍵から2.36秒まで測りました。録音の背景より基音が10 dB以上強い386区間に絞ると、誤差は6.16 dBから5.43 dBに縮まりました。

全88鍵を3段階の強さで測り、録音の欠測・重複・音高に疑義のある9条件を除いて255条件を比較しました。高域の倍音比は95条件中66条件で改善、23条件で悪化、6条件で同値でした。調整にも使った1台の録音での結果です。金属感の聴き取りと、別のピアノでの検証が残っています。

[実験1001〜1100の手順と結果](instruments/piano/live-wasm/study/soft/README.md) · [弦端の共鳴](instruments/piano/live-wasm/study/soft/BOUNDARIES.md) · [前回のG6とG♯6の比較](instruments/piano/live-wasm/study/decay/README.md) · [録音の選定基準](instruments/piano/live-wasm/study/reduction/BALANCE.md)

### 88鍵を同時に連打したときの処理時間

弦の位置の二重保存をやめ、ハンマーの接触中に1回の処理で進める計算量を調整しました。最適化前後で同じモデル1100を使い、出力が全サンプル一致することを確認しました。

48 kHz、128サンプル単位で10組を測定しました。打鍵直後の各位置で代表的な処理時間を求め、その最大値の中央値は2.16 msから2.05 msに下がりました。一方、2.67 msの処理期限を超えた回数は15,000回中422回から481回に増えました。[打鍵の強さと間隔を変えた25条件](instruments/piano/live-wasm/study/soft/speed.csv)では10,000回中97回から71回に減りました。実機での安定性は未確認です。

仮想音声出力で88鍵を270回連打し、マイク2本と4本の両方で各23,760打を補間や途中の無音なしで再生できました。4本で36秒の演奏にかかった時間は単独で35.95秒、全鍵の音響解析と同時に実行すると64.66秒でした。

## 手元で検証する

Rust 1.85以降とCargoがあれば、録音ファイルなしで物理モデルをテストできます。リポジトリのルートで実行してください。

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

ブラウザ向けの音源は[WebAssemblyのビルドと検証手順](instruments/piano/live-wasm/README.md)を参照してください。ビルドを繰り返す場合は `RUSTC_WRAPPER=sccache` を設定すると、コンパイル結果を再利用できます。

試奏室はアクセス制限付きです。モデル1000と1100を[G6の弱打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1100)と[D6の強打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1100&strike=bright)で比較できます。[88鍵の連打テスト](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1100&listen=duet&live=burst)も試せます。

## コードと資料

| 分野 | 内容 |
|---|---|
| [ピアノの物理モデル](instruments/piano/physics) | 弦、ハンマー、駒、響板、ペダルの相互作用 |
| [WebAssembly音源](instruments/piano/live-wasm) · [MIDI](instruments/piano/midi-mixer) | リアルタイム演奏と分割合成 |
| [マイク](shared/microphones) · [配置例](shared/microphones/PLACEMENTS.md) | 指向性、近接効果、音の到達時間、25種類の音源に対応する54通りの配置 |
| [人体の音響モデル](shared/human-acoustics) | 奏者や聴衆による反射、遮蔽、吸音 |
| [初期実験](docs/PIANO.md) · [プラグイン試作](instruments/piano/nocturne-lab) | 複弦と共鳴の検証、VOLUNDを使ったCLAP・VST3の試作 |

公開範囲は研究コードと測定データです。録音原本と実行バイナリは含みません。製品の配布条件は未確定です。第三者のコードや素材には[各ライセンス](instruments/piano/licenses)が適用されます。

[開発ガイド](AGENTS.md) · [研究の変更履歴](docs/HANDOFF.md) · [マイク関連の権利調査](shared/microphones/RIGHTS.md)

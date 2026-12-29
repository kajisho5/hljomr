# HLJOMR

日本語 · [English](README.en.md)

HLJOMR（ヒョームル）は、楽器が音を生み出す仕組みをRustで再現する研究プロジェクトです。名前は古ノルド語で音や旋律を意味する [hljómr](https://oldnorsedictionary.com/home/word/hljomr) に由来します。最初の楽器は88鍵のグランドピアノ **Nocturne Lab** です。

鍵を一つ押すと、ハンマーが弦を打ち、振動が駒から響板へ伝わります。その振動は、打っていない弦にも伝わります。Nocturne Lab ではこの相互作用を計算し、マイクの位置や奏者の姿勢によって聴こえ方がどう変わるかを調べています。実際のピアノの録音は、合成した音との比較に使います。

[実験一覧](instruments/piano/live-wasm/study/README.md) · [全88鍵の測定データ](instruments/piano/live-wasm/study/frame/keys.csv) · [リアルタイム処理の検証](docs/PERFORMANCE.md)

## 研究結果

### 和音を弾くと、フレームはどれだけ響くか

モデル1200では、弦を支える金具を通じてフレームが振動し、その動きが弦に戻ります。低中域の弦を案内するアグラフと、高域の弦の発音長を決めるカポバーを、共通のフレームにつなぎました。響板を通して弦同士が共鳴する仕組みに加え、ハンマーが第2部分音を励起する強さと、駒への伝わり方も調整しました。

8種類の和音を3段階の強さで弾き、同じ音を1音ずつ弾いて足した場合との差を調べました。余韻の区間で、この差の大きさは旧版と新版の間で平均0.11 dB変わりました。フレーム単独の影響は小さく、実際の和音にどれだけ近づいたかは、同じ条件の和音録音で確かめる必要があります。

### 高い音の金属的な響き

| 録音との平均絶対誤差 | モデル1100 | モデル1200 |
|---|---:|---:|
| D6を強く弾いた直後の倍音比 | 7.63 dB | 5.05 dB |
| F5〜C8の倍音比 | 5.20 dB | 4.83 dB |
| 全音域の倍音比 | 4.92 dB | 4.78 dB |
| F5〜C8の弱打、基音の減衰 | 7.74 dB | 7.66 dB |

全88鍵を3段階の強さで測り、調整にも使った1台の録音から比較可能な255条件を選びました。高域の倍音比は95条件中46件で改善、47件で悪化、2件で同値でした。悪化は最大0.24 dBで、改善幅の大きな鍵が平均誤差を下げています。強く弾いたD6では、200 ms後からの別の測定で倍音が弱くなりすぎました。金属感の聴き取りは今後の課題です。

[実験1101〜1200の手順と結果](instruments/piano/live-wasm/study/frame/README.md) · [和音の測定](instruments/piano/live-wasm/study/frame/chords.csv) · [前回の弱打の研究](instruments/piano/live-wasm/study/soft/README.md) · [録音の選定基準](instruments/piano/live-wasm/study/reduction/BALANCE.md)

### 88鍵を同時に連打したときの処理時間

鍵を押したままダンパーが完全に上がった区間で、位置の再計算を省きました。最適化前後の35組すべてで出力が全サンプル一致しました。48 kHz、128標本の処理期限は2.67 msです。打鍵間隔と強さを変えると期限超過は10,000回中136回から82回に減り、固定すると15,000回中159回から166回に増えました。

仮想出力では、マイク2本と4本の両方で、88鍵を270回連打した23,760音を補間・欠落なしで再生しました。実機での安定性は未確認です。

## 手元で検証する

Rust 1.85以降とCargoがあれば、録音ファイルなしで物理モデルをテストできます。リポジトリのルートで実行してください。

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

ブラウザ向けの音源は[WebAssemblyのビルドと検証手順](instruments/piano/live-wasm/README.md)を参照してください。ビルドを繰り返す場合は `RUSTC_WRAPPER=sccache` を設定すると、コンパイル結果を再利用できます。

試奏室はアクセス制限付きです。モデル1100と1200を[高域の和音](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1200)、[D6の強打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1200&strike=bright)、[G6の弱打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1200&strike=soft)で比較できます。[88鍵の連打テスト](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1200&listen=duet&live=burst)も試せます。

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

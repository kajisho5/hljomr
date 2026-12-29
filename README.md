# HLJOMR

日本語 · [English](README.en.md)

HLJOMR（ヒョームル）は、楽器が音を生み出す仕組みをRustで再現する研究プロジェクトです。名前は古ノルド語で音や旋律を意味する [hljómr](https://oldnorsedictionary.com/home/word/hljomr) に由来します。最初の楽器は88鍵のグランドピアノ **Nocturne Lab** です。

鍵を一つ押すと、ハンマーが弦を打ち、振動が駒から響板へ伝わります。その振動は、打っていない弦にも伝わります。Nocturne Lab ではこの相互作用を計算し、マイクの位置や奏者の姿勢によって聴こえ方がどう変わるかを調べています。実際のピアノの録音は、合成した音との比較に使います。

[実験一覧](instruments/piano/live-wasm/study/README.md) · [全88鍵の測定データ](instruments/piano/live-wasm/study/phase/keys.csv) · [リアルタイム処理の検証](docs/PERFORMANCE.md)

## 研究結果

### D6が一度弱まり、また響くのはなぜか

高音のレ（D6）には3本の弦があります。弦が振動を続けていても、駒を押す力が打ち消し合うと、響板には振動が伝わりにくくなります。モデル1200でD6を強く弾くと、約0.2秒後に第2部分音で2本の弦がほぼ逆向きに動いていました。モデル1300では、弦同士の振動数の差を基音と第2部分音で別々に調整し、基音の減衰も少し速めました。

[弦の寸法図](instruments/piano/live-wasm/study/phase/scale.svg)には226本の弦の長さと、D6をハンマーが打つ位置を示しています。寸法はモデルの設計値です。[設計と調整の考え方](instruments/piano/live-wasm/study/phase/DESIGN.md)に、実機で確かめる項目をまとめました。

| 録音との絶対誤差 | モデル1200 | モデル1300 |
|---|---:|---:|
| D6の基音の減衰（3強度、19区間の平均） | 6.74 dB | 4.64 dB |
| D6強打の倍音比（200〜360 ms） | 15.19 dB | 4.98 dB |
| D6強打の倍音比（440〜600 ms） | 2.88 dB | 9.58 dB |
| F5〜C8の出だしの倍音比（95条件の平均） | 4.83 dB | 4.86 dB |
| F5〜C8の出だしに対する音量（880〜1040 ms） | 6.00 dB | 6.23 dB |

D6が一度弱まるところは録音に近づきましたが、弱打では音が早く消えすぎます。88鍵を各3強度で調べ、調整に使ったピアノの録音のうち255条件を採点しました。レ・ファ♯・ラの和音では、全体の音量が下がり続ける中でレの帯域が再び強くなりました。マイクを3か所に移しても同じ傾向でした。実機の同じ和音との比較と聴感評価は今後の課題です。

88鍵同時連打の高速化案は全標本が一致しましたが、処理期限の超過が増えたため、試奏室では従来の計算方法を維持しています。

[実験1201〜1300の手順と結果](instruments/piano/live-wasm/study/phase/README.md) · [和音の測定](instruments/piano/live-wasm/study/phase/chords.csv) · [フレームと弦の支持部](instruments/piano/live-wasm/study/frame/README.md) · [録音の選定基準](instruments/piano/live-wasm/study/reduction/BALANCE.md)

## 手元で検証する

Rust 1.85以降とCargoがあれば、録音ファイルなしで物理モデルをテストできます。リポジトリのルートで実行してください。

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

ブラウザ向けの音源は[WebAssemblyのビルドと検証手順](instruments/piano/live-wasm/README.md)を参照してください。ビルドを繰り返す場合は `RUSTC_WRAPPER=sccache` を設定すると、コンパイル結果を再利用できます。

試奏室はアクセス制限付きです。モデル1200と1300を[高域の和音](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1300)、[D6の強打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1300&strike=bright)、[D6の弱打](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1300&strike=soft)で比較できます。[88鍵の連打テスト](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1300&listen=duet&live=burst)も試せます。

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

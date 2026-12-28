# HLJOMR

日本語 · [English](README.en.md)

HLJOMR（ヒョームル）は、楽器が音を生み出す仕組みをRustで再現する研究プロジェクトです。名前は古ノルド語で音や旋律を意味する [hljómr](https://oldnorsedictionary.com/home/word/hljomr) に由来します。最初の楽器は88鍵のグランドピアノ **Nocturne Lab** です。

鍵を一つ押すと、ハンマーが弦を打ち、振動が駒から響板へ伝わります。その振動は、打っていない弦にも伝わります。Nocturne Lab ではこの相互作用を計算し、マイクの位置や奏者の姿勢によって聴こえ方がどう変わるかを調べています。実際のピアノの録音は、合成した音との比較に使います。

[実験一覧](instruments/piano/live-wasm/study/README.md) · [全88鍵の測定データ](instruments/piano/live-wasm/study/paths/keys.csv) · [リアルタイム処理の検証](docs/PERFORMANCE.md)

## 研究結果

### 弦の音を抑えると、ピアノらしくなるか

低音弦の巻線から直接聴こえる成分を半分にしたところ、最低域の一部では録音に近づきました。一方、低域の40条件全体では、倍音比の平均絶対誤差が **3.02 dBから4.65 dB** に増えました。モデル900では音域ごとに弦の減衰、複弦の調律差、響板や筐体からの音の出方を調整しました。

下表は、調整前後のモデルを同じ単音録音と比べた結果です。88鍵を3段階の強さで弾いた264条件のうち、録音の欠測や重複、音高に疑義のある9条件を除きました。数値は平均絶対誤差で、小さいほど録音に近いことを示します。

| 測定項目 | モデル801 | モデル900 |
|---|---:|---:|
| 全音域の倍音比 | 5.42 dB | 5.36 dB |
| 打鍵から約1秒後の相対音量 | 4.64 dB | 4.28 dB |
| 最高音域の倍音比（B6〜C8） | 7.82 dB | 7.91 dB |

全体では余韻の誤差が縮まりましたが、最高音域の倍音比には改善が見られませんでした。特にG6とG♯6を強く弾くと、どちらの音が長く残るかが録音と逆になります。別のピアノでの再現性と聴感評価は今後の課題です。

[測定方法と結果](instruments/piano/live-wasm/study/paths/README.md) · [巻線と背景雑音の分析](instruments/piano/live-wasm/study/paths/REVIEW.md) · [録音の選定基準](instruments/piano/live-wasm/study/reduction/BALANCE.md)

### 88鍵を同時に連打したときの処理時間

仮想オーディオ出力で88鍵を270回、計23,760打再生しました。連弾を想定したマイク2本と4本の両条件で、補間も途中の無音も発生しませんでした。別の計測では、48 kHzで128サンプルを処理する時間が4,500回中130回、目標の2.67 msを超えました。実際のオーディオ機器での安定性は未検証です。

## 手元で検証する

Rust 1.85以降とCargoがあれば、録音ファイルなしで物理モデルをテストできます。リポジトリのルートで実行してください。

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

ブラウザ向けの音源は[WebAssemblyのビルドと検証手順](instruments/piano/live-wasm/README.md)を参照してください。ビルドを繰り返す場合は `RUSTC_WRAPPER=sccache` を設定すると、コンパイル結果を再利用できます。

試奏室はアクセス制限付きです。利用権限のある方は[モデル801と900の聴き比べ](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=900)と[88鍵の連打テスト](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=900&listen=duet&live=burst)を試せます。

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

# HLJOMR

日本語 · [English](README.en.md)

HLJOMR（ヒョームル）は、楽器が音を生み出す仕組みをRustで再現する研究プロジェクトです。名前は古ノルド語で音や旋律を意味する [hljómr](https://oldnorsedictionary.com/home/word/hljomr) に由来します。最初の楽器は88鍵のグランドピアノ **Nocturne Lab** です。

鍵を一つ押すと、ハンマーが弦を打ち、振動が駒から響板へ伝わります。その振動は、打っていない弦にも伝わります。Nocturne Lab ではこの相互作用を計算し、マイクの位置や奏者の姿勢によって聴こえ方がどう変わるかを調べています。実際のピアノの録音は、合成した音との比較に使います。

[実験一覧](instruments/piano/live-wasm/study/README.md) · [全88鍵の測定データ](instruments/piano/live-wasm/study/decay/keys.csv) · [リアルタイム処理の検証](docs/PERFORMANCE.md)

## 研究結果

### 半音違うだけで、余韻はどう変わるか

実際のピアノでG6とG♯6を強く弾いた録音では、約1秒後にG6の基音がはっきり残り、G♯6は小さくなっています。従来のモデル900では、この順序が逆でした。モデル1000では、同じ鍵で鳴る複数の弦の調律差と減衰を調整し、弱い打鍵では第3弦の残り方も変えました。

| 強打の約1秒後の基音 | 録音 | モデル900 | モデル1000 |
|---|---:|---:|---:|
| G6 | −13.49 dB | −26.92 dB | −15.28 dB |
| G♯6 | −34.96 dB | −24.57 dB | −30.23 dB |

各音の打鍵後20〜180 msを基準に、880〜1040 msの基音帯域のレベルを示しています。2鍵を3段階の強さで弾き、2.36秒までの19区間で録音と比べると、平均絶対誤差は **5.88 dBから3.87 dB** に縮まりました。一方、G6の弱打では後半の音が長く残りすぎます。

### 高音の倍音と全鍵の比較

弦の振動から音を取り出すときの第2部分音とそれより高い成分の比率を、音域と打鍵の強さに応じて調整しました。下表は録音との平均絶対誤差です。小さいほど録音に近いことを示します。

| 測定項目 | 条件数 | モデル900 | モデル1000 |
|---|---:|---:|---:|
| 高域の倍音比（F5〜C8） | 95 | 6.40 dB | 5.90 dB |
| 最高音域の倍音比（B6〜C8） | 41 | 7.91 dB | 7.18 dB |
| 全音域の倍音比 | 255 | 5.36 dB | 5.18 dB |
| 全音域で打鍵から約1秒後の相対音量 | 255 | 4.28 dB | 4.17 dB |

88鍵×3強度のうち、録音の欠測や重複、音高に疑義のある9条件を除きました。高域95条件のうち58条件で倍音比の誤差が減り、32条件で増え、5条件は測定精度の範囲で同じでした。調整にも使った録音での比較です。別のピアノでの再現性と聴感評価は今後の課題です。

[実験907〜1000の測定方法と結果](instruments/piano/live-wasm/study/decay/README.md) · [鍵別の比較](instruments/piano/live-wasm/study/decay/focus.csv) · [録音の選定基準](instruments/piano/live-wasm/study/reduction/BALANCE.md)

### 88鍵を同時に連打したときの処理時間

弦が自由に振動している間は、4鍵ずつ並べた計算用データを次の処理でも再利用します。音声出力の全サンプルが一致することを確認しました。48 kHz、128サンプル単位の比較を6回行い、平均処理時間の中央値は0.659 msから0.643 msに短縮しました。処理時間が2.67 msを超えた回数は9,000回中97回から102回に増えており、実機での安定性は未確認です。打鍵間隔と強さを変えた[25条件の追加試験](instruments/piano/live-wasm/study/decay/speed.csv)では、14条件で短縮したものの、全条件の平均は0.687 msから0.689 msとほぼ同じでした。

仮想オーディオ出力で、88鍵同時打鍵を270回繰り返しました。連弾を想定し、マイク2本と4本の両方で、各23,760打を補間や途中の無音なしで再生できました。

## 手元で検証する

Rust 1.85以降とCargoがあれば、録音ファイルなしで物理モデルをテストできます。リポジトリのルートで実行してください。

```sh
cargo test --locked --offline --all-features --release \
  --manifest-path instruments/piano/physics/Cargo.toml \
  --lib --test regression --test response
```

ブラウザ向けの音源は[WebAssemblyのビルドと検証手順](instruments/piano/live-wasm/README.md)を参照してください。ビルドを繰り返す場合は `RUSTC_WRAPPER=sccache` を設定すると、コンパイル結果を再利用できます。

試奏室はアクセス制限付きです。利用権限のある方は[モデル900と1000の聴き比べ](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1000)と[88鍵の連打テスト](https://nocturne-lab-piano-11.orangefly131.chatgpt.site/?model=1000&listen=duet&live=burst)を試せます。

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

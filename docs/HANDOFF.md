# HLJOMR 引き継ぎ

2026年12月28日 JST ｜ CHG-030 ｜ I-020 開発環境の移管 ｜ 次の技術作業 I-018

## ここから再開

最優先は **Nocturne Lab の強制消音とバイパス復帰の検査**。物理モデルの基準は EXP-PNO-08 v1.0。直近の変更は引き継ぎの整備で、研究用の処理と検査基準は変更していない。

1. 現在のGitのHEAD、未コミット差分、進行中のPRを確認する。Driveの [現在地](https://docs.google.com/document/d/1NBMi1phdTZTxZNqJPDoxw7yEQ5WUJgySgnHsZq7FHww) と [変更履歴](https://docs.google.com/document/d/1HphEm7K1fZt75qIizybrdJ4W9kxv0w9ldIb_xPNdqUw) の末尾を照合。新しい変更があれば最新の確認済み記録を優先する。
2. [設計書](../instruments/piano/nocturne-lab/DESIGN.md) と [製品側の処理](../instruments/piano/nocturne-lab/src/lib.rs) を読む。以下のパスは原則として instruments/piano/ からの相対指定。
3. [VOLUND #94](https://github.com/kajisho5/volund/issues/94) と [#95](https://github.com/kajisho5/volund/issues/95) は移管時に両方ともOpen。以後は再確認する。#94が実装されたら通知の単位とチャンネルを確認し、標準の離鍵保留と独自の保持を重ねない。#95は対象外のリプレイ検査に入る前の判定。独断で検査を省略しない。

### 次の検査と完了条件

|入力|確認点|
|---|---|
|ペダルを踏み、打鍵、離鍵、CC120の順に送る|音が残る区間と次の打鍵への影響を記録。CC120時点で指の保持が既にゼロのケースを含める|
|2チャンネルで同じ鍵を保持し片方を強制消音|もう片方の保持、ペダル深さ、共有響板の残響を別々に確認。チャンネルごとの強制消音の扱いは仕様決定が必要|
|全踏み中にバイパスし、その間にペダルを離し、復帰して再打鍵|復帰時の鳴り残り、意図しない再打撃、次の離鍵が正しく減衰するかを確認。踏み続けたまま復帰する場合も分ける|
|CC121と通常のNote Off、ホストreset|コントローラー初期化、指の離鍵、全状態初期化を取り違えない|

調査箇所は private-core/src/runtime/keys.rs の Message::Cut、engine.rs の pedal_depth・forget_notes、nocturne-lab/src/lib.rs の held、physics/src/lib.rs の note_off。現状はCutが通常の離鍵と同じ通知に変換される経路がある。ペダル継続中に音が残る可能性は仮説。再現前に全鍵を一括リセットしない。

まず tools/record.rs と tools/vst.rs で同じイベント時刻を使い、48 kHz、複数のブロック境界で挙動を記録。音量、消音までの時間、他チャンネルの保持、再打鍵の可否を測る。期待動作と測定事実を分け、仕様が決まった不具合のみ失敗するテストを追加して修正する。元の試験は維持する。次の実験番号はDriveの最新記録で空きを確認する。

## 構成と判断の理由

- HLJOMR（ヒョームル）は研究全体の仮称。複数の楽器でコード、検査、記録を同時に更新できるよう非公開リポジトリを一つにした。現時点でコードを移した音源はピアノのみ。アクセス権、配布契約、リリース周期が別になる音源は独立を検討する。過去の弦・スネア実験はDriveで保存。
- 実験05のRustを継続。C++の参照実装2本と固定入力12件、基準波形1件を維持。fixture用の事前入力モデルとリアルタイム打鍵用の Piano::keyboard は区別する。実験04のFTLCは調査用。通常はrustcとVOLUNDのrust-lld。sccacheは候補、moldは保留。いずれも必須ではない。
- 88鍵に等価弦各1本。響板9モードと支持系を共有。打撃の準備は12 ms。ダンパー付き68鍵、高音20鍵は常時開放の想定。1鍵につき16チャンネルの指を管理し、共通ペダルはCC64のチャンネル最大値で制御。物理系の深さは0〜1。全行程の踏み込み45 ms、戻り58 msは仮設定。
- VOLUNDの生成コードを private-core に固定。公開版の二値ペダルと離鍵保留では未打鍵弦への影響を扱えないため、専用経路を選択できるようにした。変更は src/effect.rs、src/formats/vst3.rs、src/runtime/{core,engine,keys}.rs の5ファイル。forgeが再生成する build/volund は依存先ではない。公開版への移植と試聴サイトへの反映は未実施。
- 実機未校正。複弦のうなり、新品弦の変化、木材の種類・含水率・年輪、響板の実寸、蓋と突上棒、床、室内の音場、マイクの位置と指向性は今後の課題。各パラメータと実機測定方法を対にする。出力は同じモノラル信号を左右に複製。残響申告15秒は暫定。
- 技術的な実現性、日本の既存権利への抵触、自分たちの改良の特許性は別々に判定する。特許の出願・登録、権利非抵触の確認は未完了。発明資料は公開Issueや外部ログに貼らない。

## 直近の検証範囲

実験08で物理系7件合格。Linux x86_64、CLAPは44.1・48・88.2・96・176.4・192 kHzで発音と初期化を検査。48 kHzで同一和音をCC64の0・64・127で各2.4秒ずつ入力し、VST3とCLAPで計345,600フレームの出力が一致。5773サンプルでペダルを操作、6037サンプルで無操作との差が発生、最初の離鍵は18713。時間と音量の差を実機の精度と混同しない。

実験08のVOLUND簡易検査は23項目中11合格、0不合格、12未実施。公式バリデータ、市販DAW、Windows、macOS、iOS、リアルタイム期限、全128値は未確認。移管後は設定検査で7項目中5合格、0不合格。未実施は他製品との照合とAAX。移管作業で実験08の全音声試験を繰り返したわけではない。

## 検査の再現

Rust 1.101.0、[VOLUND 0.1.0の参照コミット](https://github.com/kajisho5/volund/tree/afdc4ca5699f507e753d9b36fca50eb5db9c49af)。物理系だけならルートREADMEのコマンドで進められる。プラグインでは固定コミットからビルドしたvolundをPATHに用意する。ルートでcargo buildを直接実行しても製品設定は生成されない。Linux上でPython 3とNumPyを使用。

```sh
cd instruments/piano/nocturne-lab
volund docs guide --lang ja
volund check --lang ja
volund forge --no-window --lang ja
volund temper --quick --lang ja --json
cd ..
mkdir -p results
rustc --edition=2024 -O tools/record.rs -o nocturne-lab/build/check-clap
nocturne-lab/build/check-clap
sh tools/test-vst.sh
python3 tools/analyze.py
```

VST3ホストはCLAP録音の results/host.f32 を読むので順番を守る。試聴は results/Pedal.wav。出力はGitの管理外。結果を残すときは新しい実験番号と版でDriveに保存する。

## 研究の原本と戻し方

- [研究の入口](https://docs.google.com/document/d/1zbby0ZwS2jV-YGgX2t5OaTS5j5t5DnN_z6viVf4jcAo) ／ [作業一覧](https://docs.google.com/document/d/16WKKk3MjFtwOsy6SR50SoQam0Q3N-7Wb95S11Wv7_g0) ／ [日誌](https://docs.google.com/document/d/1wZTSmwMwCm6988zX-qqsGKxGU88H4_rLKhHaWPGh4W4)
- [発明候補](https://docs.google.com/document/d/1elJ1_R9teZYvgZH8LUwzgrcgT4TbJkNluC4APiuxk5g) ／ [先行技術](https://docs.google.com/document/d/1vTNoqp8NQS2YFPDSTkHBVUlxZcXFUCAI0B8jHvBvFg4) ／ [比較実験](https://drive.google.com/drive/folders/1rT8zqXiiEr1hoOoIVyRSJkQp_l_Plq4h)
- [実験05](https://drive.google.com/file/d/1_wKfpmmLHhFK_ISzk0ddk_n6TNy36jI7/view?usp=drivesdk) はRust移植とC++基準。[実験06](https://drive.google.com/file/d/1M1OsVAdUbKcjViZ0MkAetuQkrDVYlDKl/view?usp=drivesdk) は本人限定プレイヤーの原本。[試聴ページ](https://nocturne-88-keys-jp.orangefly131.chatgpt.site/music.html) の音源は実験05系。I-019のiPhone実機確認は別件。
- [実験07](https://drive.google.com/file/d/10hqHaFZxrBBAYgKuxrL5ZC6xZvp1VQXU/view?usp=drivesdk) は標準VOLUND接続。[実験08](https://drive.google.com/file/d/1AEckRpkyAhTcJ6v7ThgrjKBYspXWEfNp/view?usp=drivesdk) は現在の根拠、試聴、測定結果。巻き戻し確認は別フォルダで展開し、既存の履歴と音声は残す。実験07・08のプラグインIDは同一。
- CHG-030は実験08のソースと実験05の参照実装を取り込み、フォルダの相対位置を保って楽器単位に整理した。初回取り込みは db28167、整理は 7f270a1。GitHubに取り込む場合は所有者と非公開設定を確認し、既存履歴があれば上書きせず照合する。保存場所と直近の同期結果はDriveのHANDOFF末尾を参照。

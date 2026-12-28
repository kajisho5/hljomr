# HLJOMR 引き継ぎ

2026年12月28日 JST ｜ CHG-032 ｜ I-018 ｜ EXP-PNO-09 v1.0

## ここから再開

次は **CC120で止める範囲の決定**。移管完了 CHG-031 の main は 8bf455f。研究ブランチ research/i018-cut-bypass の a5ea905 でバイパスを修正し、50e32dc で検査の終了処理を変更。現在のHEAD、差分、PRとDriveの [現在地](https://docs.google.com/document/d/1NBMi1phdTZTxZNqJPDoxw7yEQ5WUJgySgnHsZq7FHww)・[変更履歴](https://docs.google.com/document/d/1HphEm7K1fZt75qIizybrdJ4W9kxv0w9ldIb_xPNdqUw) の末尾を照合する。次の実験番号も確認する。

- [設計書](../instruments/piano/nocturne-lab/DESIGN.md) と [入力](../instruments/piano/tools/transitions.rs) を参照。パスは原則 instruments/piano/ から。VOLUND [#94](https://github.com/kajisho5/volund/issues/94)・[#95](https://github.com/kajisho5/volund/issues/95) はOpen。[#96](https://github.com/kajisho5/volund/issues/96) に復帰不良、[#97](https://github.com/kajisho5/volund/issues/97) に強制消音の通知不足を報告した。公開版への実装は未反映。
- CC120が来ても private-core/src/runtime/keys.rs では指がゼロなら通知なし、保持中は通常の離鍵になる。nocturne-lab/src/lib.rs の held は最後の指で physics/src/lib.rs の note_off を呼ぶだけ。CC64は engine.rs のチャンネル最大値で独立している。#94・#97が実装されたら時刻、チャンネル、鍵の範囲、標準の離鍵保留と独自保持の重複を確認。
- 候補は対象チャンネルだけの打撃予約・保持を消し共有振動を残す方法と、他の指がない弦も止めて響板は残す方法。前者は残音を止め切れず、後者は離鍵済みの弦の帰属と他チャンネルからの共鳴を区別する必要がある。全鍵初期化は他の演奏も消すため見送った。仕様決定後、通常離鍵・CC121・他チャンネルの保持・全リセットとの区別を失敗する検査にしてから変更する。

## 実験09の結果

Linux x86_64、48 kHz、実CLAPとVST3、64・97フレーム分割。17条件それぞれ32,768フレーム。形式・分割間で全波形が一致。記載時刻は先頭を0とするサンプル番号。

|入力|実測と判断|
|---|---|
|全踏み、257打鍵、4871離鍵、8192 CC120|CC120なしと再打鍵後も一致。18013の再打鍵までのRMSは−50.33 dBFS。再打鍵なしとの差は18599から。再打鍵しない場合、32767でも絶対値10⁻⁵超。約512 msの窓で消音を確認できず。保持中のCC120は通常離鍵と一致|
|2チャンネルで同鍵、片側にCC120|同じ指を通常離鍵する場合と一致。9551に同じ側へCC121。残る側の深さ64を省いた対照との差は10939から。もう片方の指を12517に離すか保持するかで12528から差。出力は共有響板の合成音で寄与の分離は未確認|
|8192バイパス、13903解除、18013再打鍵、22031離鍵|修正前は再打鍵ピーク0で検査失敗。修正後は途中でペダルを離す場合も踏み続ける場合も、復帰から再打鍵まで無音。18595で発音、ピーク0.03493558、離鍵後まで新規打鍵と一致。復帰後のCC64再送はなし|
|CC121・ホスト初期化|CC121はCC64=0と一致し、同時離鍵した対照と8589から差。初期化後は無音で次の打鍵は新規打鍵と一致。VST3は処理の停止・再開を使用|

private-core/src/runtime/frame.rs で待機残数を減らした後に更新要否を判定すると、最終区間でフェードが止まった。減算前の待機状態で次の更新を予約。音源側の二重フェードを避けた。変化はバイパス2条件のみ。既存の345,600フレームも修正前後で一致。物理7件合格、設定5合格・0不合格・2未実施。ホスト依存のビルド先を変えて sccache のRustキャッシュヒット1件を確認。速度の比較はしていない。

VOLUND簡易検査は前後とも23項目中11合格・1不合格・11未実施。S16が両形式とも600秒でタイムアウトし、検査報告は前後で一致。同じ引数でS16ホスト単独実行を完了すると、両形式ともリプレイ対象外で未実施。通常検査の失敗は維持し、[#95に追記](https://github.com/kajisho5/volund/issues/95#issuecomment-8139392735)。未実施はAAX・製品重複・過去版の記録・録音・ボタン・MPE・音符出力・画面・CLAP公式検査関連。市販DAW、他OS、実機は未確認。戻す場合は別作業ツリーで8bf455fを復元。バイパス修正だけの比較は frame.rs を8bf455f版に戻して同じ入力を使用。

本人指定で既存履歴を含め公開を試みたが、GitHub連携の設定変更は403。作業時点ではPrivate。次回は実際の状態を照合する。Driveの共有設定は維持。

## 構成と判断の理由

- HLJOMR（ヒョームル）は研究全体の仮称。複数の楽器でコード、検査、記録を同時に更新できるよう非公開リポジトリを一つにした。現時点でコードを移した音源はピアノのみ。アクセス権、配布契約、リリース周期が別になる音源は独立を検討する。過去の弦・スネア実験はDriveで保存。
- 実験05のRustを継続。C++の参照実装2本と固定入力12件、基準波形1件を維持。fixture用の事前入力モデルとリアルタイム打鍵用の Piano::keyboard は区別する。実験04のFTLCは調査用。Cargo と sccache 0.23.0 を採用。内部は rustc、VOLUNDのリンクは rust-lld。bin と cdylib は今回のキャッシュ対象外。moldは保留。
- 88鍵に等価弦各1本。響板9モードと支持系を共有。打撃の準備は12 ms。ダンパー付き68鍵、高音20鍵は常時開放の想定。1鍵につき16チャンネルの指を管理し、共通ペダルはCC64のチャンネル最大値で制御。物理系の深さは0〜1。全行程の踏み込み45 ms、戻り58 msは仮設定。
- VOLUNDの生成コードを private-core に固定。公開版の二値ペダルと離鍵保留では未打鍵弦への影響を扱えないため、専用経路を選択できるようにした。実験08の変更は src/effect.rs、src/formats/vst3.rs、src/runtime/{core,engine,keys}.rs の5ファイル。実験09で src/runtime/frame.rs を追加変更。forgeが再生成する build/volund は依存先ではない。公開版への移植と試聴サイトへの反映は未実施。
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
cd ..
sh tools/verify.sh
```

スクリプトは設定、構築、簡易検査、ホスト構築、CLAP、VST3、既存分析と実験09の順。簡易検査の失敗は最後に終了コードで返す。フォルダを跨ぐキャッシュ再利用の確認には sccache --show-stats を使う。

VST3ホストはCLAP録音の results/host.f32 を読むので順番を守る。試聴は results/Pedal.wav。出力はGitの管理外。結果を残すときは新しい実験番号と版でDriveに保存する。

## 研究の原本と戻し方

- [研究の入口](https://docs.google.com/document/d/1zbby0ZwS2jV-YGgX2t5OaTS5j5t5DnN_z6viVf4jcAo) ／ [作業一覧](https://docs.google.com/document/d/16WKKk3MjFtwOsy6SR50SoQam0Q3N-7Wb95S11Wv7_g0) ／ [日誌](https://docs.google.com/document/d/1wZTSmwMwCm6988zX-qqsGKxGU88H4_rLKhHaWPGh4W4)
- [発明候補](https://docs.google.com/document/d/1elJ1_R9teZYvgZH8LUwzgrcgT4TbJkNluC4APiuxk5g) ／ [先行技術](https://docs.google.com/document/d/1vTNoqp8NQS2YFPDSTkHBVUlxZcXFUCAI0B8jHvBvFg4) ／ [比較実験](https://drive.google.com/drive/folders/1rT8zqXiiEr1hoOoIVyRSJkQp_l_Plq4h)
- [実験05](https://drive.google.com/file/d/1_wKfpmmLHhFK_ISzk0ddk_n6TNy36jI7/view?usp=drivesdk) はRust移植とC++基準。[実験06](https://drive.google.com/file/d/1M1OsVAdUbKcjViZ0MkAetuQkrDVYlDKl/view?usp=drivesdk) は本人限定プレイヤーの原本。[試聴ページ](https://nocturne-88-keys-jp.orangefly131.chatgpt.site/music.html) の音源は実験05系。I-019のiPhone実機確認は別件。
- [実験07](https://drive.google.com/file/d/10hqHaFZxrBBAYgKuxrL5ZC6xZvp1VQXU/view?usp=drivesdk) は標準VOLUND接続。[実験08](https://drive.google.com/file/d/1AEckRpkyAhTcJ6v7ThgrjKBYspXWEfNp/view?usp=drivesdk) は物理系の根拠、試聴、測定結果。[実験09](https://drive.google.com/file/d/1XnqsvPl90GiDhUjIH-NMV5dHmTuxSWel/view?usp=drivesdk) に修正前後の出力と試聴、ソース、検査記録を保存。巻き戻し確認は別フォルダで展開し、既存の履歴と音声は残す。実験07・08のプラグインIDは同一。
- CHG-030は実験08のソースと実験05の参照実装を取り込み、フォルダの相対位置を保って楽器単位に整理した。初回取り込みは db28167、整理は 7f270a1。CHG-031でGitHubに移管済み。古い復元用ZIPで上書きしない。保存場所と直近の同期結果はDriveのHANDOFF末尾を参照。

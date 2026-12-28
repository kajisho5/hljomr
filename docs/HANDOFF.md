# HLJOMR 引き継ぎ

2026年12月28日 JST ｜ CHG-033 ｜ I-018 ｜ EXP-PNO-10 v1.0

## ここから再開

**次はCC120で共有響板の残響をどこまで消すかの比較**。実験09の [PR #1](https://github.com/kajisho5/hljomr/pull/1) の先端354f2e4から研究ブランチ `research/i018-channel-cut` を分けた。試作84a012f。mainへの統合は未実施。GitHubの kajisho5/hljomr は所有者による変更後にPublicを確認。Driveの共有設定は維持。

最初にHEAD・差分・PRとDriveの [現在地](https://docs.google.com/document/d/1NBMi1phdTZTxZNqJPDoxw7yEQ5WUJgySgnHsZq7FHww)・[変更履歴](https://docs.google.com/document/d/1HphEm7K1fZt75qIizybrdJ4W9kxv0w9ldIb_xPNdqUw) の末尾を照合し、次の実験番号を確認する。[設計書](../instruments/piano/nocturne-lab/DESIGN.md) と [入力](../instruments/piano/tools/transitions.rs) を参照。パスは原則 instruments/piano/ から。VOLUND [#94](https://github.com/kajisho5/volund/issues/94)・[#95](https://github.com/kajisho5/volund/issues/95)・[#96](https://github.com/kajisho5/volund/issues/96)・[#97](https://github.com/kajisho5/volund/issues/97) は確認時Open。公開版に移行するときは離鍵とCC120が二重処理されないようにする。

## 実験10の結果

- 実験09は離鍵済みの鍵へのCC120が通知されず、全踏みのとき操作なしと一致。追加検査で失敗を確認。private-coreの事前確保した通知列に通常の指の解除に続けてCutを入れた。音声スレッドで新たな確保はしない。最後の打撃元と指の保持を別管理し、別の指が残るときは予約打撃を取り消し弦を保持する。保持がなければ対象弦だけ120 ms、全閉相当の減衰を追加。再打鍵と初期化で解除する。共有響板・支持系・ペダルはリセットしない。
- 代案の変位と速度の即時消去は中央ドのピークが通常離鍵0.011355から0.030269に上昇したため棄却。全閉相当の試作は0.011758。過渡音検査の上限は今回の条件で通常離鍵の1.1倍。実機の閾値ではない。
- 48 kHz、64と97フレーム、実CLAP・VST3で35条件が一致。実験09から変わったのはcut・held_cut・tailのみ。既存和音345,600フレームは不変。別の指が保持、打撃元の交代、CC120連続送信、CC123、別鍵の打撃待ち、CC120直後の同時刻再打鍵も検査。MIDI 36では8192で内部f64に差が生じ、f32出力の最初の差は丸めにより8194。
- 物理系9件合格。CC120後100〜120 msの弦の平均運動エネルギーは通常離鍵比でMIDI 21・36・60・72・96・108の順に−18.50、−20.55、−18.08、−25.45、−18.90、−18.84 dB。再打鍵しないときの出力RMS（22031〜32767）はMIDI 36で−36.62→−46.13、60で−55.40→−59.01、108で−68.020→−68.022 dBFS。中央ドは最初の約205 msで−50.33→−50.31 dBFS。約512 msの観測末尾でも残音あり。全出力の即時消音は未達。
- 設定5合格・0不合格・2未実施。固定版VOLUNDのrelease CLIで簡易検査は11合格・1不合格・11未実施。S16は両形式で600秒の時間切れ（#95）。単独での対象外確認は前回のみ。R01の確保は両形式とも0回。画面無効時の既存警告3件あり。ホストから辿る既存CLAP ABIには整形差分があるため、変更したホストを個別にrustfmtで確認。
- 未確認は他チャンネルの離鍵済み残響の帰属、3チャンネル以上の同鍵連打、全88鍵・各深さでのCC120、実機・市販DAWと聴感。次は別チャンネルの離鍵後に長い残響がある例を対照に、独奏停止時だけ短く全体を消音する案と今回の方式を比較する。保持ビットがゼロでも独奏と決めない。戻す場合は別作業ツリーで354f2e4を復元する。[実験10の測定と試聴](https://drive.google.com/file/d/1AqLlttbArCp8W5YDKHUuQ6TlAXhPx8SW/view?usp=drivesdk) はCC120.wavに実験09、棄却案、試作の順で収録。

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

実験09時点では非公開。その後の状態は冒頭を参照。

## 構成と判断の理由

- HLJOMR（ヒョームル）は研究全体の仮称。複数の楽器でコード、検査、記録を同時に更新できるよう非公開リポジトリを一つにした。現時点でコードを移した音源はピアノのみ。アクセス権、配布契約、リリース周期が別になる音源は独立を検討する。過去の弦・スネア実験はDriveで保存。
- 実験05のRustを継続。C++の参照実装2本と固定入力12件、基準波形1件を維持。fixture用の事前入力モデルとリアルタイム打鍵用の Piano::keyboard は区別する。実験04のFTLCは調査用。Cargo と sccache 0.23.0 を採用。内部は rustc、VOLUNDのリンクは rust-lld。bin と cdylib は今回のキャッシュ対象外。moldは保留。
- 88鍵に等価弦各1本。響板9モードと支持系を共有。打撃の準備は12 ms。ダンパー付き68鍵、高音20鍵は常時開放の想定。1鍵につき16チャンネルの指を管理し、共通ペダルはCC64のチャンネル最大値で制御。物理系の深さは0〜1。全行程の踏み込み45 ms、戻り58 msは仮設定。
- VOLUNDの生成コードを private-core に固定。公開版の二値ペダルと離鍵保留では未打鍵弦への影響を扱えないため、専用経路を選択できるようにした。実験08の変更は src/effect.rs、src/formats/vst3.rs、src/runtime/{core,engine,keys}.rs の5ファイル。実験09で src/runtime/frame.rs を追加変更。実験10では effect.rs と runtime/{core,engine}.rs にCut通知を追加した。forgeが再生成する build/volund は依存先ではない。公開版への移植と試聴サイトへの反映は未実施。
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

スクリプトは設定、構築、簡易検査、ホスト構築、CLAP、VST3、既存分析と実験09・10の順。簡易検査の失敗は最後に終了コードで返す。フォルダを跨ぐキャッシュ再利用の確認には sccache --show-stats を使う。

VST3ホストはCLAP録音の results/host.f32 を読むので順番を守る。試聴は results/Pedal.wav。出力はGitの管理外。結果を残すときは新しい実験番号と版でDriveに保存する。

## 研究の原本と戻し方

- [研究の入口](https://docs.google.com/document/d/1zbby0ZwS2jV-YGgX2t5OaTS5j5t5DnN_z6viVf4jcAo) ／ [作業一覧](https://docs.google.com/document/d/16WKKk3MjFtwOsy6SR50SoQam0Q3N-7Wb95S11Wv7_g0) ／ [日誌](https://docs.google.com/document/d/1wZTSmwMwCm6988zX-qqsGKxGU88H4_rLKhHaWPGh4W4)
- [発明候補](https://docs.google.com/document/d/1elJ1_R9teZYvgZH8LUwzgrcgT4TbJkNluC4APiuxk5g) ／ [先行技術](https://docs.google.com/document/d/1vTNoqp8NQS2YFPDSTkHBVUlxZcXFUCAI0B8jHvBvFg4) ／ [比較実験](https://drive.google.com/drive/folders/1rT8zqXiiEr1hoOoIVyRSJkQp_l_Plq4h)
- [実験05](https://drive.google.com/file/d/1_wKfpmmLHhFK_ISzk0ddk_n6TNy36jI7/view?usp=drivesdk) はRust移植とC++基準。[実験06](https://drive.google.com/file/d/1M1OsVAdUbKcjViZ0MkAetuQkrDVYlDKl/view?usp=drivesdk) は本人限定プレイヤーの原本。[試聴ページ](https://nocturne-88-keys-jp.orangefly131.chatgpt.site/music.html) の音源は実験05系。I-019のiPhone実機確認は別件。
- [実験07](https://drive.google.com/file/d/10hqHaFZxrBBAYgKuxrL5ZC6xZvp1VQXU/view?usp=drivesdk) は標準VOLUND接続。[実験08](https://drive.google.com/file/d/1AEckRpkyAhTcJ6v7ThgrjKBYspXWEfNp/view?usp=drivesdk) は物理系の根拠、試聴、測定結果。[実験09](https://drive.google.com/file/d/1XnqsvPl90GiDhUjIH-NMV5dHmTuxSWel/view?usp=drivesdk) に修正前後の出力と試聴、ソース、検査記録を保存。巻き戻し確認は別フォルダで展開し、既存の履歴と音声は残す。実験07・08のプラグインIDは同一。
- CHG-030は実験08のソースと実験05の参照実装を取り込み、フォルダの相対位置を保って楽器単位に整理した。初回取り込みは db28167、整理は 7f270a1。CHG-031でGitHubに移管済み。古い復元用ZIPで上書きしない。保存場所と直近の同期結果はDriveのHANDOFF末尾を参照。

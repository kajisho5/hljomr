# Nocturne Response 0.2.0 (research build)

[Public release 0.1.0](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0) · [Release DOI](https://doi.org/10.5281/zenodo.25822864) · [Mac signing evidence](MAC-SIGNING.md) · [English research guide](../../../docs/disclosure/I-067/)

HLJOMR の研究版ピアノ。VOLUND で製作。88鍵の物理モデルに MIDI ノートと連続ペダル CC64 を入力できます。ソステヌートとソフトはホストの Sostenuto と Soft pedal パラメーターを使用してください。CC66・67 の直接入力はサポートしていません。初期音色は Stage。従来の Concert、Study と異なる識別子で、既存セッションは維持されます。

本版は公開判定を保留した試験用です。[正式版 0.1.0](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0) と同じIDのため、別のテスト環境を使用し、運用中の音源を上書きしないでください。B4の過減衰があるため、まずPairで比較してください。GitHub ActionsのOS別の試験用ZIPは、同名の .sha256 と照合して展開します。Windows x64 と Linux x64 は VST3 / CLAP、Mac は Intel と Apple Silicon 共通の VST3 / CLAP / AU。AAX・LV2 は含みません。通常のCIのmacOS版はアドホック署名のみ、Windows版は未署名です。Runwayで作成した[0.2.0検証用DMG](MAC-SIGNING.md)はDeveloper ID署名・Apple公証済みです。配布中の0.1.0のMac版ZIPはアドホック署名で、公証対象は別のビルドです。検証用DMGではTEST-MAC.txtを参照してください。OS によっては読み込みを拒否することがあります。

## セットアップ

DAW を閉じてから [自動更新の導入手順](updater/README.md)に従います。初期状態はオフです。Windows では ZIP を展開したフォルダーで `py -3 -I updater/update.py enable vst3 clap` を実行すると、インストールと次回ログインからの自動更新を有効にできます。Python 3.10 以上が必要です。手動で使う場合は下の場所に希望の形式をディレクトリごと置きます。DAW でプラグインを再スキャンし、インストゥルメントとして読み込んでください。

| OS | VST3 | CLAP | AU |
| --- | --- | --- | --- |
| Windows | %LOCALAPPDATA%\Programs\Common\VST3 | %LOCALAPPDATA%\Programs\Common\CLAP | — |
| Linux | ~/.vst3 | ~/.clap | — |
| macOS | ~/Library/Audio/Plug-Ins/VST3 | ~/Library/Audio/Plug-Ins/CLAP | ~/Library/Audio/Plug-Ins/Components |

## 0.2.0 の比較方法

今回の試作を聴くには再生を停止して Voicing を Stage または Player、Resonance を Pair に設定し、Body を切り替えます。Classic は前回のPair、Strings は第2・第3部分音の内部損失と第3部分音の弱い連成を変更し、Timber はさらに弦の上位部分音を放射します。Body の初期値は Classic。別の Voicing または Resonance では Body は効きません。

以前の0.2.0試験用ZIPと同じ版番号です。試験ZIP間の自動更新は行いません。別の検証用環境でホストを閉じてテストしてください。

既存のセッションと音色を維持するため、追加した Resonance の初期値は Off です。Voicing を Stage または Player にし、ホストの再生を停止して Resonance を切り替えます。ほかの7つの音色には影響しません。

- Off は 0.1.0 の従来音。旧版の状態を読み込むとこの設定になります。
- Pair は基音の中心を保ちながら複弦の周波数差を復元します。
- Coupled は複弦の差動損失、駒からの戻り、打弦位置ごとの胴の応答、ダンパー接触の時間分布を試す設定です。G♯4付近で最初の400 msと1秒後を別々に聴き比べてください。

0.1.0と同じ製品IDです。同一形式の新旧版を異なるフォルダーに重複して設置しないでください。旧版で開き直すと追加設定は使えません。

## 試奏

- Stage は打弦と止音で胴の振動を励起します。Player は同じ音源に左右の初期反射を加えます。Mono 合成ではこの反射は相殺されます。
- Original は1750、Even は1759、Refined は1761。Release は補助弦の制動、Touch は強弱、Room は初期反射、Balance は低中域と強打を試す Study の比較用音色です。
- Voicing と A4 の変更時には再準備が必要です。ホストの停止中に切り替えてください。最初は Microphone を Direct、Preamp を 0 に設定します。Direct は Nocturne の放射モデルから出る信号です。比較に使用した他社の音源や録音は一切含みません。
- 音色差が大きいので、音量に余裕を持たせて試してください。研究用途の初版で、すべての DAW、リアルタイム負荷、実ピアノとの同等性を保証するものではありません。

ソースからの再構築にはリポジトリ全体が必要です。VOLUND CLI 335d1e142cb676ce9213381e833356955d8b34fe を用意し、このディレクトリで `volund check`、`volund forge`、`volund temper --quick` を順に実行します。

44.1 / 48 / 88.2 / 96 / 176.4 / 192 kHz はネイティブ処理です。11.025 / 22.05 / 32 kHz は内部44.1 kHzから帯域制限変換を行います。音の立ち上がりの開始をレイテンシーとして申告します。変換時はフィルター中心まで約1.09 msあります。

# Nocturne Response 0.2.0 の自動更新

0.2.0 は試験候補です。正式な配信は0.1.0までです。試験用ZIPの自動更新を実環境に登録せず、以下は正式版用の操作手順として参照してください。

初期状態はオフです。ZIP を展開しただけでは登録も通信も行いません。自動更新が不要な場合はプラグインだけを手動で設置できます。更新プログラムは DAW の外で動き、音源の設定・MIDI・音声を送信しません。

## 最初の導入

[公式リリース](https://github.com/kajisho5/hljomr/releases)から自分の OS 用の ZIP を入手し、実行前に ZIP の SHA-256 を公式配布値と照合してください。初回は展開したフォルダの中身を信頼して導入します。開発ソース単体では導入できません。

DAW を閉じて ZIP をすべて展開し、展開先の `updater` が見えるフォルダで、通常ユーザーとして以下のいずれかを実行します。Python 3.10 以上の標準ライブラリを使います。ログイン時にも使える常設の Python を選んでください。

| 環境 | 初回の実行例 |
| --- | --- |
| Windows x64 | `py -3 -I updater/update.py enable vst3 clap` |
| macOS Intel / Apple Silicon | `python3 -I updater/update.py enable vst3 clap au` |
| Linux x64 | `python3 -I updater/update.py enable vst3 clap` |

使う形式だけを残してください。初回の省略時は VST3 のみです。指定したプラグインと更新スクリプトをユーザー領域にコピーし、次回のログインから自動確認します。VST3 と CLAP の設置場所は [Steinberg](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical%2BDocumentation/Locations%2BFormat/Plugin%2BLocations.html) と [CLAP](https://github.com/free-audio/clap/blob/main/include/clap/entry.h) のユーザー用パスです。

| 環境 | 設置先 | 更新プログラム・状態・バックアップ |
| --- | --- | --- |
| Windows | `%LOCALAPPDATA%\Programs\Common\` 内の `VST3` と `CLAP` | `%LOCALAPPDATA%\Nocturne Response` |
| macOS | `~/Library/Audio/Plug-Ins/` 内の `VST3`、`CLAP`、`Components` | `~/Library/Application Support/Nocturne Response` |
| Linux | `~/.vst3` と `~/.clap` | `~/.local/share/Nocturne Response` |

同じ場所に同じファイル構成と内容の製品があれば引き継ぎます。別の内容があれば停止します。システム全体に同じ製品を導入済みの場合、重複して読み込まれないよう、先に手動で整理してください。更新スクリプトの保存先とプラグインは同一ボリュームに置きます。

## 確認・停止・切り戻し

初回と同じフォルダで操作します。Windows では以下の `python3` を `py -3` に置き換えてください。展開先を削除した場合は、表の更新プログラムのフォルダに移り、`updater/update.py` を `update.py` に置き換えます。

| 操作 | コマンド |
| --- | --- |
| 現在の版、対象形式、自動更新の設定を表示 | `python3 -I updater/update.py status` |
| すぐに確認し、新しい正式版があれば適用 | `python3 -I updater/update.py check` |
| ログイン時の実行を解除して音源を残す | `python3 -I updater/update.py disable` |
| 直前の版に戻し、自動更新を停止 | `python3 -I updater/update.py rollback` |
| 初回と同じ形式で自動更新を再開 | `python3 -I updater/update.py enable` |

切り戻しは更新成功後の 1 世代分です。停止中も手動の `check` は更新を適用します。手動操作前に DAW を閉じ、更新後は必要に応じて再スキャンしてください。Windows で使用中のファイルがロックされている場合は、DAW を終了して再試行します。置き換え中の失敗時は元のファイルに戻します。強制終了で `pending.json` が残った場合は次回の実行時に復旧を試みます。手動でファイルを変更したために復旧できない場合は、状態フォルダとプラグインを保存したうえで、変更内容を確認してください。

## 仕組みと制約

- ログインごとに一度だけバックグラウンドで確認します。Windows は HKCU の Run 値と `pythonw.exe`、macOS はユーザーの LaunchAgents、Linux は XDG 対応デスクトップの autostart を使います。登録名は `com.seventh-well.nocturne-response.update` です。OS のログイン項目が無効な場合や Linux のデスクトップ環境が非対応の場合、自動実行されません。
- GitHub の公開 [Releases API](https://docs.github.com/en/rest/releases/releases) の先頭 100 件から、`nocturne-response-vX.Y.Z` の正式版を数値順で選びます。既存の版以下には自動で移行しません。通信に失敗した場合は次のログインまで待ちます。`last-check.txt` に前回の自動確認後の版またはエラーの種類を残します。
- 公式リポジトリの OS 別 ZIP だけを取得し、GitHub API の `digest` とバイト数を展開前に検証します。SHA-256 の欠落と不一致はどちらも停止します。信頼の前提は GitHub と配布リポジトリの管理権限です。独立した配布者署名の検証は行いません。
- ZIP は 96 MiB、展開後の合計は 256 MiB、最大 2,048 項目です。不正なパス・重複名・リンクを拒否し、登録した形式のプラグインのみを取り出します。更新用スクリプト自体は自動で差し替えません。
- macOS では実行権限を復元し、`codesign --verify --strict` でバンドルを確認します。アドホック署名には Developer ID や Apple の公証が含まれず、環境によっては OS が読み込みを制限します。保護機能や隔離属性の解除は行いません。

開発時のオフラインテストは製品フォルダで `python3 -B -m unittest discover -s updater` を実行します。GitHub 通信とログイン登録は模擬し、実際のプラグイン設置先は変更しません。

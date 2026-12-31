# Nocturne Response の Mac 署名と公証

2026年12月30日 JST ｜ CHG-212 ｜ I-062

Nocturne Response 0.2.0 研究版を macOS Universal の VST3・CLAP・AU で検証した。研究用 DMG の準備と正式な配信は独立している。正式版は 0.1.0 を維持。Grand のオフラインモデル、DSP、ID、プリセット、自動更新の既定値に変更はない。

## Which Mac download was signed?

| Artifact | Signature and verification |
| --- | --- |
| [Public 0.1.0 ZIP](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0) | Ad hoc code signatures on both slices of VST3, CLAP and AU. No Developer ID notarization for this distribution. |
| 0.2.0 research DMG built from 14a4337 | Runway used Developer ID Application. Apple accepted the submission. The DMG was stapled and Gatekeeper verified it on a second runner. |
| 0.2.0 research update ZIP from that DMG | Contains the same signed plugins. The notarization ticket was stapled to the DMG. |

Ordinary CI builds use ad hoc signing. The signed research build shares the public plugin IDs. Keep it in a separate test environment.

## 記録

|項目|結果|
|---|---|
|元のソース|[14a4337](https://github.com/kajisho5/hljomr/commit/14a4337d8c79cff415895fe5f72d16373b240911)|
|ビルド|[Runway mac-release 52761206213](https://github.com/kajisho5/runway/actions/runs/52761206213)。VOLUND 335d1e1、Rust 1.99.0。3形式すべて x86_64 と arm64 を確認|
|署名前|VOLUND check、forge、temper の簡易検査、低サンプルレートの CLAP、AU F03 と更新テストを実施。テスト時のアドホック署名を Runway で置き換えた|
|署名・公証|Developer ID Application、タイムスタンプ、Hardened Runtime。Apple Accepted。DMG のチケット添付・検証に成功|
|別の Mac ランナー|[検証 52761820528](https://github.com/kajisho5/hljomr/actions/runs/52761820528)。Gatekeeper が Notarized Developer ID と判定。DMG 上と更新後の3形式の署名・ID・バージョン・両アーキテクチャを確認|
|自動更新|正式 ZIP の 0.1.0 更新プログラムで 0.1.0 → 0.2.0 → 0.1.0。全形式の全ファイルを照合。切り戻し時に自動更新は無効。単体検査 11 件成功|
|署名後|[検証 52762236865](https://github.com/kajisho5/hljomr/actions/runs/52762236865)。再構成した ZIP は上記検証と同一ハッシュ。ZIP を再展開し、プラグインを再ビルドせずに VOLUND の CLAP・VST3 open/S03/S06 と AU F03（auval）に成功。DMG・ZIP の全26ファイルが一致。0.1.0 から3形式のバンドルIDと AU の type、subtype、manufacturer を維持|
|DMG SHA-256|17b957361184521a66fb501d262860cfe3e323228550f53c4421202e7d82c3d2|
|更新 ZIP SHA-256|45d353ebf354c96402690d297fc0ee76531bd54ba1e65c53d307aa3abfbe131e|

更新検査では一時的なホームディレクトリを使用。正式版 ZIP を取得し既知のハッシュで検証。更新が有効な状態を一時的に設定し、配信メタデータと ZIP 取得応答をメモリから与えた。ログイン時の起動登録、実配信、署名後の市販 DAW と Intel 実機の音出しは未検証。チケットを添付した対象は DMG。更新 ZIP は同じ署名済みプラグインを格納し、ZIP 自体へのチケット添付は行わない。実演データや認証情報は同梱しない。

## 再実行

[Runway の手動実行](https://github.com/kajisho5/runway/actions/workflows/mac-release.yml)で Mac の署名基盤を使う。[確認した版](https://github.com/kajisho5/runway/blob/60caa294ec281800bdf5c22aa93cdf89c1f3b04b/.github/workflows/mac-notarize.yml)ではビルド前に証明書を読み込む。実行前にビルド内容と依存先を確認し、対象の参照はレビュー済みの40桁のコミット ID に固定する。署名用 Secrets は HLJOMR に配布しない。Runway の main の内容が変わった際はワークフローの入力とステージング先を再確認する。

|入力|今回の値|
|---|---|
|repo|kajisho5/hljomr|
|ref|14a4337d8c79cff415895fe5f72d16373b240911|
|name|Nocturne-Response|
|version|0.2.0-research-14a4337|
|build|bash .github/response-mac.sh|
|products|instruments/piano/nocturne-response/build/Nocturne Response.vst3,instruments/piano/nocturne-response/build/Nocturne Response.clap,instruments/piano/nocturne-response/build/Nocturne Response.component|
|readme|instruments/piano/nocturne-response/TEST-MAC.txt|

1. Runway 成功後、Nocturne-Response-notarized から DMG を取得する。Apple の Accepted と添付・検証のログを確認し、DMG 自体の SHA-256 を計算する。
2. [.github/response-dmg.json](../../../.github/response-dmg.json) の run、runway、source、sha256 を実行番号、Runway の実行コミット、対象ソースのコミット、DMG のハッシュに更新する。研究ブランチ research/nocturne-runway-signing にプッシュすると[更新検証](../../../.github/workflows/response-notarized.yml)が開始する。Runway の成果物保管期間は30日。期限切れの場合は署名からやり直す。
3. 検査に成功した場合のみ、同じ3形式から作った更新 ZIP と SHA-256 が14日間 Actions の成果物に残る。正式リリースへのアップロードは行わない。次の版で更新プログラム自体に差が生じた場合は、0.1.0 の実装と現在の実装の違いを確認してから比較条件を再検討する。

## 戻し方

旧ビルドは従来の response.yml で利用できる。正式版のリリース、タグ、配信先と登録済み端末は今回変更していない。未導入の検証版に対して切り戻し操作は不要。配布用の署名鍵を変更せず、試験を止めるには再実行を停止する。

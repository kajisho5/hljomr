# 楽器の設計資料と公開履歴 / Instrument design disclosures

[100種類の索引](../../instruments/) · [計算式](../acoustics/) · [9つの編成例](../../ensembles/) · [初版のファイル一覧とSHA-256](I-054.sha256)

## I-054 初版

2026年12月31日 JST 作成。初版の対象は楽器一覧、各楽器の計算案と比較方法、共通の数式、編成例。ピアノとバイオリンには既存のコードがあります。ほかの98種類は未検証の提案です。ここで扱う物理モデルには公知の手法も含みます。実験の開始、実装、独自性、権利の成立を示す一覧ではありません。

各楽器のIDを索引から探し、個別の設計とリンク先の式を組み合わせて読めます。後から実装や変更を加えた場合は、対応するコミット、測定条件、結果、制約を分けて記録します。初版の照合用ファイルはそのまま残します。

### 版の確認

GitHubで[公開履歴](https://github.com/kajisho5/hljomr/commits/main/docs/disclosure/I-054.sha256)を開き、初版のコミットを選ぶと、その時点のファイルに移動できます。以下はリポジトリのルートから、手元の作業中ファイルを変えずに初版を照合する例です。mainの履歴が必要です。

```sh
rev=$(git log -1 --diff-filter=A --format=%H origin/main -- docs/disclosure/I-054.sha256)
test -n "$rev" || exit 1
dir=$(mktemp -d)
git archive "$rev" instruments ensembles docs/acoustics docs/disclosure | tar -x -C "$dir"
(cd "$dir" && sha256sum -c docs/disclosure/I-054.sha256)
```

SHA-256は内容の一致を調べるためのものです。Gitの作成日やハッシュだけで公衆がアクセスできた時刻は証明できません。公開時点を調べる際は、当時のリポジトリ公開範囲、公開PRやマージの日時、第三者による保存記録なども確認します。参照するときはブランチ名の代わりに当時のコミットを含むURLを使います。

### 特許との関係

日本の[特許法第29条](https://laws.e-gov.go.jp/law/334AC0000000121#Mp-At_29)は、出願前に電気通信回線を通じて公衆に利用可能になった発明を新規性等の判断対象に含めています。個別の請求項に対し、基準日までに具体的に何が開示されていたかの確認が必要です。音だけから読み取れない内部処理は、当時の数式、コード、入力条件、検証データを参照します。

公開によって将来の特許の拒絶や既存特許の無効が保証されることはありません。先に出願された技術、後の改良や組み合わせ、実施に必要な他者の権利は別途確認が必要です。公開は自分の出願にも影響し得ます。第30条の例外には条件があり、国によって扱いが異なります。この資料は個別の権利調査や法的判断を含みません。

### English

I-054 documents 100 instrument concepts, including follow-up work on two existing prototypes. Read each instrument page with the linked equations and test conditions. The SHA-256 manifest identifies the initial files. It does not certify when they became publicly accessible. Public disclosure may be relevant to prior art and to the author's own filings. Patentability and freedom to operate require separate assessments.

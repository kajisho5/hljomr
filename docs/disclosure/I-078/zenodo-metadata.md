# Zenodo metadata with Japanese text

[I-078](README.md) · [Japanese patent review](prior-art-jp.md) · 31 December 2026 JST

This page is written in Japanese for the record owner. It holds proposed text for three existing Zenodo records. Nothing has been submitted to Zenodo.

主要3レコードの説明とキーワードに日本語を足すための文面です。Zenodoへはまだ反映していません。反映は所有者が行います。

## 使い方

1. 各レコードのページを開き、ログインした状態で **Edit** を押す。
2. **Description** と **Keywords and subjects** を下の内容に合わせる。ほかの項目は変えない。
3. 内容を見直してから **Publish** を押す。新しいバージョンを作る **New version** は押さない。

元の文面は、2026年12月31日にDataCiteの公開登録情報から取得しました。Zenodo本体のページは、この作業環境から開けませんでした（403）。編集画面の表示が下の「既存」と違うときは、編集画面の文面を残し、日本語の段落だけを足してください。

## 1. コレクション

[10.5281/zenodo.25823373](https://doi.org/10.5281/zenodo.25823373) · [DataCite](https://api.datacite.org/dois/10.5281/zenodo.25823373)

### Description

既存の英語の後ろに日本語の段落を足した完成文です。引用方法の英文は、説明とは別の項目に登録されているため、ここには含めず、そのまま残します。

```text
Rust source, design notes and reproducible tests for 100 musical instruments. The piano and violin have separate engines. The other 98 instruments are single-note research models. Includes Nocturne Response research, an independent offline grand piano model and measurement tables.

【日本語の概要】100種類の楽器の音を、物理モデリング（楽器が音を出す仕組みを計算で再現する方法）で合成する、楽音合成の研究用Rustソースコードと設計資料、再現試験です。ピアノとバイオリンは専用エンジン、ほかの98種類は1音ずつ鳴らす研究モデルです。弓で弾く弦には往復する波を扱うウェーブガイド型のモデル、はじく弦・打撃で鳴る楽器・ピアノには固有振動を足し合わせるモーダル合成、管楽器とリード（簧）楽器には息の圧力に応じて発振する簡略モデルを使います。ピアノのモデルは、弦どうしの共鳴とダンパーによる消音を扱います。ピアノ音源Nocturne Responseの研究資料、独立したオフラインのグランドピアノモデル、測定表も収録しています。係数は実験値で、実物の楽器との校正は済んでいません。
```

### Keywords

既存（残す）

```text
physical modeling
musical acoustics
musical instruments
sound synthesis
Rust
```

追加する日本語（1行ずつ入力）

```text
物理モデリング
物理モデル音源
楽音合成
共鳴弦
ウェーブガイド
モーダル合成
簧
管体
打撃
消音
```

## 2. ピアノモデル

[10.5281/zenodo.25824796](https://doi.org/10.5281/zenodo.25824796) · [DataCite](https://api.datacite.org/dois/10.5281/zenodo.25824796)

### Description

```text
The piano physics example compares eight pairs of strikes with different hammer felt losses. This Rust source distribution includes reference measurements and model notes for Piano (PNO). The parameters are experimental. Source revision 2c99ceba216f56f7b630cd520fa674821410dced.

【日本語の概要】ピアノ（PNO）の物理モデルです。弦と響板の振動をモーダル合成（固有振動の足し合わせ）で計算し、ハンマーとダンパーの接触を加えたRustソースコードに、基準の測定値とモデルの説明を付けています。付属の例では、ハンマーのフェルトの損失を変えた8組の打弦を比較します。弦と響板の結合、ほかの弦につられて鳴る共鳴弦、ダンパーによる消音を扱います。係数は実験値です。
```

### Keywords

既存（残す）

```text
physical modeling
musical acoustics
Piano
Rust
HLJOMR
```

追加する日本語（1行ずつ入力）

```text
物理モデリング
物理モデル音源
楽音合成
ピアノ
共鳴弦
モーダル合成
打撃
消音
```

「ウェーブガイド」は入れていません。登録されたソースのピアノは固有振動で計算し、ウェーブガイドを使っていないためです。

## 3. Nocturne Response 0.1.0

[10.5281/zenodo.25822864](https://doi.org/10.5281/zenodo.25822864) · [DataCite](https://api.datacite.org/dois/10.5281/zenodo.25822864)

このレコードの説明は、もともと日本語です。英語の説明はありません。リンク、表、見出しを含む長い文面なので、既存の文面を消さずに、次の段落だけを**先頭に足す**のが安全です。

### Description（先頭に足す段落）

```text
【概要】Nocturne Response 0.1.0は、88鍵の物理モデルで楽音合成を行うピアノ音源プラグイン（VST3・CLAP・AU）の研究用リリースです。録音の再生ではなく、弦と響板の振動をモーダル合成（固有振動の足し合わせ）で計算し、ハンマーによる打弦、共鳴弦、ペダル操作と離鍵による消音を扱います。
```

### Keywords

既存のキーワードは登録されていません。

追加する日本語（1行ずつ入力）

```text
物理モデリング
物理モデル音源
楽音合成
ピアノ音源
共鳴弦
モーダル合成
打撃
消音
```

「ウェーブガイド」は、ピアノモデルと同じ理由で入れていません。

### Description（足した後の完成文）

全体を貼り直す場合に使います。GitHubの表示画面から選択してコピーすると、見出しとリンクも一緒に写ります。段落の後ろは、[リリース本文](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0)のままです。

---

【概要】Nocturne Response 0.1.0は、88鍵の物理モデルで楽音合成を行うピアノ音源プラグイン（VST3・CLAP・AU）の研究用リリースです。録音の再生ではなく、弦と響板の振動をモーダル合成（固有振動の足し合わせ）で計算し、ハンマーによる打弦、共鳴弦、ペダル操作と離鍵による消音を扱います。

#### 88鍵の物理モデルを使ったピアノ音源

Nocturne Response の研究初版です。既存の Concert / Study と別の識別子で読み込めます。音源本体はオフラインで動作します。

- **Stage** では補助弦の止音、低中音の第2倍音の減衰、強打時の接触分布を調整しました。打弦とダンパー接触による胴の振動を10個のモードで表現します。
- **Player** では左右に初期反射を加えます。Voicing から比較用の Original（1750）、Even（1759）、Refined（1761）、Release、Touch、Room、Balance も選べます。
- 低中音の離鍵後に基音が突出する現象を軽減しました。長音の基音の持続、ハーフペダル、強打時の高域と鍵間のばらつきは引き続き研究中です。

##### ダウンロードと導入

OS に合う ZIP と同名の .sha256 を選び、ハッシュを確認して ZIP 全体を展開してください。Source code は開発用です。

| OS | ファイル名末尾 | 収録形式 |
| --- | --- | --- |
| Windows x64 | windows-x64.zip | VST3、CLAP |
| macOS Apple Silicon / Intel | macos-universal.zip | AU、VST3、CLAP |
| Linux x64 | linux-x64.zip | VST3、CLAP |

DAW を閉じてから導入します。手動の場合は展開した README.md の手順でプラグインを配置し、DAW で再スキャンしてください。自動更新を希望する場合は最初から以下の方法で導入できます。手動設置と重複しないようにしてください。

##### 自動更新を有効にする場合

Python 3.10 以上を使います。展開したフォルダーで以下のうち1つを実行すると、選択した形式をユーザー領域に設置し、次回のログインから正式版を自動確認します。不要な形式はコマンドから省けます。初期状態はオフです。

- Windows　`py -3 -I updater/update.py enable vst3 clap`
- macOS　`python3 -I updater/update.py enable vst3 clap au`
- Linux　`python3 -I updater/update.py enable vst3 clap`

更新は DAW の外で実行し、GitHub API が示す SHA-256 とサイズの一致を確認します。更新後は1世代分の切り戻しができます。独立した配布者署名の確認はありません。[停止・復元・制約](https://github.com/kajisho5/hljomr/blob/nocturne-response-v0.1.0/instruments/piano/nocturne-response/updater/README.md)もご覧ください。

##### 検証範囲

[VOLUND による3環境のビルドと検査](https://github.com/kajisho5/hljomr/actions/runs/52680698221)に加え、Windows VST3で試奏・測定しました。Mac はアドホック署名で Apple 公証なし、Windows は未署名です。環境によっては OS が読み込みを制限します。全 DAW の互換性や実機でのログイン時更新は未確認です。

[音響実験と測定データ](https://github.com/kajisho5/hljomr/blob/nocturne-response-v0.1.0/instruments/piano/nocturne-response/DESIGN.md) · [ビルドと使い方](https://github.com/kajisho5/hljomr/blob/nocturne-response-v0.1.0/instruments/piano/nocturne-response/README.md)

##### 公開版の照合記録

- [物理モデルの回帰試験](https://github.com/kajisho5/hljomr/actions/runs/52680698174)と[配布検査](https://github.com/kajisho5/hljomr/actions/runs/52680698221)はいずれも 98561fc で成功。Windows の配布 VST3 で Stage、Player、Balance、Original、Refined の48秒演奏を再計算し、それぞれの比較用データと全標本が一致しました。
- 更新スクリプトで公開された3環境の ZIP を取得し、GitHub の SHA-256 と照合しました。Windows では一時フォルダーの模擬旧版から 0.1.0 への更新、同版の再確認、1世代の復元を確認しました。ログイン登録は模擬し、実際の公開版どうしの更新は次版の検証対象です。
- 48 kHz の Windows VST3 でペダルを踏んだ16音同時打鍵と追加打鍵を処理しました。初期化後638ブロックずつの Stage の99パーセンタイルは128標本で0.744 ms、480標本で2.337 ms。これは単一環境のオフライン計測です。

---

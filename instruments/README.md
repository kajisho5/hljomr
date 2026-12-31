# 楽器一覧 / Instrument catalog

[HLJOMR](../README.md) · [編成例 / Ensembles](../ensembles/) · [計算手順](../docs/acoustics/) · [公開記録](../docs/disclosure/)

初版は100種類。ピアノとバイオリンの2種類に音源コードがあります。ほかの98種類は設計段階です。分類は探しやすさを優先し、同じ楽器を複数の編成から参照できます。

The first edition covers 100 instruments. Piano and violin have working prototypes. The other 98 entries are design proposals. Each page gives a physical model, a controlled experiment and a link to the underlying equations.

## 研究の始め方

1. 楽器の設計を開き、既存実装と未検証の仮説を確認します。識別子は実験番号の接頭辞です。実験の開始時に既存の番号と重複しない連番を付けます。
2. 新規楽器では対象フォルダで `cargo init --lib --vcs none --name hljomr-cello` のように楽器名を置き換えて開始できます。既存の設計書は保持します。Cargo.toml の license は Apache-2.0、publish は false とします。
3. `src/lib.rs` で1音の励振から解放までを計算し、`tests/` で制御入力と出力を検査します。`examples/` に再現手順、`study/` に測定条件と数値を残せます。音声やバイナリは公開ツリーに含めません。
4. 実装後は一覧の段階と設計書にコードと結果へのリンクを加えます。複数の楽器で共通の要件が確認できた場合に共通化を検討します。

## 擦弦楽器 / Bowed strings

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [バイオリン / Violin](violin/PLAN.md) | VLN | 試作あり / Prototype |
| [ビオラ / Viola](viola/DESIGN.md) | VLA | 設計案 / Proposed |
| [チェロ / Cello](cello/DESIGN.md) | VCL | 設計案 / Proposed |
| [コントラバス / Double bass](double-bass/DESIGN.md) | DBS | 設計案 / Proposed |
| [ヴィオラ・ダ・ガンバ / Viola da gamba](viola-da-gamba/DESIGN.md) | VDG | 設計案 / Proposed |
| [二胡 / Erhu](erhu/DESIGN.md) | ERH | 設計案 / Proposed |

## 撥弦楽器・ギター / Plucked strings and guitars

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [ハープ / Concert harp](harp/DESIGN.md) | HRP | 設計案 / Proposed |
| [クラシックギター / Classical guitar](classical-guitar/DESIGN.md) | CGT | 設計案 / Proposed |
| [スチール弦アコースティックギター / Steel-string acoustic guitar](acoustic-guitar/DESIGN.md) | AGT | 設計案 / Proposed |
| [エレキギター / Electric guitar](electric-guitar/DESIGN.md) | EGT | 設計案 / Proposed |
| [エレキベース / Electric bass](electric-bass/DESIGN.md) | EBS | 設計案 / Proposed |
| [ウクレレ / Ukulele](ukulele/DESIGN.md) | UKE | 設計案 / Proposed |
| [マンドリン / Mandolin](mandolin/DESIGN.md) | MDL | 設計案 / Proposed |
| [バンジョー / Banjo](banjo/DESIGN.md) | BNJ | 設計案 / Proposed |
| [リュート / Lute](lute/DESIGN.md) | LUT | 設計案 / Proposed |
| [ウード / Oud](oud/DESIGN.md) | OUD | 設計案 / Proposed |
| [シタール / Sitar](sitar/DESIGN.md) | SIT | 設計案 / Proposed |
| [ブズーキ / Bouzouki](bouzouki/DESIGN.md) | BZK | 設計案 / Proposed |
| [ツィター / Concert zither](zither/DESIGN.md) | ZTH | 設計案 / Proposed |

## 木管楽器 / Woodwinds

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [ピッコロ / Piccolo](piccolo/DESIGN.md) | PIC | 設計案 / Proposed |
| [フルート / Flute](flute/DESIGN.md) | FLT | 設計案 / Proposed |
| [アルトフルート / Alto flute](alto-flute/DESIGN.md) | AFL | 設計案 / Proposed |
| [バスフルート / Bass flute](bass-flute/DESIGN.md) | BFL | 設計案 / Proposed |
| [リコーダー / Recorder](recorder/DESIGN.md) | REC | 設計案 / Proposed |
| [オーボエ / Oboe](oboe/DESIGN.md) | OBO | 設計案 / Proposed |
| [オーボエ・ダモーレ / Oboe d’amore](oboe-damore/DESIGN.md) | ODA | 設計案 / Proposed |
| [イングリッシュホルン / English horn](english-horn/DESIGN.md) | EHN | 設計案 / Proposed |
| [クラリネット / Clarinet](clarinet/DESIGN.md) | CLR | 設計案 / Proposed |
| [小クラリネット（E♭） / E-flat clarinet](eb-clarinet/DESIGN.md) | ECL | 設計案 / Proposed |
| [バスクラリネット / Bass clarinet](bass-clarinet/DESIGN.md) | BCL | 設計案 / Proposed |
| [コントラバスクラリネット / Contrabass clarinet](contrabass-clarinet/DESIGN.md) | CCL | 設計案 / Proposed |
| [ファゴット / Bassoon](bassoon/DESIGN.md) | BSN | 設計案 / Proposed |
| [コントラファゴット / Contrabassoon](contrabassoon/DESIGN.md) | CBS | 設計案 / Proposed |
| [ソプラノサックス / Soprano saxophone](soprano-saxophone/DESIGN.md) | SSX | 設計案 / Proposed |
| [アルトサックス / Alto saxophone](alto-saxophone/DESIGN.md) | ASX | 設計案 / Proposed |
| [テナーサックス / Tenor saxophone](tenor-saxophone/DESIGN.md) | TSX | 設計案 / Proposed |
| [バリトンサックス / Baritone saxophone](baritone-saxophone/DESIGN.md) | BSX | 設計案 / Proposed |

## 金管楽器 / Brass

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [トランペット / Trumpet](trumpet/DESIGN.md) | TPT | 設計案 / Proposed |
| [ピッコロトランペット / Piccolo trumpet](piccolo-trumpet/DESIGN.md) | PTP | 設計案 / Proposed |
| [コルネット / Cornet](cornet/DESIGN.md) | COR | 設計案 / Proposed |
| [フリューゲルホルン / Flugelhorn](flugelhorn/DESIGN.md) | FLH | 設計案 / Proposed |
| [ホルン / French horn](horn/DESIGN.md) | HRN | 設計案 / Proposed |
| [トロンボーン / Tenor trombone](trombone/DESIGN.md) | TBN | 設計案 / Proposed |
| [アルトトロンボーン / Alto trombone](alto-trombone/DESIGN.md) | ATB | 設計案 / Proposed |
| [バストロンボーン / Bass trombone](bass-trombone/DESIGN.md) | BTB | 設計案 / Proposed |
| [ユーフォニアム / Euphonium](euphonium/DESIGN.md) | EUP | 設計案 / Proposed |
| [バリトンホーン / Baritone horn](baritone-horn/DESIGN.md) | BRH | 設計案 / Proposed |
| [チューバ / Tuba](tuba/DESIGN.md) | TUB | 設計案 / Proposed |
| [スーザフォン / Sousaphone](sousaphone/DESIGN.md) | SUS | 設計案 / Proposed |
| [ワーグナーチューバ / Wagner tuba](wagner-tuba/DESIGN.md) | WGT | 設計案 / Proposed |

## 鍵盤・自由簧 / Keyboards and free reeds

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [ピアノ / Piano](piano/PLAN.md) | PNO | 試作あり / Prototype |
| [チェンバロ / Harpsichord](harpsichord/DESIGN.md) | HPS | 設計案 / Proposed |
| [クラヴィコード / Clavichord](clavichord/DESIGN.md) | CVD | 設計案 / Proposed |
| [パイプオルガン / Pipe organ](pipe-organ/DESIGN.md) | ORG | 設計案 / Proposed |
| [リードオルガン / Reed organ](reed-organ/DESIGN.md) | ROR | 設計案 / Proposed |
| [エレクトリックピアノ / Electric piano](electric-piano/DESIGN.md) | EPN | 設計案 / Proposed |
| [クラビネット / Clavinet](clavinet/DESIGN.md) | CLV | 設計案 / Proposed |
| [チェレスタ / Celesta](celesta/DESIGN.md) | CEL | 設計案 / Proposed |
| [アコーディオン / Accordion](accordion/DESIGN.md) | ACC | 設計案 / Proposed |
| [バンドネオン / Bandoneon](bandoneon/DESIGN.md) | BDN | 設計案 / Proposed |
| [ハーモニカ / Harmonica](harmonica/DESIGN.md) | HCA | 設計案 / Proposed |
| [鍵盤ハーモニカ / Melodica](melodica/DESIGN.md) | MLD | 設計案 / Proposed |

## 有音程打楽器 / Tuned percussion

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [ティンパニ / Timpani](timpani/DESIGN.md) | TMP | 設計案 / Proposed |
| [グロッケンシュピール / Glockenspiel](glockenspiel/DESIGN.md) | GLK | 設計案 / Proposed |
| [シロフォン / Xylophone](xylophone/DESIGN.md) | XYL | 設計案 / Proposed |
| [マリンバ / Marimba](marimba/DESIGN.md) | MRB | 設計案 / Proposed |
| [ビブラフォン / Vibraphone](vibraphone/DESIGN.md) | VIB | 設計案 / Proposed |
| [チューブラーベル / Tubular bells](tubular-bells/DESIGN.md) | TBL | 設計案 / Proposed |
| [スティールパン / Steelpan](steelpan/DESIGN.md) | STP | 設計案 / Proposed |
| [ハンドパン / Handpan](handpan/DESIGN.md) | HDP | 設計案 / Proposed |

## 太鼓・膜鳴楽器 / Drums and membranes

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [コンサートバスドラム / Concert bass drum](orchestral-bass-drum/DESIGN.md) | OBD | 設計案 / Proposed |
| [キックドラム / Kick drum](bass-drum/DESIGN.md) | KCK | 設計案 / Proposed |
| [スネアドラム / Snare drum](snare-drum/DESIGN.md) | SNR | 設計案 / Proposed |
| [タムタム（ドラム） / Tom-tom](tom-tom/DESIGN.md) | TOM | 設計案 / Proposed |
| [フロアタム / Floor tom](floor-tom/DESIGN.md) | FTM | 設計案 / Proposed |
| [ロートタム / Rototom](rototom/DESIGN.md) | RTM | 設計案 / Proposed |
| [コンガ / Conga](conga/DESIGN.md) | CNG | 設計案 / Proposed |
| [ボンゴ / Bongos](bongos/DESIGN.md) | BNG | 設計案 / Proposed |
| [ジャンベ / Djembe](djembe/DESIGN.md) | DJM | 設計案 / Proposed |
| [タブラ / Tabla](tabla/DESIGN.md) | TBA | 設計案 / Proposed |
| [フレームドラム / Frame drum](frame-drum/DESIGN.md) | FRD | 設計案 / Proposed |
| [タンバリン / Tambourine](tambourine/DESIGN.md) | TMB | 設計案 / Proposed |
| [トーキングドラム / Talking drum](talking-drum/DESIGN.md) | TKD | 設計案 / Proposed |

## シンバル・小物打楽器 / Cymbals and auxiliary percussion

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [合わせシンバル / Clash cymbals](cymbals/DESIGN.md) | CYM | 設計案 / Proposed |
| [クラッシュシンバル / Crash cymbal](crash-cymbal/DESIGN.md) | CRC | 設計案 / Proposed |
| [ライドシンバル / Ride cymbal](ride-cymbal/DESIGN.md) | RDC | 設計案 / Proposed |
| [ハイハット / Hi-hat](hi-hat/DESIGN.md) | HHT | 設計案 / Proposed |
| [タムタム（銅鑼） / Tam-tam](tam-tam/DESIGN.md) | TTM | 設計案 / Proposed |
| [トライアングル / Triangle](triangle/DESIGN.md) | TRI | 設計案 / Proposed |
| [カスタネット / Castanets](castanets/DESIGN.md) | CST | 設計案 / Proposed |
| [ウッドブロック / Wood block](wood-block/DESIGN.md) | WBL | 設計案 / Proposed |

## 和楽器 / Japanese instruments

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [箏 / Koto](koto/DESIGN.md) | KTO | 設計案 / Proposed |
| [三味線 / Shamisen](shamisen/DESIGN.md) | SHM | 設計案 / Proposed |
| [琵琶 / Biwa](biwa/DESIGN.md) | BWA | 設計案 / Proposed |
| [尺八 / Shakuhachi](shakuhachi/DESIGN.md) | SKH | 設計案 / Proposed |
| [篠笛 / Shinobue](shinobue/DESIGN.md) | SHB | 設計案 / Proposed |
| [笙 / Shō](sho/DESIGN.md) | SHO | 設計案 / Proposed |
| [篳篥 / Hichiriki](hichiriki/DESIGN.md) | HCK | 設計案 / Proposed |
| [和太鼓 / Taiko](taiko/DESIGN.md) | TAI | 設計案 / Proposed |
| [小鼓 / Kotsuzumi](tsuzumi/DESIGN.md) | TZM | 設計案 / Proposed |

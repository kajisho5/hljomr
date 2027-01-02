# 楽器一覧 / Instrument catalog

[HLJOMR](../README.md) · [編成例 / Ensembles](../ensembles/) · [計算手順](../docs/acoustics/) · [公開記録](../docs/disclosure/)

100種類のうちピアノとバイオリンは独立した音源です。ほかの98種類には[単音の試作](../shared/voices/)があり、各楽器の行から実装パラメータを開けます。設計書には今後の実験も含みます。

Piano and violin have separate engines. The other 98 instruments now have [playable single-note prototypes](../shared/voices/). Follow the parameter links to inspect each configuration. The design studies describe further work.

ピアノ以外の99種類には、和音も弾ける別のモデルがあり、各フォルダの `keisan.rs` に設定を置いています。仕組み、プラグインの作り方、未確認の点は[I-077](../docs/disclosure/I-077/)にあります。箏だけは、弦・柱・胴の寸法と重さから計算する専用のモデルです（[I-083](../docs/disclosure/I-083/)）。

## 研究の始め方

1. 楽器名のリンクから検証したい仮説を選び、実装の範囲を確認します。各楽器のIDと実験番号の重複を確認します。
2. 新しい98楽器ではリポジトリのルートから `cargo run --offline --locked --release --manifest-path shared/voices/Cargo.toml -- list` で識別子、発音方法、基準MIDI番号を表示できます。
3. [試聴・測定手順](../shared/voices/)に沿って変更箇所と全楽器の実出力を確認し、[公開工程](../docs/disclosure/)で次の版を記録します。

## 擦弦楽器 / Bowed strings

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [バイオリン / Violin](violin/PLAN.md) | VLN | 試作あり / Prototype |
| [ビオラ / Viola](viola/DESIGN.md) | VLA | [単音試作 / Voice](viola/voice.rs) |
| [チェロ / Cello](cello/DESIGN.md) | VCL | [単音試作 / Voice](cello/voice.rs) |
| [コントラバス / Double bass](double-bass/DESIGN.md) | DBS | [単音試作 / Voice](double-bass/voice.rs) |
| [ヴィオラ・ダ・ガンバ / Viola da gamba](viola-da-gamba/DESIGN.md) | VDG | [単音試作 / Voice](viola-da-gamba/voice.rs) |
| [二胡 / Erhu](erhu/DESIGN.md) | ERH | [単音試作 / Voice](erhu/voice.rs) |

## 撥弦楽器・ギター / Plucked strings and guitars

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [ハープ / Concert harp](harp/DESIGN.md) | HRP | [単音試作 / Voice](harp/voice.rs) |
| [クラシックギター / Classical guitar](classical-guitar/DESIGN.md) | CGT | [単音試作 / Voice](classical-guitar/voice.rs) |
| [アコースティックギター / Steel-string acoustic guitar](acoustic-guitar/DESIGN.md) | AGT | [単音試作 / Voice](acoustic-guitar/voice.rs) |
| [エレキギター / Electric guitar](electric-guitar/DESIGN.md) | EGT | [単音試作 / Voice](electric-guitar/voice.rs) |
| [エレキベース / Electric bass](electric-bass/DESIGN.md) | EBS | [単音試作 / Voice](electric-bass/voice.rs) |
| [ウクレレ / Ukulele](ukulele/DESIGN.md) | UKE | [単音試作 / Voice](ukulele/voice.rs) |
| [マンドリン / Mandolin](mandolin/DESIGN.md) | MDL | [単音試作 / Voice](mandolin/voice.rs) |
| [バンジョー / Banjo](banjo/DESIGN.md) | BNJ | [単音試作 / Voice](banjo/voice.rs) |
| [リュート / Lute](lute/DESIGN.md) | LUT | [単音試作 / Voice](lute/voice.rs) |
| [ウード / Oud](oud/DESIGN.md) | OUD | [単音試作 / Voice](oud/voice.rs) |
| [シタール / Sitar](sitar/DESIGN.md) | SIT | [単音試作 / Voice](sitar/voice.rs) |
| [ブズーキ / Bouzouki](bouzouki/DESIGN.md) | BZK | [単音試作 / Voice](bouzouki/voice.rs) |
| [ツィター / Concert zither](zither/DESIGN.md) | ZTH | [単音試作 / Voice](zither/voice.rs) |

## 木管楽器 / Woodwinds

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [ピッコロ / Piccolo](piccolo/DESIGN.md) | PIC | [単音試作 / Voice](piccolo/voice.rs) |
| [フルート / Flute](flute/DESIGN.md) | FLT | [単音試作 / Voice](flute/voice.rs) |
| [アルトフルート / Alto flute](alto-flute/DESIGN.md) | AFL | [単音試作 / Voice](alto-flute/voice.rs) |
| [バスフルート / Bass flute](bass-flute/DESIGN.md) | BFL | [単音試作 / Voice](bass-flute/voice.rs) |
| [リコーダー / Recorder](recorder/DESIGN.md) | REC | [単音試作 / Voice](recorder/voice.rs) |
| [オーボエ / Oboe](oboe/DESIGN.md) | OBO | [単音試作 / Voice](oboe/voice.rs) |
| [オーボエ・ダモーレ / Oboe d’amore](oboe-damore/DESIGN.md) | ODA | [単音試作 / Voice](oboe-damore/voice.rs) |
| [イングリッシュホルン / English horn](english-horn/DESIGN.md) | EHN | [単音試作 / Voice](english-horn/voice.rs) |
| [クラリネット / Clarinet](clarinet/DESIGN.md) | CLR | [単音試作 / Voice](clarinet/voice.rs) |
| [E♭クラリネット（エスクラ） / E-flat clarinet](eb-clarinet/DESIGN.md) | ECL | [単音試作 / Voice](eb-clarinet/voice.rs) |
| [バスクラリネット / Bass clarinet](bass-clarinet/DESIGN.md) | BCL | [単音試作 / Voice](bass-clarinet/voice.rs) |
| [コントラバスクラリネット / Contrabass clarinet](contrabass-clarinet/DESIGN.md) | CCL | [単音試作 / Voice](contrabass-clarinet/voice.rs) |
| [ファゴット / Bassoon](bassoon/DESIGN.md) | BSN | [単音試作 / Voice](bassoon/voice.rs) |
| [コントラファゴット / Contrabassoon](contrabassoon/DESIGN.md) | CBS | [単音試作 / Voice](contrabassoon/voice.rs) |
| [ソプラノサックス / Soprano saxophone](soprano-saxophone/DESIGN.md) | SSX | [単音試作 / Voice](soprano-saxophone/voice.rs) |
| [アルトサックス / Alto saxophone](alto-saxophone/DESIGN.md) | ASX | [単音試作 / Voice](alto-saxophone/voice.rs) |
| [テナーサックス / Tenor saxophone](tenor-saxophone/DESIGN.md) | TSX | [単音試作 / Voice](tenor-saxophone/voice.rs) |
| [バリトンサックス / Baritone saxophone](baritone-saxophone/DESIGN.md) | BSX | [単音試作 / Voice](baritone-saxophone/voice.rs) |

## 金管楽器 / Brass

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [トランペット / Trumpet](trumpet/DESIGN.md) | TPT | [単音試作 / Voice](trumpet/voice.rs) |
| [ピッコロトランペット / Piccolo trumpet](piccolo-trumpet/DESIGN.md) | PTP | [単音試作 / Voice](piccolo-trumpet/voice.rs) |
| [コルネット / Cornet](cornet/DESIGN.md) | COR | [単音試作 / Voice](cornet/voice.rs) |
| [フリューゲルホルン / Flugelhorn](flugelhorn/DESIGN.md) | FLH | [単音試作 / Voice](flugelhorn/voice.rs) |
| [ホルン / French horn](horn/DESIGN.md) | HRN | [単音試作 / Voice](horn/voice.rs) |
| [トロンボーン / Tenor trombone](trombone/DESIGN.md) | TBN | [単音試作 / Voice](trombone/voice.rs) |
| [アルトトロンボーン / Alto trombone](alto-trombone/DESIGN.md) | ATB | [単音試作 / Voice](alto-trombone/voice.rs) |
| [バストロンボーン / Bass trombone](bass-trombone/DESIGN.md) | BTB | [単音試作 / Voice](bass-trombone/voice.rs) |
| [ユーフォニアム / Euphonium](euphonium/DESIGN.md) | EUP | [単音試作 / Voice](euphonium/voice.rs) |
| [バリトンホーン / Baritone horn](baritone-horn/DESIGN.md) | BRH | [単音試作 / Voice](baritone-horn/voice.rs) |
| [チューバ / Tuba](tuba/DESIGN.md) | TUB | [単音試作 / Voice](tuba/voice.rs) |
| [スーザフォン / Sousaphone](sousaphone/DESIGN.md) | SUS | [単音試作 / Voice](sousaphone/voice.rs) |
| [ワーグナーチューバ / Wagner tuba](wagner-tuba/DESIGN.md) | WGT | [単音試作 / Voice](wagner-tuba/voice.rs) |

## 鍵盤・自由簧 / Keyboards and free reeds

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [ピアノ / Piano](piano/PLAN.md) | PNO | 試作あり / Prototype |
| [チェンバロ / Harpsichord](harpsichord/DESIGN.md) | HPS | [単音試作 / Voice](harpsichord/voice.rs) |
| [クラヴィコード / Clavichord](clavichord/DESIGN.md) | CVD | [単音試作 / Voice](clavichord/voice.rs) |
| [パイプオルガン / Pipe organ](pipe-organ/DESIGN.md) | ORG | [単音試作 / Voice](pipe-organ/voice.rs) |
| [リードオルガン / Reed organ](reed-organ/DESIGN.md) | ROR | [単音試作 / Voice](reed-organ/voice.rs) |
| [エレクトリックピアノ / Electric piano](electric-piano/DESIGN.md) | EPN | [単音試作 / Voice](electric-piano/voice.rs) |
| [クラビネット / Clavinet](clavinet/DESIGN.md) | CLV | [単音試作 / Voice](clavinet/voice.rs) |
| [チェレスタ / Celesta](celesta/DESIGN.md) | CEL | [単音試作 / Voice](celesta/voice.rs) |
| [アコーディオン / Accordion](accordion/DESIGN.md) | ACC | [単音試作 / Voice](accordion/voice.rs) |
| [バンドネオン / Bandoneon](bandoneon/DESIGN.md) | BDN | [単音試作 / Voice](bandoneon/voice.rs) |
| [ハーモニカ / Harmonica](harmonica/DESIGN.md) | HCA | [単音試作 / Voice](harmonica/voice.rs) |
| [鍵盤ハーモニカ / Melodica](melodica/DESIGN.md) | MLD | [単音試作 / Voice](melodica/voice.rs) |

## 有音程打楽器 / Tuned percussion

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [ティンパニ / Timpani](timpani/DESIGN.md) | TMP | [単音試作 / Voice](timpani/voice.rs) |
| [グロッケンシュピール / Glockenspiel](glockenspiel/DESIGN.md) | GLK | [単音試作 / Voice](glockenspiel/voice.rs) |
| [シロフォン / Xylophone](xylophone/DESIGN.md) | XYL | [単音試作 / Voice](xylophone/voice.rs) |
| [マリンバ / Marimba](marimba/DESIGN.md) | MRB | [単音試作 / Voice](marimba/voice.rs) |
| [ビブラフォン / Vibraphone](vibraphone/DESIGN.md) | VIB | [単音試作 / Voice](vibraphone/voice.rs) |
| [チューブラーベル / Tubular bells](tubular-bells/DESIGN.md) | TBL | [単音試作 / Voice](tubular-bells/voice.rs) |
| [スティールパン / Steelpan](steelpan/DESIGN.md) | STP | [単音試作 / Voice](steelpan/voice.rs) |
| [ハンドパン / Handpan](handpan/DESIGN.md) | HDP | [単音試作 / Voice](handpan/voice.rs) |

## 太鼓・膜鳴楽器 / Drums and membranes

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [コンサートバスドラム（グランカッサ） / Concert bass drum](orchestral-bass-drum/DESIGN.md) | OBD | [単音試作 / Voice](orchestral-bass-drum/voice.rs) |
| [キックドラム / Kick drum](bass-drum/DESIGN.md) | KCK | [単音試作 / Voice](bass-drum/voice.rs) |
| [スネアドラム / Snare drum](snare-drum/DESIGN.md) | SNR | [単音試作 / Voice](snare-drum/voice.rs) |
| [タムタム（ドラム） / Tom-tom](tom-tom/DESIGN.md) | TOM | [単音試作 / Voice](tom-tom/voice.rs) |
| [フロアタム / Floor tom](floor-tom/DESIGN.md) | FTM | [単音試作 / Voice](floor-tom/voice.rs) |
| [ロートタム / Rototom](rototom/DESIGN.md) | RTM | [単音試作 / Voice](rototom/voice.rs) |
| [コンガ / Conga](conga/DESIGN.md) | CNG | [単音試作 / Voice](conga/voice.rs) |
| [ボンゴ / Bongos](bongos/DESIGN.md) | BNG | [単音試作 / Voice](bongos/voice.rs) |
| [ジャンベ / Djembe](djembe/DESIGN.md) | DJM | [単音試作 / Voice](djembe/voice.rs) |
| [タブラ / Tabla](tabla/DESIGN.md) | TBA | [単音試作 / Voice](tabla/voice.rs) |
| [フレームドラム / Frame drum](frame-drum/DESIGN.md) | FRD | [単音試作 / Voice](frame-drum/voice.rs) |
| [タンバリン / Tambourine](tambourine/DESIGN.md) | TMB | [単音試作 / Voice](tambourine/voice.rs) |
| [トーキングドラム / Talking drum](talking-drum/DESIGN.md) | TKD | [単音試作 / Voice](talking-drum/voice.rs) |

## シンバル・小物打楽器 / Cymbals and auxiliary percussion

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [ハンドシンバル / Clash cymbals](cymbals/DESIGN.md) | CYM | [単音試作 / Voice](cymbals/voice.rs) |
| [クラッシュシンバル / Crash cymbal](crash-cymbal/DESIGN.md) | CRC | [単音試作 / Voice](crash-cymbal/voice.rs) |
| [ライドシンバル / Ride cymbal](ride-cymbal/DESIGN.md) | RDC | [単音試作 / Voice](ride-cymbal/voice.rs) |
| [ハイハット / Hi-hat](hi-hat/DESIGN.md) | HHT | [単音試作 / Voice](hi-hat/voice.rs) |
| [銅鑼（タムタム） / Tam-tam](tam-tam/DESIGN.md) | TTM | [単音試作 / Voice](tam-tam/voice.rs) |
| [トライアングル / Triangle](triangle/DESIGN.md) | TRI | [単音試作 / Voice](triangle/voice.rs) |
| [カスタネット / Castanets](castanets/DESIGN.md) | CST | [単音試作 / Voice](castanets/voice.rs) |
| [ウッドブロック / Wood block](wood-block/DESIGN.md) | WBL | [単音試作 / Voice](wood-block/voice.rs) |

## 和楽器 / Japanese instruments

| 楽器 / Instrument | ID | 段階 / Status |
|---|---|---|
| [箏 / Koto](koto/DESIGN.md) | KTO | [単音試作 / Voice](koto/voice.rs) |
| [三味線 / Shamisen](shamisen/DESIGN.md) | SHM | [単音試作 / Voice](shamisen/voice.rs) |
| [琵琶 / Biwa](biwa/DESIGN.md) | BWA | [単音試作 / Voice](biwa/voice.rs) |
| [尺八 / Shakuhachi](shakuhachi/DESIGN.md) | SKH | [単音試作 / Voice](shakuhachi/voice.rs) |
| [篠笛 / Shinobue](shinobue/DESIGN.md) | SHB | [単音試作 / Voice](shinobue/voice.rs) |
| [笙 / Shō](sho/DESIGN.md) | SHO | [単音試作 / Voice](sho/voice.rs) |
| [篳篥 / Hichiriki](hichiriki/DESIGN.md) | HCK | [単音試作 / Voice](hichiriki/voice.rs) |
| [和太鼓 / Taiko](taiko/DESIGN.md) | TAI | [単音試作 / Voice](taiko/voice.rs) |
| [小鼓 / Kotsuzumi](tsuzumi/DESIGN.md) | TZM | [単音試作 / Voice](tsuzumi/voice.rs) |

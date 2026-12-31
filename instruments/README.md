# Instrument catalog

[HLJOMR](../README.md) · [日本語](README.ja.md) · [Ensembles](../ensembles/) · [How to play a note](../shared/voices/)

Use the [individual DOI](../docs/disclosure/I-073/) for one instrument or the [collection DOI](https://doi.org/10.5281/zenodo.25823373) for the full set. See the [source paths and measurements](../docs/disclosure/I-067/instruments.md).

The piano and violin have their own engines. For the other 98 instruments, use the three-letter ID below to play a two-second note. For example, from the repository root, run this command to hear the cello.

```sh
cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- VCL | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

Open the [English design index](../docs/disclosure/I-074/) for the research order, prior work and quality checks. In the tables, select a name for the original Japanese plan or **Design** for the English proposal. Each proposal separates measurements from untested ideas.

## Bowed strings

| Instrument | ID | Model |
|---|---|---|
| [Violin / バイオリン](violin/PLAN.md) | VLN | [Design](violin/DESIGN.en.md) · [Bowed string](violin/) |
| [Viola / ビオラ](viola/DESIGN.md) | VLA | [Design](viola/DESIGN.en.md) · [Parameters](viola/voice.rs) |
| [Cello / チェロ](cello/DESIGN.md) | VCL | [Design](cello/DESIGN.en.md) · [Parameters](cello/voice.rs) |
| [Double bass / コントラバス](double-bass/DESIGN.md) | DBS | [Design](double-bass/DESIGN.en.md) · [Parameters](double-bass/voice.rs) |
| [Viola da gamba / ヴィオラ・ダ・ガンバ](viola-da-gamba/DESIGN.md) | VDG | [Design](viola-da-gamba/DESIGN.en.md) · [Parameters](viola-da-gamba/voice.rs) |
| [Erhu / 二胡](erhu/DESIGN.md) | ERH | [Design](erhu/DESIGN.en.md) · [Parameters](erhu/voice.rs) |

## Plucked strings and guitars

| Instrument | ID | Model |
|---|---|---|
| [Concert harp / ハープ](harp/DESIGN.md) | HRP | [Design](harp/DESIGN.en.md) · [Parameters](harp/voice.rs) |
| [Classical guitar / クラシックギター](classical-guitar/DESIGN.md) | CGT | [Design](classical-guitar/DESIGN.en.md) · [Parameters](classical-guitar/voice.rs) |
| [Steel-string acoustic guitar / スチール弦アコースティックギター](acoustic-guitar/DESIGN.md) | AGT | [Design](acoustic-guitar/DESIGN.en.md) · [Parameters](acoustic-guitar/voice.rs) |
| [Electric guitar / エレキギター](electric-guitar/DESIGN.md) | EGT | [Design](electric-guitar/DESIGN.en.md) · [Parameters](electric-guitar/voice.rs) |
| [Electric bass / エレキベース](electric-bass/DESIGN.md) | EBS | [Design](electric-bass/DESIGN.en.md) · [Parameters](electric-bass/voice.rs) |
| [Ukulele / ウクレレ](ukulele/DESIGN.md) | UKE | [Design](ukulele/DESIGN.en.md) · [Parameters](ukulele/voice.rs) |
| [Mandolin / マンドリン](mandolin/DESIGN.md) | MDL | [Design](mandolin/DESIGN.en.md) · [Parameters](mandolin/voice.rs) |
| [Banjo / バンジョー](banjo/DESIGN.md) | BNJ | [Design](banjo/DESIGN.en.md) · [Parameters](banjo/voice.rs) |
| [Lute / リュート](lute/DESIGN.md) | LUT | [Design](lute/DESIGN.en.md) · [Parameters](lute/voice.rs) |
| [Oud / ウード](oud/DESIGN.md) | OUD | [Design](oud/DESIGN.en.md) · [Parameters](oud/voice.rs) |
| [Sitar / シタール](sitar/DESIGN.md) | SIT | [Design](sitar/DESIGN.en.md) · [Parameters](sitar/voice.rs) |
| [Bouzouki / ブズーキ](bouzouki/DESIGN.md) | BZK | [Design](bouzouki/DESIGN.en.md) · [Parameters](bouzouki/voice.rs) |
| [Concert zither / ツィター](zither/DESIGN.md) | ZTH | [Design](zither/DESIGN.en.md) · [Parameters](zither/voice.rs) |

## Woodwinds

| Instrument | ID | Model |
|---|---|---|
| [Piccolo / ピッコロ](piccolo/DESIGN.md) | PIC | [Design](piccolo/DESIGN.en.md) · [Parameters](piccolo/voice.rs) |
| [Flute / フルート](flute/DESIGN.md) | FLT | [Design](flute/DESIGN.en.md) · [Parameters](flute/voice.rs) |
| [Alto flute / アルトフルート](alto-flute/DESIGN.md) | AFL | [Design](alto-flute/DESIGN.en.md) · [Parameters](alto-flute/voice.rs) |
| [Bass flute / バスフルート](bass-flute/DESIGN.md) | BFL | [Design](bass-flute/DESIGN.en.md) · [Parameters](bass-flute/voice.rs) |
| [Recorder / リコーダー](recorder/DESIGN.md) | REC | [Design](recorder/DESIGN.en.md) · [Parameters](recorder/voice.rs) |
| [Oboe / オーボエ](oboe/DESIGN.md) | OBO | [Design](oboe/DESIGN.en.md) · [Parameters](oboe/voice.rs) |
| [Oboe d’amore / オーボエ・ダモーレ](oboe-damore/DESIGN.md) | ODA | [Design](oboe-damore/DESIGN.en.md) · [Parameters](oboe-damore/voice.rs) |
| [English horn / イングリッシュホルン](english-horn/DESIGN.md) | EHN | [Design](english-horn/DESIGN.en.md) · [Parameters](english-horn/voice.rs) |
| [Clarinet / クラリネット](clarinet/DESIGN.md) | CLR | [Design](clarinet/DESIGN.en.md) · [Parameters](clarinet/voice.rs) |
| [E-flat clarinet / 小クラリネット（E♭）](eb-clarinet/DESIGN.md) | ECL | [Design](eb-clarinet/DESIGN.en.md) · [Parameters](eb-clarinet/voice.rs) |
| [Bass clarinet / バスクラリネット](bass-clarinet/DESIGN.md) | BCL | [Design](bass-clarinet/DESIGN.en.md) · [Parameters](bass-clarinet/voice.rs) |
| [Contrabass clarinet / コントラバスクラリネット](contrabass-clarinet/DESIGN.md) | CCL | [Design](contrabass-clarinet/DESIGN.en.md) · [Parameters](contrabass-clarinet/voice.rs) |
| [Bassoon / ファゴット](bassoon/DESIGN.md) | BSN | [Design](bassoon/DESIGN.en.md) · [Parameters](bassoon/voice.rs) |
| [Contrabassoon / コントラファゴット](contrabassoon/DESIGN.md) | CBS | [Design](contrabassoon/DESIGN.en.md) · [Parameters](contrabassoon/voice.rs) |
| [Soprano saxophone / ソプラノサックス](soprano-saxophone/DESIGN.md) | SSX | [Design](soprano-saxophone/DESIGN.en.md) · [Parameters](soprano-saxophone/voice.rs) |
| [Alto saxophone / アルトサックス](alto-saxophone/DESIGN.md) | ASX | [Design](alto-saxophone/DESIGN.en.md) · [Parameters](alto-saxophone/voice.rs) |
| [Tenor saxophone / テナーサックス](tenor-saxophone/DESIGN.md) | TSX | [Design](tenor-saxophone/DESIGN.en.md) · [Parameters](tenor-saxophone/voice.rs) |
| [Baritone saxophone / バリトンサックス](baritone-saxophone/DESIGN.md) | BSX | [Design](baritone-saxophone/DESIGN.en.md) · [Parameters](baritone-saxophone/voice.rs) |

## Brass

| Instrument | ID | Model |
|---|---|---|
| [Trumpet / トランペット](trumpet/DESIGN.md) | TPT | [Design](trumpet/DESIGN.en.md) · [Parameters](trumpet/voice.rs) |
| [Piccolo trumpet / ピッコロトランペット](piccolo-trumpet/DESIGN.md) | PTP | [Design](piccolo-trumpet/DESIGN.en.md) · [Parameters](piccolo-trumpet/voice.rs) |
| [Cornet / コルネット](cornet/DESIGN.md) | COR | [Design](cornet/DESIGN.en.md) · [Parameters](cornet/voice.rs) |
| [Flugelhorn / フリューゲルホルン](flugelhorn/DESIGN.md) | FLH | [Design](flugelhorn/DESIGN.en.md) · [Parameters](flugelhorn/voice.rs) |
| [French horn / ホルン](horn/DESIGN.md) | HRN | [Design](horn/DESIGN.en.md) · [Parameters](horn/voice.rs) |
| [Tenor trombone / トロンボーン](trombone/DESIGN.md) | TBN | [Design](trombone/DESIGN.en.md) · [Parameters](trombone/voice.rs) |
| [Alto trombone / アルトトロンボーン](alto-trombone/DESIGN.md) | ATB | [Design](alto-trombone/DESIGN.en.md) · [Parameters](alto-trombone/voice.rs) |
| [Bass trombone / バストロンボーン](bass-trombone/DESIGN.md) | BTB | [Design](bass-trombone/DESIGN.en.md) · [Parameters](bass-trombone/voice.rs) |
| [Euphonium / ユーフォニアム](euphonium/DESIGN.md) | EUP | [Design](euphonium/DESIGN.en.md) · [Parameters](euphonium/voice.rs) |
| [Baritone horn / バリトンホーン](baritone-horn/DESIGN.md) | BRH | [Design](baritone-horn/DESIGN.en.md) · [Parameters](baritone-horn/voice.rs) |
| [Tuba / チューバ](tuba/DESIGN.md) | TUB | [Design](tuba/DESIGN.en.md) · [Parameters](tuba/voice.rs) |
| [Sousaphone / スーザフォン](sousaphone/DESIGN.md) | SUS | [Design](sousaphone/DESIGN.en.md) · [Parameters](sousaphone/voice.rs) |
| [Wagner tuba / ワーグナーチューバ](wagner-tuba/DESIGN.md) | WGT | [Design](wagner-tuba/DESIGN.en.md) · [Parameters](wagner-tuba/voice.rs) |

## Keyboards and free reeds

| Instrument | ID | Model |
|---|---|---|
| [Piano / ピアノ](piano/PLAN.md) | PNO | [Design](piano/DESIGN.en.md) · [Grand piano](piano/physics/) |
| [Harpsichord / チェンバロ](harpsichord/DESIGN.md) | HPS | [Design](harpsichord/DESIGN.en.md) · [Parameters](harpsichord/voice.rs) |
| [Clavichord / クラヴィコード](clavichord/DESIGN.md) | CVD | [Design](clavichord/DESIGN.en.md) · [Parameters](clavichord/voice.rs) |
| [Pipe organ / パイプオルガン](pipe-organ/DESIGN.md) | ORG | [Design](pipe-organ/DESIGN.en.md) · [Parameters](pipe-organ/voice.rs) |
| [Reed organ / リードオルガン](reed-organ/DESIGN.md) | ROR | [Design](reed-organ/DESIGN.en.md) · [Parameters](reed-organ/voice.rs) |
| [Electric piano / エレクトリックピアノ](electric-piano/DESIGN.md) | EPN | [Design](electric-piano/DESIGN.en.md) · [Parameters](electric-piano/voice.rs) |
| [Clavinet / クラビネット](clavinet/DESIGN.md) | CLV | [Design](clavinet/DESIGN.en.md) · [Parameters](clavinet/voice.rs) |
| [Celesta / チェレスタ](celesta/DESIGN.md) | CEL | [Design](celesta/DESIGN.en.md) · [Parameters](celesta/voice.rs) |
| [Accordion / アコーディオン](accordion/DESIGN.md) | ACC | [Design](accordion/DESIGN.en.md) · [Parameters](accordion/voice.rs) |
| [Bandoneon / バンドネオン](bandoneon/DESIGN.md) | BDN | [Design](bandoneon/DESIGN.en.md) · [Parameters](bandoneon/voice.rs) |
| [Harmonica / ハーモニカ](harmonica/DESIGN.md) | HCA | [Design](harmonica/DESIGN.en.md) · [Parameters](harmonica/voice.rs) |
| [Melodica / 鍵盤ハーモニカ](melodica/DESIGN.md) | MLD | [Design](melodica/DESIGN.en.md) · [Parameters](melodica/voice.rs) |

## Tuned percussion

| Instrument | ID | Model |
|---|---|---|
| [Timpani / ティンパニ](timpani/DESIGN.md) | TMP | [Design](timpani/DESIGN.en.md) · [Parameters](timpani/voice.rs) |
| [Glockenspiel / グロッケンシュピール](glockenspiel/DESIGN.md) | GLK | [Design](glockenspiel/DESIGN.en.md) · [Parameters](glockenspiel/voice.rs) |
| [Xylophone / シロフォン](xylophone/DESIGN.md) | XYL | [Design](xylophone/DESIGN.en.md) · [Parameters](xylophone/voice.rs) |
| [Marimba / マリンバ](marimba/DESIGN.md) | MRB | [Design](marimba/DESIGN.en.md) · [Parameters](marimba/voice.rs) |
| [Vibraphone / ビブラフォン](vibraphone/DESIGN.md) | VIB | [Design](vibraphone/DESIGN.en.md) · [Parameters](vibraphone/voice.rs) |
| [Tubular bells / チューブラーベル](tubular-bells/DESIGN.md) | TBL | [Design](tubular-bells/DESIGN.en.md) · [Parameters](tubular-bells/voice.rs) |
| [Steelpan / スティールパン](steelpan/DESIGN.md) | STP | [Design](steelpan/DESIGN.en.md) · [Parameters](steelpan/voice.rs) |
| [Handpan / ハンドパン](handpan/DESIGN.md) | HDP | [Design](handpan/DESIGN.en.md) · [Parameters](handpan/voice.rs) |

## Drums and membranes

| Instrument | ID | Model |
|---|---|---|
| [Concert bass drum / コンサートバスドラム](orchestral-bass-drum/DESIGN.md) | OBD | [Design](orchestral-bass-drum/DESIGN.en.md) · [Parameters](orchestral-bass-drum/voice.rs) |
| [Kick drum / キックドラム](bass-drum/DESIGN.md) | KCK | [Design](bass-drum/DESIGN.en.md) · [Parameters](bass-drum/voice.rs) |
| [Snare drum / スネアドラム](snare-drum/DESIGN.md) | SNR | [Design](snare-drum/DESIGN.en.md) · [Parameters](snare-drum/voice.rs) |
| [Tom-tom / タムタム（ドラム）](tom-tom/DESIGN.md) | TOM | [Design](tom-tom/DESIGN.en.md) · [Parameters](tom-tom/voice.rs) |
| [Floor tom / フロアタム](floor-tom/DESIGN.md) | FTM | [Design](floor-tom/DESIGN.en.md) · [Parameters](floor-tom/voice.rs) |
| [Rototom / ロートタム](rototom/DESIGN.md) | RTM | [Design](rototom/DESIGN.en.md) · [Parameters](rototom/voice.rs) |
| [Conga / コンガ](conga/DESIGN.md) | CNG | [Design](conga/DESIGN.en.md) · [Parameters](conga/voice.rs) |
| [Bongos / ボンゴ](bongos/DESIGN.md) | BNG | [Design](bongos/DESIGN.en.md) · [Parameters](bongos/voice.rs) |
| [Djembe / ジャンベ](djembe/DESIGN.md) | DJM | [Design](djembe/DESIGN.en.md) · [Parameters](djembe/voice.rs) |
| [Tabla / タブラ](tabla/DESIGN.md) | TBA | [Design](tabla/DESIGN.en.md) · [Parameters](tabla/voice.rs) |
| [Frame drum / フレームドラム](frame-drum/DESIGN.md) | FRD | [Design](frame-drum/DESIGN.en.md) · [Parameters](frame-drum/voice.rs) |
| [Tambourine / タンバリン](tambourine/DESIGN.md) | TMB | [Design](tambourine/DESIGN.en.md) · [Parameters](tambourine/voice.rs) |
| [Talking drum / トーキングドラム](talking-drum/DESIGN.md) | TKD | [Design](talking-drum/DESIGN.en.md) · [Parameters](talking-drum/voice.rs) |

## Cymbals and auxiliary percussion

| Instrument | ID | Model |
|---|---|---|
| [Clash cymbals / 合わせシンバル](cymbals/DESIGN.md) | CYM | [Design](cymbals/DESIGN.en.md) · [Parameters](cymbals/voice.rs) |
| [Crash cymbal / クラッシュシンバル](crash-cymbal/DESIGN.md) | CRC | [Design](crash-cymbal/DESIGN.en.md) · [Parameters](crash-cymbal/voice.rs) |
| [Ride cymbal / ライドシンバル](ride-cymbal/DESIGN.md) | RDC | [Design](ride-cymbal/DESIGN.en.md) · [Parameters](ride-cymbal/voice.rs) |
| [Hi-hat / ハイハット](hi-hat/DESIGN.md) | HHT | [Design](hi-hat/DESIGN.en.md) · [Parameters](hi-hat/voice.rs) |
| [Tam-tam / タムタム（銅鑼）](tam-tam/DESIGN.md) | TTM | [Design](tam-tam/DESIGN.en.md) · [Parameters](tam-tam/voice.rs) |
| [Triangle / トライアングル](triangle/DESIGN.md) | TRI | [Design](triangle/DESIGN.en.md) · [Parameters](triangle/voice.rs) |
| [Castanets / カスタネット](castanets/DESIGN.md) | CST | [Design](castanets/DESIGN.en.md) · [Parameters](castanets/voice.rs) |
| [Wood block / ウッドブロック](wood-block/DESIGN.md) | WBL | [Design](wood-block/DESIGN.en.md) · [Parameters](wood-block/voice.rs) |

## Japanese instruments

| Instrument | ID | Model |
|---|---|---|
| [Koto / 箏](koto/DESIGN.md) | KTO | [Design](koto/DESIGN.en.md) · [Parameters](koto/voice.rs) |
| [Shamisen / 三味線](shamisen/DESIGN.md) | SHM | [Design](shamisen/DESIGN.en.md) · [Parameters](shamisen/voice.rs) |
| [Biwa / 琵琶](biwa/DESIGN.md) | BWA | [Design](biwa/DESIGN.en.md) · [Parameters](biwa/voice.rs) |
| [Shakuhachi / 尺八](shakuhachi/DESIGN.md) | SKH | [Design](shakuhachi/DESIGN.en.md) · [Parameters](shakuhachi/voice.rs) |
| [Shinobue / 篠笛](shinobue/DESIGN.md) | SHB | [Design](shinobue/DESIGN.en.md) · [Parameters](shinobue/voice.rs) |
| [Shō / 笙](sho/DESIGN.md) | SHO | [Design](sho/DESIGN.en.md) · [Parameters](sho/voice.rs) |
| [Hichiriki / 篳篥](hichiriki/DESIGN.md) | HCK | [Design](hichiriki/DESIGN.en.md) · [Parameters](hichiriki/voice.rs) |
| [Taiko / 和太鼓](taiko/DESIGN.md) | TAI | [Design](taiko/DESIGN.en.md) · [Parameters](taiko/voice.rs) |
| [Kotsuzumi / 小鼓](tsuzumi/DESIGN.md) | TZM | [Design](tsuzumi/DESIGN.en.md) · [Parameters](tsuzumi/voice.rs) |

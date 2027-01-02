# Instrument catalog

[HLJOMR](../README.md) · [日本語](README.ja.md) · [Ensembles](../ensembles/) · [How to play a note](../shared/voices/)

Use the [I-084 archive DOI](https://doi.org/10.5281/zenodo.25855448) for the playable models and the full set. The [individual DOIs](../docs/disclosure/I-073/) belong to the earlier models. See the [source paths and measurements](../docs/disclosure/I-067/instruments.md).

The piano and violin have their own engines. For the other 98 instruments, use the three-letter ID below to play a two-second note. For example, from the repository root, run this command to hear the cello.

```sh
cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- VCL | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

Every instrument except the piano also has a playable model with a `keisan.rs` settings file. [Study I-077](../docs/disclosure/I-077/) explains how these are calculated, how to build them as plugins and what is still unverified. The koto has its own model, calculated from the dimensions and weights of its parts ([I-083](../docs/disclosure/I-083/)).

Open the [English design index](../docs/disclosure/I-074/) for the research order, prior work and quality checks. In the tables, select a name for the original Japanese plan or **Design** for the English proposal. **Build** opens the instrument’s [implementation plan](../docs/disclosure/I-075/). Each proposal separates measurements from untested ideas.

## Bowed strings

| Instrument | ID | Model |
|---|---|---|
| [Violin / バイオリン](violin/PLAN.md) | VLN | [Design](violin/DESIGN.en.md) · [Build](violin/IMPLEMENTATION.md) · [Bowed string](violin/) |
| [Viola / ビオラ](viola/DESIGN.md) | VLA | [Design](viola/DESIGN.en.md) · [Build](viola/IMPLEMENTATION.md) · [Parameters](viola/voice.rs) |
| [Cello / チェロ](cello/DESIGN.md) | VCL | [Design](cello/DESIGN.en.md) · [Build](cello/IMPLEMENTATION.md) · [Parameters](cello/voice.rs) |
| [Double bass / コントラバス](double-bass/DESIGN.md) | DBS | [Design](double-bass/DESIGN.en.md) · [Build](double-bass/IMPLEMENTATION.md) · [Parameters](double-bass/voice.rs) |
| [Viola da gamba / ヴィオラ・ダ・ガンバ](viola-da-gamba/DESIGN.md) | VDG | [Design](viola-da-gamba/DESIGN.en.md) · [Build](viola-da-gamba/IMPLEMENTATION.md) · [Parameters](viola-da-gamba/voice.rs) |
| [Erhu / 二胡](erhu/DESIGN.md) | ERH | [Design](erhu/DESIGN.en.md) · [Build](erhu/IMPLEMENTATION.md) · [Parameters](erhu/voice.rs) |

## Plucked strings and guitars

| Instrument | ID | Model |
|---|---|---|
| [Concert harp / ハープ](harp/DESIGN.md) | HRP | [Design](harp/DESIGN.en.md) · [Build](harp/IMPLEMENTATION.md) · [Parameters](harp/voice.rs) |
| [Classical guitar / クラシックギター](classical-guitar/DESIGN.md) | CGT | [Design](classical-guitar/DESIGN.en.md) · [Build](classical-guitar/IMPLEMENTATION.md) · [Parameters](classical-guitar/voice.rs) |
| [Steel-string acoustic guitar / アコースティックギター](acoustic-guitar/DESIGN.md) | AGT | [Design](acoustic-guitar/DESIGN.en.md) · [Build](acoustic-guitar/IMPLEMENTATION.md) · [Parameters](acoustic-guitar/voice.rs) |
| [Electric guitar / エレキギター](electric-guitar/DESIGN.md) | EGT | [Design](electric-guitar/DESIGN.en.md) · [Build](electric-guitar/IMPLEMENTATION.md) · [Parameters](electric-guitar/voice.rs) |
| [Electric bass / エレキベース](electric-bass/DESIGN.md) | EBS | [Design](electric-bass/DESIGN.en.md) · [Build](electric-bass/IMPLEMENTATION.md) · [Parameters](electric-bass/voice.rs) |
| [Ukulele / ウクレレ](ukulele/DESIGN.md) | UKE | [Design](ukulele/DESIGN.en.md) · [Build](ukulele/IMPLEMENTATION.md) · [Parameters](ukulele/voice.rs) |
| [Mandolin / マンドリン](mandolin/DESIGN.md) | MDL | [Design](mandolin/DESIGN.en.md) · [Build](mandolin/IMPLEMENTATION.md) · [Parameters](mandolin/voice.rs) |
| [Banjo / バンジョー](banjo/DESIGN.md) | BNJ | [Design](banjo/DESIGN.en.md) · [Build](banjo/IMPLEMENTATION.md) · [Parameters](banjo/voice.rs) |
| [Lute / リュート](lute/DESIGN.md) | LUT | [Design](lute/DESIGN.en.md) · [Build](lute/IMPLEMENTATION.md) · [Parameters](lute/voice.rs) |
| [Oud / ウード](oud/DESIGN.md) | OUD | [Design](oud/DESIGN.en.md) · [Build](oud/IMPLEMENTATION.md) · [Parameters](oud/voice.rs) |
| [Sitar / シタール](sitar/DESIGN.md) | SIT | [Design](sitar/DESIGN.en.md) · [Build](sitar/IMPLEMENTATION.md) · [Parameters](sitar/voice.rs) |
| [Bouzouki / ブズーキ](bouzouki/DESIGN.md) | BZK | [Design](bouzouki/DESIGN.en.md) · [Build](bouzouki/IMPLEMENTATION.md) · [Parameters](bouzouki/voice.rs) |
| [Concert zither / ツィター](zither/DESIGN.md) | ZTH | [Design](zither/DESIGN.en.md) · [Build](zither/IMPLEMENTATION.md) · [Parameters](zither/voice.rs) |

## Woodwinds

| Instrument | ID | Model |
|---|---|---|
| [Piccolo / ピッコロ](piccolo/DESIGN.md) | PIC | [Design](piccolo/DESIGN.en.md) · [Build](piccolo/IMPLEMENTATION.md) · [Parameters](piccolo/voice.rs) |
| [Flute / フルート](flute/DESIGN.md) | FLT | [Design](flute/DESIGN.en.md) · [Build](flute/IMPLEMENTATION.md) · [Parameters](flute/voice.rs) |
| [Alto flute / アルトフルート](alto-flute/DESIGN.md) | AFL | [Design](alto-flute/DESIGN.en.md) · [Build](alto-flute/IMPLEMENTATION.md) · [Parameters](alto-flute/voice.rs) |
| [Bass flute / バスフルート](bass-flute/DESIGN.md) | BFL | [Design](bass-flute/DESIGN.en.md) · [Build](bass-flute/IMPLEMENTATION.md) · [Parameters](bass-flute/voice.rs) |
| [Recorder / リコーダー](recorder/DESIGN.md) | REC | [Design](recorder/DESIGN.en.md) · [Build](recorder/IMPLEMENTATION.md) · [Parameters](recorder/voice.rs) |
| [Oboe / オーボエ](oboe/DESIGN.md) | OBO | [Design](oboe/DESIGN.en.md) · [Build](oboe/IMPLEMENTATION.md) · [Parameters](oboe/voice.rs) |
| [Oboe d’amore / オーボエ・ダモーレ](oboe-damore/DESIGN.md) | ODA | [Design](oboe-damore/DESIGN.en.md) · [Build](oboe-damore/IMPLEMENTATION.md) · [Parameters](oboe-damore/voice.rs) |
| [English horn / イングリッシュホルン](english-horn/DESIGN.md) | EHN | [Design](english-horn/DESIGN.en.md) · [Build](english-horn/IMPLEMENTATION.md) · [Parameters](english-horn/voice.rs) |
| [Clarinet / クラリネット](clarinet/DESIGN.md) | CLR | [Design](clarinet/DESIGN.en.md) · [Build](clarinet/IMPLEMENTATION.md) · [Parameters](clarinet/voice.rs) |
| [E-flat clarinet / E♭クラリネット（エスクラ）](eb-clarinet/DESIGN.md) | ECL | [Design](eb-clarinet/DESIGN.en.md) · [Build](eb-clarinet/IMPLEMENTATION.md) · [Parameters](eb-clarinet/voice.rs) |
| [Bass clarinet / バスクラリネット](bass-clarinet/DESIGN.md) | BCL | [Design](bass-clarinet/DESIGN.en.md) · [Build](bass-clarinet/IMPLEMENTATION.md) · [Parameters](bass-clarinet/voice.rs) |
| [Contrabass clarinet / コントラバスクラリネット](contrabass-clarinet/DESIGN.md) | CCL | [Design](contrabass-clarinet/DESIGN.en.md) · [Build](contrabass-clarinet/IMPLEMENTATION.md) · [Parameters](contrabass-clarinet/voice.rs) |
| [Bassoon / ファゴット](bassoon/DESIGN.md) | BSN | [Design](bassoon/DESIGN.en.md) · [Build](bassoon/IMPLEMENTATION.md) · [Parameters](bassoon/voice.rs) |
| [Contrabassoon / コントラファゴット](contrabassoon/DESIGN.md) | CBS | [Design](contrabassoon/DESIGN.en.md) · [Build](contrabassoon/IMPLEMENTATION.md) · [Parameters](contrabassoon/voice.rs) |
| [Soprano saxophone / ソプラノサックス](soprano-saxophone/DESIGN.md) | SSX | [Design](soprano-saxophone/DESIGN.en.md) · [Build](soprano-saxophone/IMPLEMENTATION.md) · [Parameters](soprano-saxophone/voice.rs) |
| [Alto saxophone / アルトサックス](alto-saxophone/DESIGN.md) | ASX | [Design](alto-saxophone/DESIGN.en.md) · [Build](alto-saxophone/IMPLEMENTATION.md) · [Parameters](alto-saxophone/voice.rs) |
| [Tenor saxophone / テナーサックス](tenor-saxophone/DESIGN.md) | TSX | [Design](tenor-saxophone/DESIGN.en.md) · [Build](tenor-saxophone/IMPLEMENTATION.md) · [Parameters](tenor-saxophone/voice.rs) |
| [Baritone saxophone / バリトンサックス](baritone-saxophone/DESIGN.md) | BSX | [Design](baritone-saxophone/DESIGN.en.md) · [Build](baritone-saxophone/IMPLEMENTATION.md) · [Parameters](baritone-saxophone/voice.rs) |

## Brass

| Instrument | ID | Model |
|---|---|---|
| [Trumpet / トランペット](trumpet/DESIGN.md) | TPT | [Design](trumpet/DESIGN.en.md) · [Build](trumpet/IMPLEMENTATION.md) · [Parameters](trumpet/voice.rs) |
| [Piccolo trumpet / ピッコロトランペット](piccolo-trumpet/DESIGN.md) | PTP | [Design](piccolo-trumpet/DESIGN.en.md) · [Build](piccolo-trumpet/IMPLEMENTATION.md) · [Parameters](piccolo-trumpet/voice.rs) |
| [Cornet / コルネット](cornet/DESIGN.md) | COR | [Design](cornet/DESIGN.en.md) · [Build](cornet/IMPLEMENTATION.md) · [Parameters](cornet/voice.rs) |
| [Flugelhorn / フリューゲルホルン](flugelhorn/DESIGN.md) | FLH | [Design](flugelhorn/DESIGN.en.md) · [Build](flugelhorn/IMPLEMENTATION.md) · [Parameters](flugelhorn/voice.rs) |
| [French horn / ホルン](horn/DESIGN.md) | HRN | [Design](horn/DESIGN.en.md) · [Build](horn/IMPLEMENTATION.md) · [Parameters](horn/voice.rs) |
| [Tenor trombone / トロンボーン](trombone/DESIGN.md) | TBN | [Design](trombone/DESIGN.en.md) · [Build](trombone/IMPLEMENTATION.md) · [Parameters](trombone/voice.rs) |
| [Alto trombone / アルトトロンボーン](alto-trombone/DESIGN.md) | ATB | [Design](alto-trombone/DESIGN.en.md) · [Build](alto-trombone/IMPLEMENTATION.md) · [Parameters](alto-trombone/voice.rs) |
| [Bass trombone / バストロンボーン](bass-trombone/DESIGN.md) | BTB | [Design](bass-trombone/DESIGN.en.md) · [Build](bass-trombone/IMPLEMENTATION.md) · [Parameters](bass-trombone/voice.rs) |
| [Euphonium / ユーフォニアム](euphonium/DESIGN.md) | EUP | [Design](euphonium/DESIGN.en.md) · [Build](euphonium/IMPLEMENTATION.md) · [Parameters](euphonium/voice.rs) |
| [Baritone horn / バリトンホーン](baritone-horn/DESIGN.md) | BRH | [Design](baritone-horn/DESIGN.en.md) · [Build](baritone-horn/IMPLEMENTATION.md) · [Parameters](baritone-horn/voice.rs) |
| [Tuba / チューバ](tuba/DESIGN.md) | TUB | [Design](tuba/DESIGN.en.md) · [Build](tuba/IMPLEMENTATION.md) · [Parameters](tuba/voice.rs) |
| [Sousaphone / スーザフォン](sousaphone/DESIGN.md) | SUS | [Design](sousaphone/DESIGN.en.md) · [Build](sousaphone/IMPLEMENTATION.md) · [Parameters](sousaphone/voice.rs) |
| [Wagner tuba / ワーグナーチューバ](wagner-tuba/DESIGN.md) | WGT | [Design](wagner-tuba/DESIGN.en.md) · [Build](wagner-tuba/IMPLEMENTATION.md) · [Parameters](wagner-tuba/voice.rs) |

## Keyboards and free reeds

| Instrument | ID | Model |
|---|---|---|
| [Piano / ピアノ](piano/PLAN.md) | PNO | [Design](piano/DESIGN.en.md) · [Build](piano/IMPLEMENTATION.md) · [Grand piano](piano/physics/) |
| [Harpsichord / チェンバロ](harpsichord/DESIGN.md) | HPS | [Design](harpsichord/DESIGN.en.md) · [Build](harpsichord/IMPLEMENTATION.md) · [Parameters](harpsichord/voice.rs) |
| [Clavichord / クラヴィコード](clavichord/DESIGN.md) | CVD | [Design](clavichord/DESIGN.en.md) · [Build](clavichord/IMPLEMENTATION.md) · [Parameters](clavichord/voice.rs) |
| [Pipe organ / パイプオルガン](pipe-organ/DESIGN.md) | ORG | [Design](pipe-organ/DESIGN.en.md) · [Build](pipe-organ/IMPLEMENTATION.md) · [Parameters](pipe-organ/voice.rs) |
| [Reed organ / リードオルガン](reed-organ/DESIGN.md) | ROR | [Design](reed-organ/DESIGN.en.md) · [Build](reed-organ/IMPLEMENTATION.md) · [Parameters](reed-organ/voice.rs) |
| [Electric piano / エレクトリックピアノ](electric-piano/DESIGN.md) | EPN | [Design](electric-piano/DESIGN.en.md) · [Build](electric-piano/IMPLEMENTATION.md) · [Parameters](electric-piano/voice.rs) |
| [Clavinet / クラビネット](clavinet/DESIGN.md) | CLV | [Design](clavinet/DESIGN.en.md) · [Build](clavinet/IMPLEMENTATION.md) · [Parameters](clavinet/voice.rs) |
| [Celesta / チェレスタ](celesta/DESIGN.md) | CEL | [Design](celesta/DESIGN.en.md) · [Build](celesta/IMPLEMENTATION.md) · [Parameters](celesta/voice.rs) |
| [Accordion / アコーディオン](accordion/DESIGN.md) | ACC | [Design](accordion/DESIGN.en.md) · [Build](accordion/IMPLEMENTATION.md) · [Parameters](accordion/voice.rs) |
| [Bandoneon / バンドネオン](bandoneon/DESIGN.md) | BDN | [Design](bandoneon/DESIGN.en.md) · [Build](bandoneon/IMPLEMENTATION.md) · [Parameters](bandoneon/voice.rs) |
| [Harmonica / ハーモニカ](harmonica/DESIGN.md) | HCA | [Design](harmonica/DESIGN.en.md) · [Build](harmonica/IMPLEMENTATION.md) · [Parameters](harmonica/voice.rs) |
| [Melodica / 鍵盤ハーモニカ](melodica/DESIGN.md) | MLD | [Design](melodica/DESIGN.en.md) · [Build](melodica/IMPLEMENTATION.md) · [Parameters](melodica/voice.rs) |

## Tuned percussion

| Instrument | ID | Model |
|---|---|---|
| [Timpani / ティンパニ](timpani/DESIGN.md) | TMP | [Design](timpani/DESIGN.en.md) · [Build](timpani/IMPLEMENTATION.md) · [Parameters](timpani/voice.rs) |
| [Glockenspiel / グロッケンシュピール](glockenspiel/DESIGN.md) | GLK | [Design](glockenspiel/DESIGN.en.md) · [Build](glockenspiel/IMPLEMENTATION.md) · [Parameters](glockenspiel/voice.rs) |
| [Xylophone / シロフォン](xylophone/DESIGN.md) | XYL | [Design](xylophone/DESIGN.en.md) · [Build](xylophone/IMPLEMENTATION.md) · [Parameters](xylophone/voice.rs) |
| [Marimba / マリンバ](marimba/DESIGN.md) | MRB | [Design](marimba/DESIGN.en.md) · [Build](marimba/IMPLEMENTATION.md) · [Parameters](marimba/voice.rs) |
| [Vibraphone / ビブラフォン](vibraphone/DESIGN.md) | VIB | [Design](vibraphone/DESIGN.en.md) · [Build](vibraphone/IMPLEMENTATION.md) · [Parameters](vibraphone/voice.rs) |
| [Tubular bells / チューブラーベル](tubular-bells/DESIGN.md) | TBL | [Design](tubular-bells/DESIGN.en.md) · [Build](tubular-bells/IMPLEMENTATION.md) · [Parameters](tubular-bells/voice.rs) |
| [Steelpan / スティールパン](steelpan/DESIGN.md) | STP | [Design](steelpan/DESIGN.en.md) · [Build](steelpan/IMPLEMENTATION.md) · [Parameters](steelpan/voice.rs) |
| [Handpan / ハンドパン](handpan/DESIGN.md) | HDP | [Design](handpan/DESIGN.en.md) · [Build](handpan/IMPLEMENTATION.md) · [Parameters](handpan/voice.rs) |

## Drums and membranes

| Instrument | ID | Model |
|---|---|---|
| [Concert bass drum / コンサートバスドラム（グランカッサ）](orchestral-bass-drum/DESIGN.md) | OBD | [Design](orchestral-bass-drum/DESIGN.en.md) · [Build](orchestral-bass-drum/IMPLEMENTATION.md) · [Parameters](orchestral-bass-drum/voice.rs) |
| [Kick drum / キックドラム](bass-drum/DESIGN.md) | KCK | [Design](bass-drum/DESIGN.en.md) · [Build](bass-drum/IMPLEMENTATION.md) · [Parameters](bass-drum/voice.rs) |
| [Snare drum / スネアドラム](snare-drum/DESIGN.md) | SNR | [Design](snare-drum/DESIGN.en.md) · [Build](snare-drum/IMPLEMENTATION.md) · [Parameters](snare-drum/voice.rs) |
| [Tom-tom / タムタム（ドラム）](tom-tom/DESIGN.md) | TOM | [Design](tom-tom/DESIGN.en.md) · [Build](tom-tom/IMPLEMENTATION.md) · [Parameters](tom-tom/voice.rs) |
| [Floor tom / フロアタム](floor-tom/DESIGN.md) | FTM | [Design](floor-tom/DESIGN.en.md) · [Build](floor-tom/IMPLEMENTATION.md) · [Parameters](floor-tom/voice.rs) |
| [Rototom / ロートタム](rototom/DESIGN.md) | RTM | [Design](rototom/DESIGN.en.md) · [Build](rototom/IMPLEMENTATION.md) · [Parameters](rototom/voice.rs) |
| [Conga / コンガ](conga/DESIGN.md) | CNG | [Design](conga/DESIGN.en.md) · [Build](conga/IMPLEMENTATION.md) · [Parameters](conga/voice.rs) |
| [Bongos / ボンゴ](bongos/DESIGN.md) | BNG | [Design](bongos/DESIGN.en.md) · [Build](bongos/IMPLEMENTATION.md) · [Parameters](bongos/voice.rs) |
| [Djembe / ジャンベ](djembe/DESIGN.md) | DJM | [Design](djembe/DESIGN.en.md) · [Build](djembe/IMPLEMENTATION.md) · [Parameters](djembe/voice.rs) |
| [Tabla / タブラ](tabla/DESIGN.md) | TBA | [Design](tabla/DESIGN.en.md) · [Build](tabla/IMPLEMENTATION.md) · [Parameters](tabla/voice.rs) |
| [Frame drum / フレームドラム](frame-drum/DESIGN.md) | FRD | [Design](frame-drum/DESIGN.en.md) · [Build](frame-drum/IMPLEMENTATION.md) · [Parameters](frame-drum/voice.rs) |
| [Tambourine / タンバリン](tambourine/DESIGN.md) | TMB | [Design](tambourine/DESIGN.en.md) · [Build](tambourine/IMPLEMENTATION.md) · [Parameters](tambourine/voice.rs) |
| [Talking drum / トーキングドラム](talking-drum/DESIGN.md) | TKD | [Design](talking-drum/DESIGN.en.md) · [Build](talking-drum/IMPLEMENTATION.md) · [Parameters](talking-drum/voice.rs) |

## Cymbals and auxiliary percussion

| Instrument | ID | Model |
|---|---|---|
| [Clash cymbals / ハンドシンバル](cymbals/DESIGN.md) | CYM | [Design](cymbals/DESIGN.en.md) · [Build](cymbals/IMPLEMENTATION.md) · [Parameters](cymbals/voice.rs) |
| [Crash cymbal / クラッシュシンバル](crash-cymbal/DESIGN.md) | CRC | [Design](crash-cymbal/DESIGN.en.md) · [Build](crash-cymbal/IMPLEMENTATION.md) · [Parameters](crash-cymbal/voice.rs) |
| [Ride cymbal / ライドシンバル](ride-cymbal/DESIGN.md) | RDC | [Design](ride-cymbal/DESIGN.en.md) · [Build](ride-cymbal/IMPLEMENTATION.md) · [Parameters](ride-cymbal/voice.rs) |
| [Hi-hat / ハイハット](hi-hat/DESIGN.md) | HHT | [Design](hi-hat/DESIGN.en.md) · [Build](hi-hat/IMPLEMENTATION.md) · [Parameters](hi-hat/voice.rs) |
| [Tam-tam / 銅鑼（タムタム）](tam-tam/DESIGN.md) | TTM | [Design](tam-tam/DESIGN.en.md) · [Build](tam-tam/IMPLEMENTATION.md) · [Parameters](tam-tam/voice.rs) |
| [Triangle / トライアングル](triangle/DESIGN.md) | TRI | [Design](triangle/DESIGN.en.md) · [Build](triangle/IMPLEMENTATION.md) · [Parameters](triangle/voice.rs) |
| [Castanets / カスタネット](castanets/DESIGN.md) | CST | [Design](castanets/DESIGN.en.md) · [Build](castanets/IMPLEMENTATION.md) · [Parameters](castanets/voice.rs) |
| [Wood block / ウッドブロック](wood-block/DESIGN.md) | WBL | [Design](wood-block/DESIGN.en.md) · [Build](wood-block/IMPLEMENTATION.md) · [Parameters](wood-block/voice.rs) |

## Japanese instruments

| Instrument | ID | Model |
|---|---|---|
| [Koto / 箏](koto/DESIGN.md) | KTO | [Design](koto/DESIGN.en.md) · [Build](koto/IMPLEMENTATION.md) · [Parameters](koto/voice.rs) |
| [Shamisen / 三味線](shamisen/DESIGN.md) | SHM | [Design](shamisen/DESIGN.en.md) · [Build](shamisen/IMPLEMENTATION.md) · [Parameters](shamisen/voice.rs) |
| [Biwa / 琵琶](biwa/DESIGN.md) | BWA | [Design](biwa/DESIGN.en.md) · [Build](biwa/IMPLEMENTATION.md) · [Parameters](biwa/voice.rs) |
| [Shakuhachi / 尺八](shakuhachi/DESIGN.md) | SKH | [Design](shakuhachi/DESIGN.en.md) · [Build](shakuhachi/IMPLEMENTATION.md) · [Parameters](shakuhachi/voice.rs) |
| [Shinobue / 篠笛](shinobue/DESIGN.md) | SHB | [Design](shinobue/DESIGN.en.md) · [Build](shinobue/IMPLEMENTATION.md) · [Parameters](shinobue/voice.rs) |
| [Shō / 笙](sho/DESIGN.md) | SHO | [Design](sho/DESIGN.en.md) · [Build](sho/IMPLEMENTATION.md) · [Parameters](sho/voice.rs) |
| [Hichiriki / 篳篥](hichiriki/DESIGN.md) | HCK | [Design](hichiriki/DESIGN.en.md) · [Build](hichiriki/IMPLEMENTATION.md) · [Parameters](hichiriki/voice.rs) |
| [Taiko / 和太鼓](taiko/DESIGN.md) | TAI | [Design](taiko/DESIGN.en.md) · [Build](taiko/IMPLEMENTATION.md) · [Parameters](taiko/voice.rs) |
| [Kotsuzumi / 小鼓](tsuzumi/DESIGN.md) | TZM | [Design](tsuzumi/DESIGN.en.md) · [Build](tsuzumi/IMPLEMENTATION.md) · [Parameters](tsuzumi/voice.rs) |

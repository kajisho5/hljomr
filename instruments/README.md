# Instrument catalog

[HLJOMR](../README.md) · [日本語](README.ja.md) · [Ensembles](../ensembles/) · [How to play a note](../shared/voices/)

Use the [individual DOI](../docs/disclosure/I-073/) for one instrument or the [collection DOI](https://doi.org/10.5281/zenodo.25823373) for the full set. See the [source paths and measurements](../docs/disclosure/I-067/instruments.md).

The piano and violin have their own engines. For the other 98 instruments, use the three-letter ID below to play a two-second note. For example, from the repository root, run this command to hear the cello.

```sh
cargo run --release --offline --locked --manifest-path shared/voices/Cargo.toml -- VCL | ffplay -nodisp -autoexit -f f32le -ar 48000 -i -
```

Select a name to open the original design notes in Japanese. The last column links to the working model or the parameters behind the sound. Some experiments in the notes are still proposals.

## Bowed strings

| Instrument | ID | Model |
|---|---|---|
| [Violin / バイオリン](violin/PLAN.md) | VLN | [Bowed string](violin/) |
| [Viola / ビオラ](viola/DESIGN.md) | VLA | [Parameters](viola/voice.rs) |
| [Cello / チェロ](cello/DESIGN.md) | VCL | [Parameters](cello/voice.rs) |
| [Double bass / コントラバス](double-bass/DESIGN.md) | DBS | [Parameters](double-bass/voice.rs) |
| [Viola da gamba / ヴィオラ・ダ・ガンバ](viola-da-gamba/DESIGN.md) | VDG | [Parameters](viola-da-gamba/voice.rs) |
| [Erhu / 二胡](erhu/DESIGN.md) | ERH | [Parameters](erhu/voice.rs) |

## Plucked strings and guitars

| Instrument | ID | Model |
|---|---|---|
| [Concert harp / ハープ](harp/DESIGN.md) | HRP | [Parameters](harp/voice.rs) |
| [Classical guitar / クラシックギター](classical-guitar/DESIGN.md) | CGT | [Parameters](classical-guitar/voice.rs) |
| [Steel-string acoustic guitar / スチール弦アコースティックギター](acoustic-guitar/DESIGN.md) | AGT | [Parameters](acoustic-guitar/voice.rs) |
| [Electric guitar / エレキギター](electric-guitar/DESIGN.md) | EGT | [Parameters](electric-guitar/voice.rs) |
| [Electric bass / エレキベース](electric-bass/DESIGN.md) | EBS | [Parameters](electric-bass/voice.rs) |
| [Ukulele / ウクレレ](ukulele/DESIGN.md) | UKE | [Parameters](ukulele/voice.rs) |
| [Mandolin / マンドリン](mandolin/DESIGN.md) | MDL | [Parameters](mandolin/voice.rs) |
| [Banjo / バンジョー](banjo/DESIGN.md) | BNJ | [Parameters](banjo/voice.rs) |
| [Lute / リュート](lute/DESIGN.md) | LUT | [Parameters](lute/voice.rs) |
| [Oud / ウード](oud/DESIGN.md) | OUD | [Parameters](oud/voice.rs) |
| [Sitar / シタール](sitar/DESIGN.md) | SIT | [Parameters](sitar/voice.rs) |
| [Bouzouki / ブズーキ](bouzouki/DESIGN.md) | BZK | [Parameters](bouzouki/voice.rs) |
| [Concert zither / ツィター](zither/DESIGN.md) | ZTH | [Parameters](zither/voice.rs) |

## Woodwinds

| Instrument | ID | Model |
|---|---|---|
| [Piccolo / ピッコロ](piccolo/DESIGN.md) | PIC | [Parameters](piccolo/voice.rs) |
| [Flute / フルート](flute/DESIGN.md) | FLT | [Parameters](flute/voice.rs) |
| [Alto flute / アルトフルート](alto-flute/DESIGN.md) | AFL | [Parameters](alto-flute/voice.rs) |
| [Bass flute / バスフルート](bass-flute/DESIGN.md) | BFL | [Parameters](bass-flute/voice.rs) |
| [Recorder / リコーダー](recorder/DESIGN.md) | REC | [Parameters](recorder/voice.rs) |
| [Oboe / オーボエ](oboe/DESIGN.md) | OBO | [Parameters](oboe/voice.rs) |
| [Oboe d’amore / オーボエ・ダモーレ](oboe-damore/DESIGN.md) | ODA | [Parameters](oboe-damore/voice.rs) |
| [English horn / イングリッシュホルン](english-horn/DESIGN.md) | EHN | [Parameters](english-horn/voice.rs) |
| [Clarinet / クラリネット](clarinet/DESIGN.md) | CLR | [Parameters](clarinet/voice.rs) |
| [E-flat clarinet / 小クラリネット（E♭）](eb-clarinet/DESIGN.md) | ECL | [Parameters](eb-clarinet/voice.rs) |
| [Bass clarinet / バスクラリネット](bass-clarinet/DESIGN.md) | BCL | [Parameters](bass-clarinet/voice.rs) |
| [Contrabass clarinet / コントラバスクラリネット](contrabass-clarinet/DESIGN.md) | CCL | [Parameters](contrabass-clarinet/voice.rs) |
| [Bassoon / ファゴット](bassoon/DESIGN.md) | BSN | [Parameters](bassoon/voice.rs) |
| [Contrabassoon / コントラファゴット](contrabassoon/DESIGN.md) | CBS | [Parameters](contrabassoon/voice.rs) |
| [Soprano saxophone / ソプラノサックス](soprano-saxophone/DESIGN.md) | SSX | [Parameters](soprano-saxophone/voice.rs) |
| [Alto saxophone / アルトサックス](alto-saxophone/DESIGN.md) | ASX | [Parameters](alto-saxophone/voice.rs) |
| [Tenor saxophone / テナーサックス](tenor-saxophone/DESIGN.md) | TSX | [Parameters](tenor-saxophone/voice.rs) |
| [Baritone saxophone / バリトンサックス](baritone-saxophone/DESIGN.md) | BSX | [Parameters](baritone-saxophone/voice.rs) |

## Brass

| Instrument | ID | Model |
|---|---|---|
| [Trumpet / トランペット](trumpet/DESIGN.md) | TPT | [Parameters](trumpet/voice.rs) |
| [Piccolo trumpet / ピッコロトランペット](piccolo-trumpet/DESIGN.md) | PTP | [Parameters](piccolo-trumpet/voice.rs) |
| [Cornet / コルネット](cornet/DESIGN.md) | COR | [Parameters](cornet/voice.rs) |
| [Flugelhorn / フリューゲルホルン](flugelhorn/DESIGN.md) | FLH | [Parameters](flugelhorn/voice.rs) |
| [French horn / ホルン](horn/DESIGN.md) | HRN | [Parameters](horn/voice.rs) |
| [Tenor trombone / トロンボーン](trombone/DESIGN.md) | TBN | [Parameters](trombone/voice.rs) |
| [Alto trombone / アルトトロンボーン](alto-trombone/DESIGN.md) | ATB | [Parameters](alto-trombone/voice.rs) |
| [Bass trombone / バストロンボーン](bass-trombone/DESIGN.md) | BTB | [Parameters](bass-trombone/voice.rs) |
| [Euphonium / ユーフォニアム](euphonium/DESIGN.md) | EUP | [Parameters](euphonium/voice.rs) |
| [Baritone horn / バリトンホーン](baritone-horn/DESIGN.md) | BRH | [Parameters](baritone-horn/voice.rs) |
| [Tuba / チューバ](tuba/DESIGN.md) | TUB | [Parameters](tuba/voice.rs) |
| [Sousaphone / スーザフォン](sousaphone/DESIGN.md) | SUS | [Parameters](sousaphone/voice.rs) |
| [Wagner tuba / ワーグナーチューバ](wagner-tuba/DESIGN.md) | WGT | [Parameters](wagner-tuba/voice.rs) |

## Keyboards and free reeds

| Instrument | ID | Model |
|---|---|---|
| [Piano / ピアノ](piano/PLAN.md) | PNO | [Grand piano](piano/physics/) |
| [Harpsichord / チェンバロ](harpsichord/DESIGN.md) | HPS | [Parameters](harpsichord/voice.rs) |
| [Clavichord / クラヴィコード](clavichord/DESIGN.md) | CVD | [Parameters](clavichord/voice.rs) |
| [Pipe organ / パイプオルガン](pipe-organ/DESIGN.md) | ORG | [Parameters](pipe-organ/voice.rs) |
| [Reed organ / リードオルガン](reed-organ/DESIGN.md) | ROR | [Parameters](reed-organ/voice.rs) |
| [Electric piano / エレクトリックピアノ](electric-piano/DESIGN.md) | EPN | [Parameters](electric-piano/voice.rs) |
| [Clavinet / クラビネット](clavinet/DESIGN.md) | CLV | [Parameters](clavinet/voice.rs) |
| [Celesta / チェレスタ](celesta/DESIGN.md) | CEL | [Parameters](celesta/voice.rs) |
| [Accordion / アコーディオン](accordion/DESIGN.md) | ACC | [Parameters](accordion/voice.rs) |
| [Bandoneon / バンドネオン](bandoneon/DESIGN.md) | BDN | [Parameters](bandoneon/voice.rs) |
| [Harmonica / ハーモニカ](harmonica/DESIGN.md) | HCA | [Parameters](harmonica/voice.rs) |
| [Melodica / 鍵盤ハーモニカ](melodica/DESIGN.md) | MLD | [Parameters](melodica/voice.rs) |

## Tuned percussion

| Instrument | ID | Model |
|---|---|---|
| [Timpani / ティンパニ](timpani/DESIGN.md) | TMP | [Parameters](timpani/voice.rs) |
| [Glockenspiel / グロッケンシュピール](glockenspiel/DESIGN.md) | GLK | [Parameters](glockenspiel/voice.rs) |
| [Xylophone / シロフォン](xylophone/DESIGN.md) | XYL | [Parameters](xylophone/voice.rs) |
| [Marimba / マリンバ](marimba/DESIGN.md) | MRB | [Parameters](marimba/voice.rs) |
| [Vibraphone / ビブラフォン](vibraphone/DESIGN.md) | VIB | [Parameters](vibraphone/voice.rs) |
| [Tubular bells / チューブラーベル](tubular-bells/DESIGN.md) | TBL | [Parameters](tubular-bells/voice.rs) |
| [Steelpan / スティールパン](steelpan/DESIGN.md) | STP | [Parameters](steelpan/voice.rs) |
| [Handpan / ハンドパン](handpan/DESIGN.md) | HDP | [Parameters](handpan/voice.rs) |

## Drums and membranes

| Instrument | ID | Model |
|---|---|---|
| [Concert bass drum / コンサートバスドラム](orchestral-bass-drum/DESIGN.md) | OBD | [Parameters](orchestral-bass-drum/voice.rs) |
| [Kick drum / キックドラム](bass-drum/DESIGN.md) | KCK | [Parameters](bass-drum/voice.rs) |
| [Snare drum / スネアドラム](snare-drum/DESIGN.md) | SNR | [Parameters](snare-drum/voice.rs) |
| [Tom-tom / タムタム（ドラム）](tom-tom/DESIGN.md) | TOM | [Parameters](tom-tom/voice.rs) |
| [Floor tom / フロアタム](floor-tom/DESIGN.md) | FTM | [Parameters](floor-tom/voice.rs) |
| [Rototom / ロートタム](rototom/DESIGN.md) | RTM | [Parameters](rototom/voice.rs) |
| [Conga / コンガ](conga/DESIGN.md) | CNG | [Parameters](conga/voice.rs) |
| [Bongos / ボンゴ](bongos/DESIGN.md) | BNG | [Parameters](bongos/voice.rs) |
| [Djembe / ジャンベ](djembe/DESIGN.md) | DJM | [Parameters](djembe/voice.rs) |
| [Tabla / タブラ](tabla/DESIGN.md) | TBA | [Parameters](tabla/voice.rs) |
| [Frame drum / フレームドラム](frame-drum/DESIGN.md) | FRD | [Parameters](frame-drum/voice.rs) |
| [Tambourine / タンバリン](tambourine/DESIGN.md) | TMB | [Parameters](tambourine/voice.rs) |
| [Talking drum / トーキングドラム](talking-drum/DESIGN.md) | TKD | [Parameters](talking-drum/voice.rs) |

## Cymbals and auxiliary percussion

| Instrument | ID | Model |
|---|---|---|
| [Clash cymbals / 合わせシンバル](cymbals/DESIGN.md) | CYM | [Parameters](cymbals/voice.rs) |
| [Crash cymbal / クラッシュシンバル](crash-cymbal/DESIGN.md) | CRC | [Parameters](crash-cymbal/voice.rs) |
| [Ride cymbal / ライドシンバル](ride-cymbal/DESIGN.md) | RDC | [Parameters](ride-cymbal/voice.rs) |
| [Hi-hat / ハイハット](hi-hat/DESIGN.md) | HHT | [Parameters](hi-hat/voice.rs) |
| [Tam-tam / タムタム（銅鑼）](tam-tam/DESIGN.md) | TTM | [Parameters](tam-tam/voice.rs) |
| [Triangle / トライアングル](triangle/DESIGN.md) | TRI | [Parameters](triangle/voice.rs) |
| [Castanets / カスタネット](castanets/DESIGN.md) | CST | [Parameters](castanets/voice.rs) |
| [Wood block / ウッドブロック](wood-block/DESIGN.md) | WBL | [Parameters](wood-block/voice.rs) |

## Japanese instruments

| Instrument | ID | Model |
|---|---|---|
| [Koto / 箏](koto/DESIGN.md) | KTO | [Parameters](koto/voice.rs) |
| [Shamisen / 三味線](shamisen/DESIGN.md) | SHM | [Parameters](shamisen/voice.rs) |
| [Biwa / 琵琶](biwa/DESIGN.md) | BWA | [Parameters](biwa/voice.rs) |
| [Shakuhachi / 尺八](shakuhachi/DESIGN.md) | SKH | [Parameters](shakuhachi/voice.rs) |
| [Shinobue / 篠笛](shinobue/DESIGN.md) | SHB | [Parameters](shinobue/voice.rs) |
| [Shō / 笙](sho/DESIGN.md) | SHO | [Parameters](sho/voice.rs) |
| [Hichiriki / 篳篥](hichiriki/DESIGN.md) | HCK | [Parameters](hichiriki/voice.rs) |
| [Taiko / 和太鼓](taiko/DESIGN.md) | TAI | [Parameters](taiko/voice.rs) |
| [Kotsuzumi / 小鼓](tsuzumi/DESIGN.md) | TZM | [Parameters](tsuzumi/voice.rs) |

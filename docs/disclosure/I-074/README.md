# How to tell 100 instrument models apart

**HLJOMR · I-074 · 31 December 2026 JST**

[Patent review](prior-art.md) · [19 grant records](grants.csv) · [Test protocol](protocol.md) · [Measured similarities](identity.csv) · [Software citations](../I-073/)

A koto player presses the string on the far side of the bridge. After the finger comes back up, does the pitch return along the same path? A pitch bend can reproduce a rise. The proposed experiment checks whether slip at the bridge also explains the return. Every design below names a mechanism, a competing explanation and a result that would count against the mechanism.

## Where to begin

The first 15 studies prioritize interactions that are easy to hide in a finished mix and can be tested by isolating one path. Consider the two reeds of a harmonica, the old string during a violin crossing or a silent piano key held while a different note is struck. The remaining studies are organized around shared test equipment and model families. Order reflects research priorities. No legal novelty ranking is implied.

These are **proposed experiments** on top of the [existing engines](../../../instruments/). The original Japanese plans are retained. The software DOIs identify the earlier I-067 sources. Cite the Git revision of I-074 separately for these designs. The patent review covers selected US claims by mechanism and a set of technical references. It does not cover every relevant patent in every country. Public disclosure can affect our own filing options and does not prevent others from making implementations under the project license.

## Results from the current engines

The existing tests compare instruments on their own reference notes and compare brass at middle C. We also ran **all 98 single-note models** at the same three note numbers and the same effort. At each note we compared all 4,753 unordered pairs. None of the 14,259 comparisons triggered the proportional-signal test. The most similar pairs merit listening tests with real fingering and phrase context.

| MIDI input | Closest pair | Absolute cosine |
| --- | --- | ---: |
| 48 | Clarinet and E-flat clarinet | 0.99883310 |
| 60 | Clarinet and E-flat clarinet | 0.99840328 |
| 72 | Baritone horn and bass trombone | 0.99888139 |

Each preview is a two-second, 48 kHz mono signal at touch 0.61, including the CLI end fade. We divide each clip by its Euclidean norm and take the absolute dot product without time alignment. The [results](identity.csv) give the nearest other instrument per note and model. The check rejects silence, invalid audio and proportional copies within 1e−10 of unity, even at reversed polarity. It will miss delayed or filtered copies. The comparison includes pitches outside normal ranges and is sensitive to phase. It cannot determine authenticity. Do not add noise, phase shifts or detuning solely to decrease similarity.

All 392 reference renders also reproduced the [I-059 results](../I-059/results.csv), including their PCM digests. The [violin](../I-059/violin.csv) passed all 372 existing stroke tests. The [piano](../I-059/felt.csv) produced eight distinguishable reference and felt pairs. Both CSVs matched the I-059 tables byte for byte on this Linux run. These tests have different inputs from the 98-model screen. We changed no DSP. The new mechanisms, listening trials and independent calibration remain untested.

## Reproduce the checks

Use a full Git clone, Python with NumPy, Rust and Cargo. From the repository root run the following in Bash. For an exact historical comparison use the I-074 tree. If an engine changes, preserve the old results and report a new study.

```sh
set -eo pipefail
export OPENBLAS_NUM_THREADS=1
out=$(mktemp -d)
python3 tools/check_designs.py
python3 shared/voices/test_identity.py
cargo build --release --locked --offline --manifest-path shared/voices/Cargo.toml
python3 shared/voices/identity.py shared/voices/target/release/hljomr-voices > "$out/identity.csv"
cmp "$out/identity.csv" docs/disclosure/I-074/identity.csv
(cd instruments/violin && cargo run --release --locked --offline --example probe | python3 measure.py > "$out/violin.csv")
(cd instruments/piano/physics && cargo run --release --locked --offline --example felt | python3 examples/felt.py > "$out/felt.csv")
for name in violin felt; do cmp "$out/$name.csv" "docs/disclosure/I-059/$name.csv"; done
```

## Design index

| Order | Model | Proposed comparison | Patent references |
| ---: | --- | --- | --- |
| 1 | [Koto (KTO)](../../../instruments/koto/DESIGN.en.md) | Slip memory at a movable bridge | [5781461](prior-art.md#us5781461) · [5512705](prior-art.md#us5512705) · [5578780](prior-art.md#us5578780) |
| 2 | [Shō (SHO)](../../../instruments/sho/DESIGN.en.md) | A held pipe as a pressure probe | [5286913](prior-art.md#us5286913) · [5290969](prior-art.md#us5290969) · [5192825](prior-art.md#us5192825) |
| 3 | [Kotsuzumi (TZM)](../../../instruments/tsuzumi/DESIGN.en.md) | Cord squeeze before and after impact | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 4 | [Sitar (SIT)](../../../instruments/sitar/DESIGN.en.md) | A moving jawari contact and a passive string | [5777255](prior-art.md#us5777255) · [5157216](prior-art.md#us5157216) · [5512705](prior-art.md#us5512705) |
| 5 | [Erhu (ERH)](../../../instruments/erhu/DESIGN.en.md) | Reversal of the bow between the strings | [5290969](prior-art.md#us5290969) · [5512705](prior-art.md#us5512705) · [5781461](prior-art.md#us5781461) |
| 6 | [Harmonica (HCA)](../../../instruments/harmonica/DESIGN.en.md) | Bend from two opposing reeds | [5286913](prior-art.md#us5286913) · [5290969](prior-art.md#us5290969) · [5192825](prior-art.md#us5192825) |
| 7 | [Snare drum (SNR)](../../../instruments/snare-drum/DESIGN.en.md) | Wire chatter tied to the bottom skin | [5157216](prior-art.md#us5157216) · [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) |
| 8 | [Hi-hat (HHT)](../../../instruments/hi-hat/DESIGN.en.md) | Pedal closure with surviving plate motion | [5777255](prior-art.md#us5777255) · [5317104](prior-art.md#us5317104) · [12793682](prior-art.md#us12793682) |
| 9 | [Concert harp (HRP)](../../../instruments/harp/DESIGN.en.md) | Pedal motion while neighbouring strings ring | [5781461](prior-art.md#us5781461) · [5512705](prior-art.md#us5512705) · [5578780](prior-art.md#us5578780) |
| 10 | [Piano (PNO)](../../../instruments/piano/DESIGN.en.md) | Where does a silent key’s energy come from? | [5286915](prior-art.md#us5286915) · [5290969](prior-art.md#us5290969) · [5777255](prior-art.md#us5777255) · [5403969](prior-art.md#us5403969) |
| 11 | [Violin (VLN)](../../../instruments/violin/DESIGN.en.md) | Bow transfer with a common bridge | [5290969](prior-art.md#us5290969) · [5512705](prior-art.md#us5512705) · [5781461](prior-art.md#us5781461) |
| 12 | [Shamisen (SHM)](../../../instruments/shamisen/DESIGN.en.md) | Sawari from a remote string | [5777255](prior-art.md#us5777255) · [5157216](prior-art.md#us5157216) · [5512705](prior-art.md#us5512705) |
| 13 | [Tabla (TBA)](../../../instruments/tabla/DESIGN.en.md) | Distributed mass of the syahi | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 14 | [Shakuhachi (SKH)](../../../instruments/shakuhachi/DESIGN.en.md) | Separating meri angle from head coverage | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [5192825](prior-art.md#us5192825) |
| 15 | [Cello (VCL)](../../../instruments/cello/DESIGN.en.md) | Wolf beating under a continuous stop | [5512705](prior-art.md#us5512705) · [5587548](prior-art.md#us5587548) · [5578780](prior-art.md#us5578780) |
| 16 | [Viola (VLA)](../../../instruments/viola/DESIGN.en.md) | Air mode versus bow capture | [5512705](prior-art.md#us5512705) · [5587548](prior-art.md#us5587548) · [5578780](prior-art.md#us5578780) |
| 17 | [Double bass (DBS)](../../../instruments/double-bass/DESIGN.en.md) | Switching from arco to pizzicato under load | [5512705](prior-art.md#us5512705) · [5587548](prior-art.md#us5587548) · [5578780](prior-art.md#us5578780) |
| 18 | [Viola da gamba (VDG)](../../../instruments/viola-da-gamba/DESIGN.en.md) | A tied fret and a lossy finger | [5512705](prior-art.md#us5512705) · [5587548](prior-art.md#us5587548) · [5578780](prior-art.md#us5578780) |
| 19 | [Classical guitar (CGT)](../../../instruments/classical-guitar/DESIGN.en.md) | Flesh release followed by nail release | [4649783](prior-art.md#us4649783) · [5587548](prior-art.md#us5587548) · [5777255](prior-art.md#us5777255) |
| 20 | [Steel-string acoustic guitar (AGT)](../../../instruments/acoustic-guitar/DESIGN.en.md) | Pick width versus the air resonance | [4649783](prior-art.md#us4649783) · [5587548](prior-art.md#us5587548) · [5777255](prior-art.md#us5777255) |
| 21 | [Electric guitar (EGT)](../../../instruments/electric-guitar/DESIGN.en.md) | Pickup position in physical coordinates | [5512705](prior-art.md#us5512705) · [4649783](prior-art.md#us4649783) |
| 22 | [Electric bass (EBS)](../../../instruments/electric-bass/DESIGN.en.md) | A moving sequence of fret collisions | [5777255](prior-art.md#us5777255) · [5157216](prior-art.md#us5157216) · [5512705](prior-art.md#us5512705) |
| 23 | [Ukulele (UKE)](../../../instruments/ukulele/DESIGN.en.md) | Re-entrant tuning and energy into open strings | [5290969](prior-art.md#us5290969) · [5587548](prior-art.md#us5587548) |
| 24 | [Mandolin (MDL)](../../../instruments/mandolin/DESIGN.en.md) | Pick direction across a paired course | [5290969](prior-art.md#us5290969) · [5587548](prior-art.md#us5587548) |
| 25 | [Banjo (BNJ)](../../../instruments/banjo/DESIGN.en.md) | Rocking of a two-foot bridge | [4649783](prior-art.md#us4649783) · [5587548](prior-art.md#us5587548) · [5777255](prior-art.md#us5777255) |
| 26 | [Lute (LUT)](../../../instruments/lute/DESIGN.en.md) | Staggered release of a gut course | [5290969](prior-art.md#us5290969) · [5587548](prior-art.md#us5587548) |
| 27 | [Oud (OUD)](../../../instruments/oud/DESIGN.en.md) | A fretless stop moving across two strings | [5781461](prior-art.md#us5781461) · [5512705](prior-art.md#us5512705) · [5578780](prior-art.md#us5578780) |
| 28 | [Bouzouki (BZK)](../../../instruments/bouzouki/DESIGN.en.md) | Downstroke versus upstroke across octave courses | [5290969](prior-art.md#us5290969) · [5587548](prior-art.md#us5587548) |
| 29 | [Concert zither (ZTH)](../../../instruments/zither/DESIGN.en.md) | Separating melody and accompaniment paths | [5290969](prior-art.md#us5290969) · [5587548](prior-art.md#us5587548) |
| 30 | [Piccolo (PIC)](../../../instruments/piccolo/DESIGN.en.md) | Jet path versus short-pipe end correction | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [5192825](prior-art.md#us5192825) |
| 31 | [Flute (FLT)](../../../instruments/flute/DESIGN.en.md) | Different thresholds on the way up and down | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [5192825](prior-art.md#us5192825) |
| 32 | [Alto flute (AFL)](../../../instruments/alto-flute/DESIGN.en.md) | Wide jet versus wide-bore loss | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [5192825](prior-art.md#us5192825) |
| 33 | [Bass flute (BFL)](../../../instruments/bass-flute/DESIGN.en.md) | A folded head joint at constant travel time | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [5192825](prior-art.md#us5192825) |
| 34 | [Recorder (REC)](../../../instruments/recorder/DESIGN.en.md) | Window jet and leaking thumb hole | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [5192825](prior-art.md#us5192825) |
| 35 | [Oboe (OBO)](../../../instruments/oboe/DESIGN.en.md) | Two blades with unequal closing times | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [12802668](prior-art.md#us12802668) |
| 36 | [Oboe d’amore (ODA)](../../../instruments/oboe-damore/DESIGN.en.md) | Bulb volume and exit neck | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [12802668](prior-art.md#us12802668) |
| 37 | [English horn (EHN)](../../../instruments/english-horn/DESIGN.en.md) | Bocal length versus bulb loading | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [12802668](prior-art.md#us12802668) |
| 38 | [Clarinet (CLR)](../../../instruments/clarinet/DESIGN.en.md) | A register vent that competes with the fundamental | [12802668](prior-art.md#us12802668) · [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) |
| 39 | [E-flat clarinet (ECL)](../../../instruments/eb-clarinet/DESIGN.en.md) | Reed stiffness on a shortened cylindrical bore | [12802668](prior-art.md#us12802668) · [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) |
| 40 | [Bass clarinet (BCL)](../../../instruments/bass-clarinet/DESIGN.en.md) | Leaking low key versus slow tonguing | [12802668](prior-art.md#us12802668) · [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) |
| 41 | [Contrabass clarinet (CCL)](../../../instruments/contrabass-clarinet/DESIGN.en.md) | Where a long folded bore loses energy | [12802668](prior-art.md#us12802668) · [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) |
| 42 | [Bassoon (BSN)](../../../instruments/bassoon/DESIGN.en.md) | Bocal and boot reflections in isolation | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [12802668](prior-art.md#us12802668) |
| 43 | [Contrabassoon (CBS)](../../../instruments/contrabassoon/DESIGN.en.md) | Round-trip pressure memory at the lowest note | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [12802668](prior-art.md#us12802668) |
| 44 | [Soprano saxophone (SSX)](../../../instruments/soprano-saxophone/DESIGN.en.md) | Reconstructing the missing cone apex | [12802668](prior-art.md#us12802668) · [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) |
| 45 | [Alto saxophone (ASX)](../../../instruments/alto-saxophone/DESIGN.en.md) | Lip compression versus reed restraint | [12802668](prior-art.md#us12802668) · [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) |
| 46 | [Tenor saxophone (TSX)](../../../instruments/tenor-saxophone/DESIGN.en.md) | Neck taper and lower-lip damping | [12802668](prior-art.md#us12802668) · [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) |
| 47 | [Baritone saxophone (BSX)](../../../instruments/baritone-saxophone/DESIGN.en.md) | Bell and low tone holes as separate sources | [12802668](prior-art.md#us12802668) · [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) |
| 48 | [Trumpet (TPT)](../../../instruments/trumpet/DESIGN.en.md) | Steepening in the bore versus bell brightness | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 49 | [Piccolo trumpet (PTP)](../../../instruments/piccolo-trumpet/DESIGN.en.md) | Register selection on a short trumpet | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 50 | [Cornet (COR)](../../../instruments/cornet/DESIGN.en.md) | How early does the taper begin? | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 51 | [Flugelhorn (FLH)](../../../instruments/flugelhorn/DESIGN.en.md) | Deep cup versus long flare | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 52 | [French horn (HRN)](../../../instruments/horn/DESIGN.en.md) | Stopping the bell and moving the hand | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 53 | [Tenor trombone (TBN)](../../../instruments/trombone/DESIGN.en.md) | Losing resonance on a moving slide | [5781461](prior-art.md#us5781461) · [12818870](prior-art.md#us12818870) · [5578780](prior-art.md#us5578780) |
| 54 | [Alto trombone (ATB)](../../../instruments/alto-trombone/DESIGN.en.md) | The same slide error on a shorter bore | [5781461](prior-art.md#us5781461) · [12818870](prior-art.md#us12818870) · [5578780](prior-art.md#us5578780) |
| 55 | [Bass trombone (BTB)](../../../instruments/bass-trombone/DESIGN.en.md) | Independently moving two valve paths | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 56 | [Euphonium (EUP)](../../../instruments/euphonium/DESIGN.en.md) | Compensation length under valve combinations | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 57 | [Baritone horn (BRH)](../../../instruments/baritone-horn/DESIGN.en.md) | Bore impedance at equal player work | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 58 | [Tuba (TUB)](../../../instruments/tuba/DESIGN.en.md) | Pedal-note capture versus an imposed subharmonic | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 59 | [Sousaphone (SUS)](../../../instruments/sousaphone/DESIGN.en.md) | Forward bell versus a bent path | [6284965](prior-art.md#us6284965) · [12770606](prior-art.md#us12770606) · [4984276](prior-art.md#us4984276) |
| 60 | [Wagner tuba (WGT)](../../../instruments/wagner-tuba/DESIGN.en.md) | Horn mouthpiece on a widening body | [6284965](prior-art.md#us6284965) · [5286913](prior-art.md#us5286913) · [5578780](prior-art.md#us5578780) |
| 61 | [Harpsichord (HPS)](../../../instruments/harpsichord/DESIGN.en.md) | A jack that must clear the string on return | [5403969](prior-art.md#us5403969) · [5512705](prior-art.md#us5512705) · [5777255](prior-art.md#us5777255) |
| 62 | [Clavichord (CVD)](../../../instruments/clavichord/DESIGN.en.md) | Bebung with a tangent still touching | [5403969](prior-art.md#us5403969) · [5512705](prior-art.md#us5512705) · [5777255](prior-art.md#us5777255) |
| 63 | [Pipe organ (ORG)](../../../instruments/pipe-organ/DESIGN.en.md) | A held pipe during chord entry | [5286913](prior-art.md#us5286913) · [5290969](prior-art.md#us5290969) · [5403969](prior-art.md#us5403969) |
| 64 | [Reed organ (ROR)](../../../instruments/reed-organ/DESIGN.en.md) | A suction reservoir driven by feet | [5286913](prior-art.md#us5286913) · [5290969](prior-art.md#us5290969) · [5192825](prior-art.md#us5192825) |
| 65 | [Electric piano (EPN)](../../../instruments/electric-piano/DESIGN.en.md) | Mechanical tine beating versus pickup curvature | [5777255](prior-art.md#us5777255) · [5587548](prior-art.md#us5587548) |
| 66 | [Clavinet (CLV)](../../../instruments/clavinet/DESIGN.en.md) | Rubber contact and yarn muting | [5403969](prior-art.md#us5403969) · [5512705](prior-art.md#us5512705) · [5777255](prior-art.md#us5777255) |
| 67 | [Celesta (CEL)](../../../instruments/celesta/DESIGN.en.md) | Steel plate and box after damper contact | [5777255](prior-art.md#us5777255) · [5587548](prior-art.md#us5587548) · [5317104](prior-art.md#us5317104) |
| 68 | [Accordion (ACC)](../../../instruments/accordion/DESIGN.en.md) | Reversing bellows without a retrigger | [5286913](prior-art.md#us5286913) · [5290969](prior-art.md#us5290969) · [5192825](prior-art.md#us5192825) |
| 69 | [Bandoneon (BDN)](../../../instruments/bandoneon/DESIGN.en.md) | One button, two different pitches | [5286913](prior-art.md#us5286913) · [5290969](prior-art.md#us5290969) · [5192825](prior-art.md#us5192825) |
| 70 | [Melodica (MLD)](../../../instruments/melodica/DESIGN.en.md) | Breath sharing during clustered key entry | [5286913](prior-art.md#us5286913) · [5290969](prior-art.md#us5290969) · [5192825](prior-art.md#us5192825) |
| 71 | [Timpani (TMP)](../../../instruments/timpani/DESIGN.en.md) | Kettle air versus membrane tension | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 72 | [Glockenspiel (GLK)](../../../instruments/glockenspiel/DESIGN.en.md) | Supports around a bending node | [5777255](prior-art.md#us5777255) · [5587548](prior-art.md#us5587548) · [5317104](prior-art.md#us5317104) |
| 73 | [Xylophone (XYL)](../../../instruments/xylophone/DESIGN.en.md) | Undercut shape at constant first pitch | [5777255](prior-art.md#us5777255) · [5587548](prior-art.md#us5587548) · [5317104](prior-art.md#us5317104) |
| 74 | [Marimba (MRB)](../../../instruments/marimba/DESIGN.en.md) | Quarter-wave tube after a bar strike | [5777255](prior-art.md#us5777255) · [5587548](prior-art.md#us5587548) · [5317104](prior-art.md#us5317104) |
| 75 | [Vibraphone (VIB)](../../../instruments/vibraphone/DESIGN.en.md) | Rotor loading versus amplitude modulation | [5777255](prior-art.md#us5777255) · [5587548](prior-art.md#us5587548) · [5317104](prior-art.md#us5317104) |
| 76 | [Tubular bells (TBL)](../../../instruments/tubular-bells/DESIGN.en.md) | Strike position and a missing pitch | [5777255](prior-art.md#us5777255) · [5587548](prior-art.md#us5587548) · [5317104](prior-art.md#us5317104) |
| 77 | [Steelpan (STP)](../../../instruments/steelpan/DESIGN.en.md) | Transfer between neighbouring pan notes | [5777255](prior-art.md#us5777255) · [5317104](prior-art.md#us5317104) · [12793682](prior-art.md#us12793682) |
| 78 | [Handpan (HDP)](../../../instruments/handpan/DESIGN.en.md) | Ding, tone fields and the gu opening | [5777255](prior-art.md#us5777255) · [5317104](prior-art.md#us5317104) · [12793682](prior-art.md#us12793682) |
| 79 | [Concert bass drum (OBD)](../../../instruments/orchestral-bass-drum/DESIGN.en.md) | Location of a hand mute on a concert bass drum | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 80 | [Kick drum (KCK)](../../../instruments/bass-drum/DESIGN.en.md) | Buried beater versus free rebound | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 81 | [Tom-tom (TOM)](../../../instruments/tom-tom/DESIGN.en.md) | Changing head tension versus beating | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 82 | [Floor tom (FTM)](../../../instruments/floor-tom/DESIGN.en.md) | Floor power through three unequal legs | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 83 | [Rototom (RTM)](../../../instruments/rototom/DESIGN.en.md) | Tuning an already vibrating head | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 84 | [Conga (CNG)](../../../instruments/conga/DESIGN.en.md) | Palm damping during a fingertip slap | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 85 | [Bongos (BNG)](../../../instruments/bongos/DESIGN.en.md) | Coupling through the bongo block | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 86 | [Djembe (DJM)](../../../instruments/djembe/DESIGN.en.md) | Bass through the throat versus slap at the rim | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 87 | [Frame drum (FRD)](../../../instruments/frame-drum/DESIGN.en.md) | Grip orientation and split membrane modes | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 88 | [Tambourine (TMB)](../../../instruments/tambourine/DESIGN.en.md) | Jingles with memory of the previous collision | [5157216](prior-art.md#us5157216) · [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) |
| 89 | [Talking drum (TKD)](../../../instruments/talking-drum/DESIGN.en.md) | Pressure on cords and delayed tension recovery | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |
| 90 | [Clash cymbals (CYM)](../../../instruments/cymbals/DESIGN.en.md) | Travelling contact along two cymbal rims | [5777255](prior-art.md#us5777255) · [5317104](prior-art.md#us5317104) · [12793682](prior-art.md#us12793682) |
| 91 | [Crash cymbal (CRC)](../../../instruments/crash-cymbal/DESIGN.en.md) | Transfer to high modes after a crash | [5777255](prior-art.md#us5777255) · [5317104](prior-art.md#us5317104) · [12793682](prior-art.md#us12793682) |
| 92 | [Ride cymbal (RDC)](../../../instruments/ride-cymbal/DESIGN.en.md) | Cup and bow as a joined plate | [5777255](prior-art.md#us5777255) · [5317104](prior-art.md#us5317104) · [12793682](prior-art.md#us12793682) |
| 93 | [Tam-tam (TTM)](../../../instruments/tam-tam/DESIGN.en.md) | Delayed spectral bloom of a suspended plate | [5777255](prior-art.md#us5777255) · [5317104](prior-art.md#us5317104) · [12793682](prior-art.md#us12793682) |
| 94 | [Triangle (TRI)](../../../instruments/triangle/DESIGN.en.md) | Corner compliance and free ends | [5777255](prior-art.md#us5777255) · [5587548](prior-art.md#us5587548) · [5317104](prior-art.md#us5317104) |
| 95 | [Castanets (CST)](../../../instruments/castanets/DESIGN.en.md) | Return collision of hinged shells | [5157216](prior-art.md#us5157216) · [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) |
| 96 | [Wood block (WBL)](../../../instruments/wood-block/DESIGN.en.md) | Splitting the tongues of a slotted block | [5777255](prior-art.md#us5777255) · [5587548](prior-art.md#us5587548) · [5317104](prior-art.md#us5317104) |
| 97 | [Biwa (BWA)](../../../instruments/biwa/DESIGN.en.md) | Pitch change during a broad plectrum stroke | [5781461](prior-art.md#us5781461) · [5512705](prior-art.md#us5512705) · [5578780](prior-art.md#us5578780) |
| 98 | [Shinobue (SHB)](../../../instruments/shinobue/DESIGN.en.md) | Partial coverage during a register change | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [5192825](prior-art.md#us5192825) |
| 99 | [Hichiriki (HCK)](../../../instruments/hichiriki/DESIGN.en.md) | Embai pitch bend with fixed fingering | [5286913](prior-art.md#us5286913) · [6284965](prior-art.md#us6284965) · [12802668](prior-art.md#us12802668) |
| 100 | [Taiko (TAI)](../../../instruments/taiko/DESIGN.en.md) | Shell breathing between two tacked heads | [5777255](prior-art.md#us5777255) · [12793682](prior-art.md#us12793682) · [5317104](prior-art.md#us5317104) |

# Implementation guide for 100 instrument experiments

**HLJOMR · I-075 · 31 December 2026 JST**
[Execution contract](contract.md) · [642 primary cases](cases.csv) · [Design rationale](../I-074/) · [Patent and literature review](../I-074/prior-art.md) · [Measured baselines](../I-059/)

Each assignment starts from a working instrument. Its next mechanism is a proposal. The cases below specify inputs for future tests. They have no recorded outcomes yet. The first 15 investigate interactions such as friction, shared pressure and sympathetic vibration. The order reflects how directly an experiment can distinguish two explanations. It carries no claim of patent priority or novelty.

## Start one assignment

1. Read the repository [instructions](../../../AGENTS.md) and [current handoff](../../HANDOFF.md). Check open work before choosing the first unfinished ID. Start with KTO, then SHO and TZM. No instrument depends on another candidate passing. Consult the implementation page in the table, the linked original design and its specific prior work.
2. Run the plan checker from the repository root. It checks the entire index and prints the requested inputs. Save new measurements outside the published directory. Reproduce the specified baseline before changing the solver. If the source has moved since [the control revision](https://github.com/kajisho5/hljomr/tree/1175993093cb32bb1763180e14cfdad2d9d855b6), document the difference instead of updating the expected outputs.
3. Implement the limiting-case test and the smallest offline Rust model that can fail it. Compare the primary rows and their controls following the [execution contract](contract.md). The example paths and CLI in each assignment are proposed. Only the Python plan checker and existing probes run today.
4. Record the revision, exact commands, assumptions, evidence, failures and remaining work under the next available research number. Keep implementation, controlled measurements, listening and adoption as separate decisions. For a later iteration follow the linked [publication procedure](../). Earlier software DOIs describe earlier sources. Cite the I-075 commit for this plan.

```sh
python3 docs/disclosure/I-075/verify.py --instrument KTO
```

## A task to give Claude or another contributor

> Work on KTO in HLJOMR. Follow AGENTS.md and read the latest handoff first. Find KTO in I-075, inspect its actual source and archived reference, and reproduce the baseline. Implement the static bridge-slip limiting test and an isolated Rust experiment. Run the six primary combinations, the reversible control, the matched-pitch comparison and the refinement tests. Save the worst discrepancy even if the idea fails. Report actual results, unrun tests and rollback in Japanese. Leave the default sound unchanged during the comparison. Record public research evidence in English under a fresh ID.

For another instrument substitute its ID, intervention, row count and controls from the table. The first three experiments have independent useful stopping points. For KTO solve static equilibrium before synthesizing a note. For SHO verify the chamber balance on fixed apertures before turning on reeds. For TZM verify the blocked waist with one struck head before varying tension. A negative result can complete an investigation.

## Continuing across sessions

Use one row per assignment in the next working record. Keep history outside this sealed plan. Use the ID, tested revision, current stage, evidence path, worst failing case, open question and next command. Read that record and check active branches before resuming. A page here describes the starting state at I-075. It cannot tell you whether another contributor has since implemented the idea.

For a longer run use this instruction after choosing the scope.

> Work through the first unfinished assignments in table order. For each ID load its implementation page, its prior work and the execution contract. Keep the public solver as control. Run the limiting tests before the full input grid. Record each independent result and any blocked measurement in the next working record. When blocked on material data, preserve the uncertainty and continue with an independent assignment. If two implementations need the same operation, show both tests before extracting shared code. Leave release, preset and UI decisions separate. On handoff name the first unfinished case and the exact command to resume it.

## Assignments

| Order | Instrument and instructions | Question or intervention | Primary cases |
| --- | --- | --- | --- |
| 1 | [Koto (KTO)](../../../instruments/koto/IMPLEMENTATION.md) | Slip memory at a movable bridge | 6 |
| 2 | [Shō (SHO)](../../../instruments/sho/IMPLEMENTATION.md) | A held pipe as a pressure probe | 4 |
| 3 | [Kotsuzumi (TZM)](../../../instruments/tsuzumi/IMPLEMENTATION.md) | Cord squeeze before and after impact | 6 |
| 4 | [Sitar (SIT)](../../../instruments/sitar/IMPLEMENTATION.md) | A moving jawari contact and a passive string | 4 |
| 5 | [Erhu (ERH)](../../../instruments/erhu/IMPLEMENTATION.md) | Reversal of the bow between the strings | 4 |
| 6 | [Harmonica (HCA)](../../../instruments/harmonica/IMPLEMENTATION.md) | Bend from two opposing reeds | 6 |
| 7 | [Snare drum (SNR)](../../../instruments/snare-drum/IMPLEMENTATION.md) | Wire chatter tied to the bottom skin | 6 |
| 8 | [Hi-hat (HHT)](../../../instruments/hi-hat/IMPLEMENTATION.md) | Pedal closure with surviving plate motion | 6 |
| 9 | [Concert harp (HRP)](../../../instruments/harp/IMPLEMENTATION.md) | Pedal motion while neighbouring strings ring | 4 |
| 10 | [Piano (PNO)](../../../instruments/piano/IMPLEMENTATION.md) | Where does a silent key’s energy come from? | 8 |
| 11 | [Violin (VLN)](../../../instruments/violin/IMPLEMENTATION.md) | Bow transfer with a common bridge | 6 |
| 12 | [Shamisen (SHM)](../../../instruments/shamisen/IMPLEMENTATION.md) | Sawari from a remote string | 6 |
| 13 | [Tabla (TBA)](../../../instruments/tabla/IMPLEMENTATION.md) | Distributed mass of the syahi | 6 |
| 14 | [Shakuhachi (SKH)](../../../instruments/shakuhachi/IMPLEMENTATION.md) | Separating meri angle from head coverage | 8 |
| 15 | [Cello (VCL)](../../../instruments/cello/IMPLEMENTATION.md) | Wolf beating under a continuous stop | 9 |
| 16 | [Viola (VLA)](../../../instruments/viola/IMPLEMENTATION.md) | Air mode versus bow capture | 9 |
| 17 | [Double bass (DBS)](../../../instruments/double-bass/IMPLEMENTATION.md) | Switching from arco to pizzicato under load | 6 |
| 18 | [Viola da gamba (VDG)](../../../instruments/viola-da-gamba/IMPLEMENTATION.md) | A tied fret and a lossy finger | 6 |
| 19 | [Classical guitar (CGT)](../../../instruments/classical-guitar/IMPLEMENTATION.md) | Flesh release followed by nail release | 6 |
| 20 | [Steel-string acoustic guitar (AGT)](../../../instruments/acoustic-guitar/IMPLEMENTATION.md) | Pick width versus the air resonance | 6 |
| 21 | [Electric guitar (EGT)](../../../instruments/electric-guitar/IMPLEMENTATION.md) | Pickup position in physical coordinates | 6 |
| 22 | [Electric bass (EBS)](../../../instruments/electric-bass/IMPLEMENTATION.md) | A moving sequence of fret collisions | 9 |
| 23 | [Ukulele (UKE)](../../../instruments/ukulele/IMPLEMENTATION.md) | Re-entrant tuning and energy into open strings | 4 |
| 24 | [Mandolin (MDL)](../../../instruments/mandolin/IMPLEMENTATION.md) | Pick direction across a paired course | 6 |
| 25 | [Banjo (BNJ)](../../../instruments/banjo/IMPLEMENTATION.md) | Rocking of a two-foot bridge | 6 |
| 26 | [Lute (LUT)](../../../instruments/lute/IMPLEMENTATION.md) | Staggered release of a gut course | 6 |
| 27 | [Oud (OUD)](../../../instruments/oud/IMPLEMENTATION.md) | A fretless stop moving across two strings | 6 |
| 28 | [Bouzouki (BZK)](../../../instruments/bouzouki/IMPLEMENTATION.md) | Downstroke versus upstroke across octave courses | 6 |
| 29 | [Concert zither (ZTH)](../../../instruments/zither/IMPLEMENTATION.md) | Separating melody and accompaniment paths | 6 |
| 30 | [Piccolo (PIC)](../../../instruments/piccolo/IMPLEMENTATION.md) | Jet path versus short-pipe end correction | 9 |
| 31 | [Flute (FLT)](../../../instruments/flute/IMPLEMENTATION.md) | Different thresholds on the way up and down | 6 |
| 32 | [Alto flute (AFL)](../../../instruments/alto-flute/IMPLEMENTATION.md) | Wide jet versus wide-bore loss | 6 |
| 33 | [Bass flute (BFL)](../../../instruments/bass-flute/IMPLEMENTATION.md) | A folded head joint at constant travel time | 9 |
| 34 | [Recorder (REC)](../../../instruments/recorder/IMPLEMENTATION.md) | Window jet and leaking thumb hole | 6 |
| 35 | [Oboe (OBO)](../../../instruments/oboe/IMPLEMENTATION.md) | Two blades with unequal closing times | 6 |
| 36 | [Oboe d’amore (ODA)](../../../instruments/oboe-damore/IMPLEMENTATION.md) | Bulb volume and exit neck | 6 |
| 37 | [English horn (EHN)](../../../instruments/english-horn/IMPLEMENTATION.md) | Bocal length versus bulb loading | 6 |
| 38 | [Clarinet (CLR)](../../../instruments/clarinet/IMPLEMENTATION.md) | A register vent that competes with the fundamental | 6 |
| 39 | [E-flat clarinet (ECL)](../../../instruments/eb-clarinet/IMPLEMENTATION.md) | Reed stiffness on a shortened cylindrical bore | 6 |
| 40 | [Bass clarinet (BCL)](../../../instruments/bass-clarinet/IMPLEMENTATION.md) | Leaking low key versus slow tonguing | 6 |
| 41 | [Contrabass clarinet (CCL)](../../../instruments/contrabass-clarinet/IMPLEMENTATION.md) | Where a long folded bore loses energy | 6 |
| 42 | [Bassoon (BSN)](../../../instruments/bassoon/IMPLEMENTATION.md) | Bocal and boot reflections in isolation | 8 |
| 43 | [Contrabassoon (CBS)](../../../instruments/contrabassoon/IMPLEMENTATION.md) | Round-trip pressure memory at the lowest note | 6 |
| 44 | [Soprano saxophone (SSX)](../../../instruments/soprano-saxophone/IMPLEMENTATION.md) | Reconstructing the missing cone apex | 6 |
| 45 | [Alto saxophone (ASX)](../../../instruments/alto-saxophone/IMPLEMENTATION.md) | Lip compression versus reed restraint | 9 |
| 46 | [Tenor saxophone (TSX)](../../../instruments/tenor-saxophone/IMPLEMENTATION.md) | Neck taper and lower-lip damping | 6 |
| 47 | [Baritone saxophone (BSX)](../../../instruments/baritone-saxophone/IMPLEMENTATION.md) | Bell and low tone holes as separate sources | 6 |
| 48 | [Trumpet (TPT)](../../../instruments/trumpet/IMPLEMENTATION.md) | Steepening in the bore versus bell brightness | 6 |
| 49 | [Piccolo trumpet (PTP)](../../../instruments/piccolo-trumpet/IMPLEMENTATION.md) | Register selection on a short trumpet | 4 |
| 50 | [Cornet (COR)](../../../instruments/cornet/IMPLEMENTATION.md) | How early does the taper begin? | 6 |
| 51 | [Flugelhorn (FLH)](../../../instruments/flugelhorn/IMPLEMENTATION.md) | Deep cup versus long flare | 6 |
| 52 | [French horn (HRN)](../../../instruments/horn/IMPLEMENTATION.md) | Stopping the bell and moving the hand | 6 |
| 53 | [Tenor trombone (TBN)](../../../instruments/trombone/IMPLEMENTATION.md) | Losing resonance on a moving slide | 6 |
| 54 | [Alto trombone (ATB)](../../../instruments/alto-trombone/IMPLEMENTATION.md) | The same slide error on a shorter bore | 9 |
| 55 | [Bass trombone (BTB)](../../../instruments/bass-trombone/IMPLEMENTATION.md) | Independently moving two valve paths | 8 |
| 56 | [Euphonium (EUP)](../../../instruments/euphonium/IMPLEMENTATION.md) | Compensation length under valve combinations | 21 |
| 57 | [Baritone horn (BRH)](../../../instruments/baritone-horn/IMPLEMENTATION.md) | Bore impedance at equal player work | 6 |
| 58 | [Tuba (TUB)](../../../instruments/tuba/IMPLEMENTATION.md) | Pedal-note capture versus an imposed subharmonic | 6 |
| 59 | [Sousaphone (SUS)](../../../instruments/sousaphone/IMPLEMENTATION.md) | Forward bell versus a bent path | 6 |
| 60 | [Wagner tuba (WGT)](../../../instruments/wagner-tuba/IMPLEMENTATION.md) | Horn mouthpiece on a widening body | 6 |
| 61 | [Harpsichord (HPS)](../../../instruments/harpsichord/IMPLEMENTATION.md) | A jack that must clear the string on return | 6 |
| 62 | [Clavichord (CVD)](../../../instruments/clavichord/IMPLEMENTATION.md) | Bebung with a tangent still touching | 6 |
| 63 | [Pipe organ (ORG)](../../../instruments/pipe-organ/IMPLEMENTATION.md) | A held pipe during chord entry | 4 |
| 64 | [Reed organ (ROR)](../../../instruments/reed-organ/IMPLEMENTATION.md) | A suction reservoir driven by feet | 6 |
| 65 | [Electric piano (EPN)](../../../instruments/electric-piano/IMPLEMENTATION.md) | Mechanical tine beating versus pickup curvature | 6 |
| 66 | [Clavinet (CLV)](../../../instruments/clavinet/IMPLEMENTATION.md) | Rubber contact and yarn muting | 6 |
| 67 | [Celesta (CEL)](../../../instruments/celesta/IMPLEMENTATION.md) | Steel plate and box after damper contact | 6 |
| 68 | [Accordion (ACC)](../../../instruments/accordion/IMPLEMENTATION.md) | Reversing bellows without a retrigger | 9 |
| 69 | [Bandoneon (BDN)](../../../instruments/bandoneon/IMPLEMENTATION.md) | One button, two different pitches | 4 |
| 70 | [Melodica (MLD)](../../../instruments/melodica/IMPLEMENTATION.md) | Breath sharing during clustered key entry | 6 |
| 71 | [Timpani (TMP)](../../../instruments/timpani/IMPLEMENTATION.md) | Kettle air versus membrane tension | 6 |
| 72 | [Glockenspiel (GLK)](../../../instruments/glockenspiel/IMPLEMENTATION.md) | Supports around a bending node | 6 |
| 73 | [Xylophone (XYL)](../../../instruments/xylophone/IMPLEMENTATION.md) | Undercut shape at constant first pitch | 6 |
| 74 | [Marimba (MRB)](../../../instruments/marimba/IMPLEMENTATION.md) | Quarter-wave tube after a bar strike | 6 |
| 75 | [Vibraphone (VIB)](../../../instruments/vibraphone/IMPLEMENTATION.md) | Rotor loading versus amplitude modulation | 6 |
| 76 | [Tubular bells (TBL)](../../../instruments/tubular-bells/IMPLEMENTATION.md) | Strike position and a missing pitch | 6 |
| 77 | [Steelpan (STP)](../../../instruments/steelpan/IMPLEMENTATION.md) | Transfer between neighbouring pan notes | 6 |
| 78 | [Handpan (HDP)](../../../instruments/handpan/IMPLEMENTATION.md) | Ding, tone fields and the gu opening | 9 |
| 79 | [Concert bass drum (OBD)](../../../instruments/orchestral-bass-drum/IMPLEMENTATION.md) | Location of a hand mute on a concert bass drum | 6 |
| 80 | [Kick drum (KCK)](../../../instruments/bass-drum/IMPLEMENTATION.md) | Buried beater versus free rebound | 6 |
| 81 | [Tom-tom (TOM)](../../../instruments/tom-tom/IMPLEMENTATION.md) | Changing head tension versus beating | 6 |
| 82 | [Floor tom (FTM)](../../../instruments/floor-tom/IMPLEMENTATION.md) | Floor power through three unequal legs | 6 |
| 83 | [Rototom (RTM)](../../../instruments/rototom/IMPLEMENTATION.md) | Tuning an already vibrating head | 6 |
| 84 | [Conga (CNG)](../../../instruments/conga/IMPLEMENTATION.md) | Palm damping during a fingertip slap | 6 |
| 85 | [Bongos (BNG)](../../../instruments/bongos/IMPLEMENTATION.md) | Coupling through the bongo block | 6 |
| 86 | [Djembe (DJM)](../../../instruments/djembe/IMPLEMENTATION.md) | Bass through the throat versus slap at the rim | 6 |
| 87 | [Frame drum (FRD)](../../../instruments/frame-drum/IMPLEMENTATION.md) | Grip orientation and split membrane modes | 6 |
| 88 | [Tambourine (TMB)](../../../instruments/tambourine/IMPLEMENTATION.md) | Jingles with memory of the previous collision | 4 |
| 89 | [Talking drum (TKD)](../../../instruments/talking-drum/IMPLEMENTATION.md) | Pressure on cords and delayed tension recovery | 6 |
| 90 | [Clash cymbals (CYM)](../../../instruments/cymbals/IMPLEMENTATION.md) | Travelling contact along two cymbal rims | 10 |
| 91 | [Crash cymbal (CRC)](../../../instruments/crash-cymbal/IMPLEMENTATION.md) | Transfer to high modes after a crash | 6 |
| 92 | [Ride cymbal (RDC)](../../../instruments/ride-cymbal/IMPLEMENTATION.md) | Cup and bow as a joined plate | 6 |
| 93 | [Tam-tam (TTM)](../../../instruments/tam-tam/IMPLEMENTATION.md) | Delayed spectral bloom of a suspended plate | 6 |
| 94 | [Triangle (TRI)](../../../instruments/triangle/IMPLEMENTATION.md) | Corner compliance and free ends | 6 |
| 95 | [Castanets (CST)](../../../instruments/castanets/IMPLEMENTATION.md) | Return collision of hinged shells | 9 |
| 96 | [Wood block (WBL)](../../../instruments/wood-block/IMPLEMENTATION.md) | Splitting the tongues of a slotted block | 6 |
| 97 | [Biwa (BWA)](../../../instruments/biwa/IMPLEMENTATION.md) | Pitch change during a broad plectrum stroke | 6 |
| 98 | [Shinobue (SHB)](../../../instruments/shinobue/IMPLEMENTATION.md) | Partial coverage during a register change | 6 |
| 99 | [Hichiriki (HCK)](../../../instruments/hichiriki/IMPLEMENTATION.md) | Embai pitch bend with fixed fingering | 6 |
| 100 | [Taiko (TAI)](../../../instruments/taiko/IMPLEMENTATION.md) | Shell breathing between two tacked heads | 9 |

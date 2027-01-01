# A piano, 14 plucked and 6 bowed instruments calculated from contact

**HLJOMR · Defensive publication I-086 · 1 January 2027 JST**

[Piano](../../../instruments/piano/keisan-grand-strike/engine/) · [Plucked strings](../../../shared/keisan-pluck/) · [Bowed strings](../../../shared/keisan-bow/) · [Every key](keys.csv) · [Classifier scores](scores.csv) · [Pieces](pieces/) · [Manifest](../I-086.sha256) · [Verify the evidence](../#verify-the-publication-history)

A hammer, a fingertip and a bow touch a string in different ways. These three programs calculate that contact while the instrument plays, together with the string and the body it drives. No recordings are used.

This is an experiment. The default sounds, the plugins and the web page still use [I-076](../I-076/), [I-077](../I-077/) and [I-083](../I-083/). Nobody has chosen these versions by ear yet.

| Program | Instruments |
| --- | --- |
| Struck | Grand piano |
| Plucked | Classical and acoustic guitar, ukulele, mandolin, bouzouki, lute, oud, banjo, shamisen, biwa, sitar, harp, harpsichord, zither |
| Bowed | Violin, viola, cello, double bass, viola da gamba, erhu |

## Try it

Run this from the repository root with Rust, Python 3 and NumPy. Start with your speakers turned down.

```sh
set -eo pipefail
out=$(mktemp -d)
for crate in shared/keisan-pluck shared/keisan-bow instruments/piano/keisan-grand-strike/engine; do
  cargo build --release --locked --offline --manifest-path $crate/Cargo.toml
done
python3 docs/disclosure/I-086/measure.py "$out"
cmp "$out/keys.csv" docs/disclosure/I-086/keys.csv
echo "Listen to the files in $out"
```

It writes 24 short pieces and measures every key of the 20 string instruments at two strengths. We used Linux on x86-64 with Rust 1.100.1. Another processor can round differently.

## Struck strings: the piano

The I-076 piano calculates its hammer force in advance for a string at rest. Here [hammer.rs](../../../instruments/piano/keisan-grand-strike/engine/src/hammer.rs) solves each blow during playing, in steps of 1/384000 s.

- **Felt.** Force grows as a power of the compression, with an added loss that depends on how fast it is compressed. Each step finds the compression that balances hammer, shank and string with four Newton iterations.
- **Shank.** One bending mode at 430 to 534 Hz lets the hammer head flex. It starts already bent, because the key stops pushing just before the blow. The leather roller softens that release.
- **Moving string.** The hammer meets the string where its previous vibration has put it. A repeated note can therefore start louder or softer than the first.
- **Tension.** The mean square slope of the vibration stretches the core wire, raises the tension and bends the pitch. The same stretch drives four longitudinal modes of the string.
- **String ends.** The bending stiffness leaves a short length at each end that cannot curve.
- **Duplex lengths.** Seven short string segments for each key above about D3 ring at twice, three and four times the pitch. They lose extra energy where they rest on metal.
- **Case and lid.** Statistical sets of modes stand for the lid, the rim and the key slip. Five delayed reflections stand for the underside of the lid.
- **Key bed.** Each key that lands excites eight modes of the key bed.
- **Dampers.** A damper sinks under its weight in 11 to 28 ms, and its grip grows with the square of the depth. A half-pressed pedal leaves it partly sunk.

## Plucked strings

[string.rs](../../../shared/keisan-pluck/src/string.rs) advances the modes of each string in two directions. [body.rs](../../../shared/keisan-pluck/src/body.rs) lists the lowest body resonances one by one and fills in the rest from the average mobility of the plate or skin.

- **Release.** The finger, pick, plectrum or quill pulls for 6 to 12 ms, then lets go within a time set for each instrument. A harder pluck uses more force and a shorter release.
- **Decay.** Each partial loses energy to air, to the string material and to the body at that bridge position.
- **Body.** The bridge moves every other open string, so they ring in sympathy. This link runs one way, and its effect on the plucked string is included as a loss.
- **Buzz.** The string touches a surface near the bridge on the sitar, near the nut on an open shamisen string, and 30 mm from the pressed fret on the biwa. The surface pushes back only during contact. Its stiffness is limited by the sample interval, so the contact stays stable at low sample rates.
- **Skin.** On the oud, shamisen and biwa the plectrum also strikes the body.
- **Evenness.** A player evens out loud and quiet keys. [even.rs](../../../shared/keisan-pluck/src/even.rs) removes 70% of each key's deviation from a smooth curve, measured with the table empty.

## Bowed strings

[string.rs](../../../shared/keisan-bow/src/string.rs) carries two waves along the string at about 192 kHz and two twisting waves that travel 5.2 times faster.

- **Rosin.** Friction depends on temperature, not on speed directly. Sliding warms the rosin and lowers the friction, sticking cools it. The warming is faster for high notes, which would otherwise lose up to 39 dB.
- **Bridge.** The string pushes the body and the moving bridge pushes back on all strings in the same step.
- **Bow pressure.** The force follows the bow speed, the distance from the bridge and the wave impedance of the string. It rises briefly at the start of a note.
- **The ear.** The program measures the interval between catches of the string. A slow integral control moves the finger until the pitch is right.
- **Held keys.** When the upper of two slurred keys is released, the bow carries on with the key that is still down.
- **The hand.** If the string is caught too late for several periods, the player eases the pressure. A catch that comes too early is ignored, because it means the bow pressed too little.

### One slip per period

A normal bowed tone slips once in each period. Our first version slipped two to four times and sounded thin, for two reasons. The bow moved too fast for its force. The hand also eased the pressure after an early catch, which caused more double slips.

Both were corrected. A new test plays nine notes on each instrument and counts the slips.

| Mean slips per period | Violin | Viola | Cello | Double bass | Gamba | Erhu |
| --- | --- | --- | --- | --- | --- | --- |
| Forte | 1.06 | 1.03 | 1.02 | 1.03 | 1.00 | 1.00 |

The test fails when either correction is removed.

## Where the values come from

| Value | Source |
| --- | --- |
| Banjo string lengths, diameters and tensions | Table 1 in [Euphonics 5.5](https://euphonics.org/5-4-an-extreme-case-the-banjo/), measured on a Deering banjo |
| Banjo body resonances, their losses and the average mobility | Read by eye from graphs on the same page, with an uncertainty of about 1 dB for levels. The page does not state these numbers |
| Shamisen skin at 152 Hz and body at 573 and 631 Hz | [Hosei University master's thesis, 2011](https://hosei.ecats-library.jp/da/repository/00008389/%E5%9C%8B%E5%88%86%E5%9C%AD%E4%BB%8B.pdf). Its skin Q of about 49 was lowered to 30. The higher skin modes are design values |
| Classical guitar string tensions | Specification of D'Addario EJ45 strings |
| All other dimensions, tensions, resonances, friction and hand movements | Design values close to common instruments. They are not measurements |

## What was measured

| Check | Result |
| --- | --- |
| Plucked keys more than 10 cents off | 0 or 1 per instrument when soft, up to 11 of 39 when loud on the sitar |
| Bowed keys more than 10 cents off | Up to 1 per instrument when soft, up to 2 of 40 when loud on the double bass |
| Bowed keys that sound rough | Double bass 4 of 40, gamba 1 of 49, none on the other four |
| Piano hammer contact at middle C | 2.65 ms at 0.8 m/s, 2.31 ms at 2 m/s, 2.12 ms at 5 m/s |
| Piano hammer contact at 2 m/s | 3.56 ms on the lowest key, 1.25 ms on the highest |
| Load on one processor core | Piano 7 to 12%, plucked 4 to 18%, bowed 4 to 10% |
| Tests | Piano 9, plucked 8, bowed 7, all passed |

A bowed key counts as rough when the tone does not repeat itself after four periods, with a correlation below 0.9. Loud plucked notes rise in pitch because the tension rises. We did not separate that from tuning error.

### Classifier scores

[scores.csv](scores.csv) compares the current sounds with these versions. It uses the same [AST model](https://huggingface.co/MIT/ast-finetuned-audioset-10-10-0.4593) as I-077. We used its scores while choosing values, so they are not independent evidence. They also change strongly with small changes in the sound.

| Mean score | Current | This study | Higher / lower |
| --- | --- | --- | --- |
| Piano, 4 pieces | 0.52 | 0.55 | 2 / 2 |
| Plucked, 14 instruments | 0.11 | 0.29 | 11 / 3 |
| Bowed, 6 instruments | 0.37 | 0.45 | 4 / 2 |

The classifier has no class for lute, oud, shamisen, biwa, bouzouki, viola, gamba or erhu. For these we used the nearest class, listed in the file.

## What failed along the way

- Correcting the double slips lowered the mean bowed score from 0.50 to 0.45. We kept the correction because the regular motion is the physical goal. The ear has to decide.
- Pressing harder after a missed catch was tried in two forms. Neither stopped the double slips, and both were removed.
- A table that evened out the bowed keys did not help and was removed.
- On the shamisen and the biwa, the buzzing point was fixed in metres from the bridge. Pressing a string could leave that point beyond its end. Biwa notes then drifted by up to 59 cents. A test now covers this.
- A review before publication found seven more faults. Resetting the bowed strings or the key bed left part of the previous sound behind. A repeated guitar key could silence another held note. Releasing the upper of two bowed keys stopped the sound. The buzz grew without limit at 22 and 32 kHz. The touch noise decayed to numbers so small that they slowed the processor for good. Some pieces released a repeated note too early. Each fault in the programs has a test that failed on the old code.
- The first evenness table for plucked strings was measured with the old table still active, so it corrected twice. It is now measured from empty.
- Very small numbers slowed the processor until one piano block took 4 to 5 ms. A tiny constant now keeps them away.
- A soft repeat of the same piano key could cut off a loud blow that was still in contact. The stronger blow now continues.

## What remains uncertain

- Nobody has compared these sounds by ear with the current ones or with real instruments.
- These instruments score lower than the current sounds: oud, shamisen, zither, violin, viola. So do two of the four piano pieces.
- The bowed body resonances leave some keys louder than others, with a spread of up to 4 dB.
- Each bowed string is played by its own bow, so chords are easier than on a real instrument.
- The programs run from the command line on Linux. They have no plugin, browser build or test on Windows or macOS.

## Prior work

Hammer felt with loss, modal strings, tension modulation, sympathetic strings, digital waveguides, thermal friction models and statistical bodies are established methods. [I-074](../I-074/prior-art.md) and [I-078](../I-078/prior-art-jp.md) compare patents by mechanism. No new patent search was performed for this study.

We publish this combination, its code and its limits. We make no claim of novelty, patentability or freedom to operate.

## Rights and rollback

The code is covered by the repository's [Apache License 2.0](../../../LICENSE). The plucked and bowed programs use the convolution and room of the [I-076 engine](../../../instruments/piano/keisan-grand/) and have no other dependencies. The struck piano is a changed copy of that engine. The pieces are note lists prepared for these tests. Two of the piano pieces follow works by Bach and Satie. Audio files and the cited documents are not included.

To withdraw the study, remove the three folders and the `prototypes` job in the [research workflow](../../../.github/workflows/research.yml) under a new study number.

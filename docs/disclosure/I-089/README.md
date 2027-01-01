# Checking the I-086 instruments against published measurements, and correcting them

**HLJOMR · Defensive publication I-089 · 1 January 2027 JST**

[日本語](README.ja.md) · [Measuring program](measure.py) · [Plotting program](figures.py) · [Piano keys](piano_keys.csv) · [Decay](leak.csv) · [Felt](felt.csv) · [Soundboards](boards.csv) · [Bowed notes](bows.csv) · [Bowing search](bow_search.csv) · [Levels of 20 instruments](levels.csv) · [Manifest](../I-089.sha256) · [Verify the evidence](../#verify-the-publication-history)

**Experimental, not yet judged by ear.** [I-086](../I-086/) published a piano, 14 plucked and 6 bowed instruments that calculate the contact between a string and a hammer, a finger or a bow. This study measures every key, compares the piano with published measurements of real pianos, and changes the programs where they were wrong. Nobody has compared the results by listening. The sound of the released instruments has not changed.

What we found in I-086 and changed:

| Found in I-086 | Changed | Before | After |
| --- | --- | --- | --- |
| The piano faded too quickly. A small upright needs 2.4 s to fall by 20 dB, averaged over seven keys | The strings lose energy to the soundboard at 0.4 times the earlier rate | 0.88 s | 1.34 s |
| The felt was too soft, so high partials were missing. At C4 a real piano reaches about 7 kHz | Felt stiffness × 8 | 4.4 kHz | 6.8 kHz |
| A few piano keys were much louder than their neighbours | The correction of each key now uses the energy of both channels | 6.9 dB | 1.5 dB |
| Loud bowed notes did not settle into one slip per period | New bow force, position, speed and start for each instrument | 48 % of the keys (viola, loudest stroke) | 94 % or more (all six, all strokes) |
| Keys of the bowed instruments differed in level, because they had no correction | A correction for each key | 2.6 dB scatter | 1.0 dB scatter |

| Mark used below | Meaning |
| --- | --- |
| Built | It runs in the programs of this study |
| Run | We changed the value and measured the result |
| Described | A way to do it that we have not built or tested |

## Symbols

Symbols not listed here are those of [I-087](../I-087/#symbols).

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`y_L, y_R`$ | Left and right output | – |
| $`\ell_k`$ | Level of key $`k`$ | dB |
| $`c(k), h_k`$ | Smooth curve through the levels, correction of one key | dB |
| $`\lambda`$ | Factor on the energy that a string loses to the soundboard (`leak`) | – |
| $`h`$ | Factor on the felt stiffness (`hard`) | – |
| $`T_{20}`$ | Time from the loudest 50 ms until the sound is 20 dB weaker | s |
| $`r`$ | Bow force divided by the largest force that still gives one slip per period | – |
| $`\beta`$ | Distance from the bow to the bridge divided by the string length | – |
| $`R, W`$ | Share of regular intervals between slips, time until they become regular | –, ms |

## Level of each key

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/ears.dark.svg"><img src="figures/ears.light.svg" width="480" alt="How a key gets its correction. Each key is played with no correction. The energy of the left and right channels is added. A smooth curve is drawn through all keys. Seventy percent of the distance to the curve becomes the strength of the stroke."></picture>

**L1. Add energies, not signals.** The soundboard and the room reach both ears with different phase. If the two channels are added first, they partly cancel, and by a different amount at each key. I-076 and I-086 measured the piano that way, so their corrections made some keys too loud.

```math
\ell_k = 10\log_{10}\frac{1}{N}\sum_{i=1}^{N}\left(y_L[i]^2 + y_R[i]^2\right)
```

**L2. Correct towards a curve.** $`c(k)`$ is a cubic for the plucked and bowed instruments and a polynomial of degree 5 for the piano. The players of the plucked and bowed instruments even out 70 % of the distance. The average is over four strokes, because two strings of one course beat in a new way at every stroke.

The strings of the harp and the zither ring on after the key is released. Each of their keys therefore starts from silence. When we played the keys one after another, the ringing of low notes hid how weak some high notes were, and the correction made the harp less even: one key was 11.7 dB off in our own test.

```math
h_k = -0.7\,\overline{\left(\ell_k - c(k)\right)}, \qquad |h_k| \le 7\ \mathrm{dB}
```

A plucked string gets its force multiplied by $`10^{h_k/20}`$. A bowed string gets its bow speed multiplied by that factor, and its bow force follows, because the largest usable force is proportional to the speed. The program does not lower the force below its value at 0.05 m/s. Soft notes of the viola da gamba, the cello and the double bass are bowed more slowly than that, so their correction changes the speed alone, and their real $`r`$ is higher than the value in the table of bowing below.

<img src="figures/keyboard.en.png" width="800" alt="Two bar charts of the level of 88 piano keys against the median of seven neighbouring keys. In I-086 single keys stand out by up to about 7 dB. In this study all keys lie close to their neighbours.">

**How to read it.** Each bar is one key at a medium stroke. A bar that stands out is a key that jumps out of a scale.

<img src="figures/evenness.en.png" width="800" alt="Dot chart for 20 instruments of the scatter of the level between keys. For the 14 plucked instruments I-086 and this study nearly coincide. For the six bowed instruments the scatter falls from 1.8 to 3.3 dB down to 0.8 to 1.1 dB.">

**How to read it.** Each row is one instrument, over all keys and four strokes from soft to loud. Further left is more even. The bowed instruments improved from 2.6 to 1.0 dB on average. I-086 had already corrected the plucked instruments. Their tables were made again with the new method, but the average hardly moved, from 1.20 to 1.16 dB. The worst single key is still 6.7 dB off on the harpsichord and 5.6 dB on the lute.

## Piano

**P10. Fade.** In I-086 each partial lost energy to the soundboard at a rate taken from a measured table of decay times. $`\lambda`$ now multiplies that rate. The losses inside the string stay as they were.

```math
\sigma_n = \sigma_{n,\mathrm{string}} + \lambda\,\sigma_{n,\mathrm{board}}, \qquad \lambda = 0.4
```

<img src="figures/decay.en.png" width="800" alt="Time to fall by 20 dB against the key, on a logarithmic axis. The line of this study lies above that of I-086 in the lower half and in the middle. Seven measured values of an upright piano lie higher still, except one.">

**How to read it.** Higher means that the note lasts longer. Orange marks are measurements on a real piano.

| $`\lambda`$ | I-086 | 1 | 0.8 | 0.6 | **0.4** | 0.3 | 0.2 | 0.1 | Upright |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Mean $`T_{20}`$, seven keys (s) | 0.88 | 0.79 | 0.90 | 1.07 | **1.34** | 1.54 | 1.88 | 2.41 | 2.36 |

The mean is geometric. $`\lambda=0.1`$ would match the average of the upright. We stopped at 0.4, because lower values leave almost only the slow second part of the decay and because the seven measurements come from one small instrument. They range from 0.7 s (G4) to 3.8 s (C3). We found no such table for a grand piano.

**P11. Felt.** $`h`$ multiplies the stiffness $`K`$ of equation P3 of I-087.

<img src="figures/felt.en.png" width="800" alt="Highest partial within 60 dB against felt stiffness. C4 rises from 4.4 to 6.8 kHz at a factor of 8 and then stays. C2 rises from 2.2 to 4.3 kHz at 8. Dashed lines mark about 7 and 4 kHz on a real piano.">

**How to read it.** The further up, the more high partials the note contains. Dashed lines are values read from published spectra. Beyond a factor of 8 little changes.

| | C2 | C4 | C6 | C7 |
| --- | --- | --- | --- | --- |
| I-086, medium stroke (kHz) | 2.2 | 4.4 | 5.4 | 8.9 |
| This study, $`h=8`$ (kHz) | 4.3 | 6.8 | 6.6 | 6.5 |
| Real piano (kHz) | about 4 | about 7 | – | about 10 |

The top of C7 moved in the wrong direction. With so few partials the value jumps from one partial to the next.

**P12. Soundboard modes.** The modes are random around a fixed density. 24 sets were compared with $`\lambda=h=1`$ and no correction. The scatter of brightness between neighbouring keys ranged from 1.77 to 2.83 semitones, and the scatter of level from 1.82 to 3.16 dB. We chose set 3, which has an even brightness and a small largest step. Choosing a set is a selection, not a model of a real soundboard.

## Bowed strings

A note is called regular when the string slips 1 ± 0.1 times per period and at least 90 % of the intervals between slips lie within ± 10 % of the period. $`W`$ is the time until six such intervals follow each other. Slips shorter than 5 % of a period are not counted. Every key was bowed at five forces.

**B9. Force within one stroke.** The force follows the speed of the bow. $`r`$ is set for each instrument, and during the start of a stroke it is multiplied by $`1+\mathrm{nip}`$. Most instruments now start with less force instead of more.

| Instrument | $`r`$ soft–loud | $`\beta`$ soft–loud | Speed (m/s) | Start (ms) | Nip | Grit |
| --- | --- | --- | --- | --- | --- | --- |
| Violin | 0.284–0.311 | 0.112–0.109 | 0.069–0.195 | 89–31 | 0.041 | 0.20 |
| Viola | 0.391–0.447 | 0.149–0.155 | 0.059–0.148 | 118–45 | −0.329 | 0.30 |
| Cello | 0.391–0.447 | 0.149–0.155 | 0.039–0.104 | 142–53 | −0.329 | 0.30 |
| Double bass | 0.524–0.634 | 0.131–0.110 | 0.039–0.078 | 161–64 | −0.234 | 0.32 |
| Viola da gamba | 0.380–0.450 | 0.140–0.130 | 0.039–0.102 | 150–70 | −0.300 | 0.26 |
| Erhu | 0.348–0.487 | 0.123–0.100 | 0.058–0.127 | 90–40 | −0.344 | 0.20 |

<img src="figures/bows.en.png" width="860" alt="Twelve small charts, two for each bowed instrument, against the strength of the stroke. Above, the share of keys that slip once per period. Below, the time until the slips become regular. This study stays near the top above and near the bottom below.">

**How to read it.** Above, higher is better: more keys vibrate in the way that gives a clear pitch. Below, lower is better: the scratch at the start of the note is shorter.

| Instrument | Soft | Medium | Loud |
| --- | --- | --- | --- |
| Violin | 100 → 100 % · 93 → 22 ms | 96 → 100 % · 142 → 14 ms | 67 → 100 % · 210 → 13 ms |
| Viola | 100 → 100 % · 60 → 23 ms | 67 → 100 % · 113 → 14 ms | 48 → 100 % · 229 → 9 ms |
| Cello | 100 → 100 % · 70 → 29 ms | 96 → 100 % · 102 → 15 ms | 78 → 100 % · 153 → 10 ms |
| Double bass | 90 → 100 % · 80 → 76 ms | 82 → 100 % · 109 → 69 ms | 70 → 95 % · 204 → 87 ms |
| Viola da gamba | 100 → 100 % · 66 → 46 ms | 98 → 98 % · 90 → 27 ms | 61 → 94 % · 126 → 22 ms |
| Erhu | 100 → 100 % · 60 → 12 ms | 100 → 100 % · 86 → 10 ms | 100 → 100 % · 123 → 4 ms |

Share of regular keys and median start, I-086 → this study, all keys. Where a note is regular, its pitch lies within 18 cents of the target, which is less exact than in I-086 for some soft cello notes.

<img src="figures/search.en.png" width="820" alt="Six scatter charts of the time until the slips become regular against bow force at full strength, for the same 30 random ways to bow. The start becomes slower as the force grows.">

**How to read it.** Each dot is one way to bow, tried on every fourth key at five forces. Lower dots start faster, and yellow dots are regular on nearly all keys. The data are in [bow_search.csv](bow_search.csv). More force makes the start slower: the median is 28 ms below 0.45 of the limit, 52 ms between 0.45 and 0.6, and 82 ms above 0.6. Very light bowing leaves more notes irregular.

**Correction to I-088.** It said that loud cello notes probably leave the region of regular slips. Measured on all keys with the full instrument, 78 % of the notes were regular at the strongest of the five forces in I-086, and at least 93 % at the four weaker ones.

## Spectrograms

The energy of both channels is added, and both versions have the same loudness (EBU R128). Bright means strong. 0 dB is the strongest point of the pair.

| | I-086 | This study |
| --- | --- | --- |
| Piano, fast passage | <img src="spectrograms/bach-before.webp" width="360" alt="Piano, fast passage, I-086"> | <img src="spectrograms/bach-after.webp" width="360" alt="Piano, fast passage, this study"> |
| Piano, slow passage | <img src="spectrograms/satie-before.webp" width="360" alt="Piano, slow passage, I-086"> | <img src="spectrograms/satie-after.webp" width="360" alt="Piano, slow passage, this study"> |
| Piano, chords | <img src="spectrograms/chords-before.webp" width="360" alt="Piano, chords, I-086"> | <img src="spectrograms/chords-after.webp" width="360" alt="Piano, chords, this study"> |
| Piano, scale | <img src="spectrograms/scale-before.webp" width="360" alt="Piano, scale, I-086"> | <img src="spectrograms/scale-after.webp" width="360" alt="Piano, scale, this study"> |
| Violin | <img src="spectrograms/violin-before.webp" width="360" alt="Violin, I-086"> | <img src="spectrograms/violin-after.webp" width="360" alt="Violin, this study"> |
| Viola | <img src="spectrograms/viola-before.webp" width="360" alt="Viola, I-086"> | <img src="spectrograms/viola-after.webp" width="360" alt="Viola, this study"> |
| Cello | <img src="spectrograms/cello-before.webp" width="360" alt="Cello, I-086"> | <img src="spectrograms/cello-after.webp" width="360" alt="Cello, this study"> |
| Double bass | <img src="spectrograms/double-bass-before.webp" width="360" alt="Double bass, I-086"> | <img src="spectrograms/double-bass-after.webp" width="360" alt="Double bass, this study"> |
| Viola da gamba | <img src="spectrograms/viola-da-gamba-before.webp" width="360" alt="Viola da gamba, I-086"> | <img src="spectrograms/viola-da-gamba-after.webp" width="360" alt="Viola da gamba, this study"> |
| Erhu | <img src="spectrograms/erhu-before.webp" width="360" alt="Erhu, I-086"> | <img src="spectrograms/erhu-after.webp" width="360" alt="Erhu, this study"> |

## Other ways to do it

| Part | Built | Run | Described |
| --- | --- | --- | --- |
| Level of a key | Energy of both channels, 1 s of the note (piano 0.5 s) | With and without correction at four strokes | Loudness weighted by frequency (ITU-R BS.1770, or a model of hearing). Loudness of a chosen moment, such as the first 100 ms. A curve drawn by hand. Separate tables for each dynamic |
| Where the correction acts | Force of the stroke, or speed of the bow | 70 % of the distance | 0 to 100 %. Gain after the string, so the tone stays the same. Moving or damping the body mode that makes the key stand out. Learning while the player plays |
| Fade of the piano | One factor for all keys, $`\lambda=0.4`$ | 0.1 to 1 | A factor for each key or frequency. Real bridge mobility. Separate factors for vertical and horizontal motion. Mistuning within a unison of 0 to 3 cents to set the second decay |
| Felt | One factor, $`h=8`$ | 1 to 16 | A factor for each key. Stiffness that grows with the speed of the blow. Needling as a softer outer layer |
| Soundboard | Random modes, chosen from 24 sets | 24 sets | Choosing by a listener. Shifting single modes. Modes of a measured or calculated board |
| Bowing | One setting per instrument, with soft and loud ends | 30 random settings on six instruments | A setting for each string or key. A player that listens to the slips and changes the force within the note. Force that depends on the time since the last change of bow |
| Counting slips | Flag of the friction model | – | Zero crossings of the velocity under the bow, autocorrelation of the force on the bridge, or a detector trained on examples |

The same checks work for any instrument that is calculated: play every key at several strengths with no correction, compare with a smooth curve, and correct through the gesture.

## Limits

- Nobody has listened to the result and compared it with I-086. An automatic classifier that names instruments did not prefer the new piano: its score for "piano", averaged over four pieces, went from 0.58 to 0.54 in a trial with nearly the same settings. It cannot replace a listener.
- The decay times come from seven keys of one small upright. The new piano still fades faster than that instrument.
- The time to fall by 20 dB is uneven above C5, from 0.28 to 1.06 s.
- The hammer stays on C4 for 2.17, 2.02 and 1.96 ms at 0.8, 2 and 5 m/s. On real pianos the time changes more between soft and loud.
- Above C6 the piano does not reach the published upper limit.
- The regularity of a bowed note says nothing about its tone.
- We did not measure a real instrument ourselves.

## Sources

Values of real instruments come from these pages of the KTH lecture series *Five lectures on the acoustics of the piano* (ed. A. Askenfelt, Royal Swedish Academy of Music, 1990):

- K. Wogram, [decay of the piano tone](https://www.speech.kth.se/music/5_lectures/wogram/decay.html): times to fall by 20 dB, read from the text and figure.
- A. Askenfelt and E. Jansson, [From touch to string vibrations](https://www.speech.kth.se/music/5_lectures/askenflt/stricont.html): contact times and the upper limit of the spectrum, read through a summarising tool.
- G. Weinreich, [The coupled motion of piano strings](https://www.speech.kth.se/music/5_lectures/weinreic/motion.html): two-stage decay.

The methods of the contact models are listed in [I-087](../I-087/) and [I-088](../I-088/). We could not read D. W. Martin, *Decay rates of piano tones*, J. Acoust. Soc. Am. 19, 535–541 (1947), or a 2015 ICASSP paper on piano decay by T. Cheng, S. Dixon and M. Mauch.

## Reproduce

```sh
git worktree add ../i086 8b44df8          # the I-086 programs
for d in . ../i086; do for c in instruments/piano/keisan-grand-strike/engine shared/keisan-bow shared/keisan-pluck; do
  (cd $d/$c && cargo build --release --locked); done; done
python3 docs/disclosure/I-089/measure.py piano ../i086    # also: levels boards leak felt bows search
python3 docs/disclosure/I-089/figures.py charts docs/disclosure/I-089/figures
python3 docs/disclosure/I-089/figures.py spectrograms ../i086 docs/disclosure/I-089/spectrograms
```

`measure.py hands` and `measure.py voicing` rewrite the correction tables in the source. To hear the I-086 settings in the new piano program use `--board 0 --leak 1 --hard 1`. Its correction table differs, so the result is not identical.

The tests `starts_clean` and `keys_are_even` of the bowed instruments and `even_and_long` of the piano fail with the I-086 settings and pass now. `keys_are_even` of the plucked instruments passes with both tables. It guards against the mistake with the harp. To undo this study, revert its commit. No released instrument uses these programs.

Code: Apache-2.0. No recordings, samples or trained models were used to make the sound.

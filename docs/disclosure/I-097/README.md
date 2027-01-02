# Reed notes that stay on the pitch of their key

**HLJOMR · Defensive publication I-097 · 2 January 2027 (JST)**

[日本語](README.ja.md) · [Program](../../../shared/keisan-wind/) · [Each instrument](instruments.csv) · [Each key](notes.csv) · [Noise test](ramp.csv) · [Slurs](slurs.csv) · [Manifest](../I-097.sha256) · [Verify the evidence](../#verify-the-publication-history)

The wind instruments of [I-093](../I-093/) calculate the air in the bore and the reed that lets the breath in. A tube has several resonances, and a reed can settle on more than one of them with the same fingering. In I-093 chance decided: the same key with the same strength gave the right note once and a note an octave or a twelfth away the next time. This study finds the causes, removes two of them and chooses the blowing so that it also holds under other noise.

Of 73,872 test notes on 41 instruments, 5,033 were wrong before and 2,695 are wrong now. 17 instruments were changed. With breath noise that had played no part in choosing the blowing, their wrong notes fell from 3,524 to 1,362 of 28,752.

**Prototype. Nobody has listened to this version when this is written.** A note on the right pitch is not yet a good sound. The instruments on the website and in the plugins have not changed.

| Found during the work | Change | Before | This study |
| --- | --- | --- | --- |
| The random noise of the breath decided which resonance won | The noise of a reed instrument comes in slowly, over the first 12 periods of the note | alto saxophone keys 62 to 64: 116 of 144 notes wrong | 1 of 144 |
| The vent hole that selects the register was left out for some of the highest keys, because its ideal place lay inside the mouthpiece | It opens at the nearest possible place, 1 cm from the entry | bassoon keys 72 to 74, alto 80, tenor 75, oboe d'amore 87 and 88: every note an octave low | none of these 336 notes wrong |
| A hole so close to the entry disturbs the fitting of the length | The fitting goes on until the resonance is within 0.5 % of the key. Before, it stopped after four rounds | oboe d'amore key 88 with the new hole: 3.6 % away | within 0.5 % |
| A way of blowing could pass the search by luck | It must also pass with three other noises, 6 % more and less breath, and three strengths | checked with one noise | nine more notes |
| Saxophones stayed in the low register for too long | The second register starts three semitones lower in the soprano, alto and baritone. The top key of the alto uses the third resonance | change at keys 72, 65 and 53 | 69, 62 and 50 |
| A new search made some keys better and others worse | Three ways of blowing were measured for each key and the best one kept | contrabassoon: 232 of 1,536 wrong in I-093, 272 after the new search | 205 |

Words used here: **Built** means that the code exists and its tests pass. **Run** means that we tried it and give the result. **Described** means that we did not build it.

## How it works

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/note.dark.svg"><img src="figures/note.light.svg" width="440" alt="From breath to a steady note. The breath rises smoothly and starts the reed. A vent hole weakens the lower resonance. The resonances compete and the strongest wins within a few periods. Breath noise comes in over the first 12 periods. The note then holds."></picture>

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`f`$ | pitch of the key | Hz |
| $`t`$ | time since the start of the note | s |
| $`P(t)`$ | smooth pressure of the breath | Pa |
| $`\eta(t)`$ | filtered random noise | – |
| $`\epsilon`$ | strength of the noise | – |
| $`c(t)`$ | share of the noise that is let in | – |
| $`L,\ L_0`$ | length of the tube, and of the cone up to its tip | m |
| $`n,\ k`$ | number of the wanted resonance, and of a place without pressure | – |
| $`x_k`$ | distance of that place from the entry | m |
| $`d`$ | length of the cone that is cut off at the mouthpiece | m |
| $`f_n(L)`$ | frequency of resonance $`n`$ | Hz |

**T1. Two notes for one key.** The equations of the reed have several lasting solutions. Each belongs to a resonance of the tube. Which one is reached depends on the first periods. If the growth rates of two of them are close, a small push decides. In the model the push came from the breath noise, and its random numbers differ from note to note.

**T2. Noise that waits.** The reed starts from the smooth breath alone. The noise follows when the note has grown:

```math
p_m(t) = P(t)\,\big(1+\epsilon\,c(t)\,\eta(t)\big),\qquad c(t)=\min\!\Big(1,\ \frac{f\,t}{12}\Big)^2
```

After 12 periods the noise is as strong as before, so the held note keeps its breath. At 440 Hz this takes 27 ms. It is used only for reeds. In the flutes the noise helps the jet to start, and the change made single notes worse.

**T3. Vent hole.** A register hole weakens the lower resonances. It does not harm the wanted one if it lies where that resonance has no pressure. For a cylinder closed at the reed and for a cone these places are

```math
x_k = \frac{2k-1}{2n-1}\,L \quad\text{(cylinder)},\qquad x_k = \frac{k}{n}\,L_0 - d \quad\text{(cone)},\qquad k=1,\dots,n-1
```

For the highest keys of a cone $`x_1`$ becomes smaller than zero. I-093 then drilled no hole, and a lower resonance won. Now the rule is: if $`x_k<1`$ cm and the next place is beyond 1 cm or does not exist, the hole goes to 1 cm. The oboe is the exception. It has a further hole for these keys, and a second one near the entry made them worse, so only the further one is used.

<img src="figures/resonances.en.png" width="760" alt="Input impedance of the bassoon tube for key 73. Before: peaks at 180, 270, 415 and 555 hertz; the one at 270 is the highest. This study: the peak at 555 hertz is almost twice as high as any other, and the one near 300 hertz is almost gone.">

**How to read it.** Each peak is a pitch that the tube supports. A reed prefers high peaks. The dashed line is the key. Without the hole the bassoon falls to the peak near half the pitch. With the hole that peak is almost gone, and the one of the key is the highest.

**T4. Length.** A hole shifts the resonance, so the length is corrected in rounds, at least 4 and at most 60:

```math
L \leftarrow L\,\frac{f_n(L)}{f}\qquad\text{until}\qquad \left|\frac{f_n(L)}{f}-1\right| < 0.005
```

Four rounds are enough for 837 of 842 keys.

**T5. Score of a way of blowing.** The search of I-093 tries values of reed opening and breath. Its score counts five checks: one note at each of four strengths, and a last check with 7 % more and less breath and at twice the sample rate. Only if all five pass, nine more notes are played: three noises, each with its own breath (−6 %, 0, +6 %), at the strengths 0.2, 0.7 and 0.95. Each right note adds 0.2 to the score. Among ways that pass everything the tone decides, as before. The search goes on, up to four times as long, until all are right.

**T6. Choice per key.** For 17 instruments three ways were at hand for each key: that of I-093, a new search with 48 tries and one with 110 tries. Each played 48 notes with the new tube and noise. The middle one is kept unless another has at least two fewer wrong notes ([choose.py](choose.py)).

## What counts as wrong

The program plays each key with 12 noises and the strengths 0.2, 0.45, 0.7 and 0.95. The breath changes with the noise by −6, −3, 0, 0, +3 and +6 %. A note is right if its pitch is within 30 cents, the wave repeats its shape, no lower resonance sounds within 25 dB of the strongest partial, the lowest partial is less than 22 dB below the strongest, the level is steady and the start is less than 10 dB louder than the held part. A real bassoon can have a very weak lowest partial, so this count is strict for low double reeds.

Noises 1 to 12 helped to choose the blowing (T6). Noises 13 to 24 did not. The charts show only the second group.

## Results

<img src="figures/instruments.en.png" width="760" alt="Share of wrong notes for 17 instruments before and after. Alto saxophone 24.2 to 5.8 percent, oboe 20.0 to 2.6, bassoon 19.9 to 7.0. Contrabassoon, bass flute and E flat clarinet hardly change.">

**How to read it.** Grey is I-093, blue is this study. Shorter bars are better. The numbers are in [instruments.csv](instruments.csv).

<img src="figures/keys.en.png" width="760" alt="Share of wrong notes for each key of four instruments. The tall grey bars of the alto saxophone, oboe and bassoon disappear or become much lower. Keys 23, 36 and 42 to 44 of the contrabassoon stay above 50 percent.">

**How to read it.** Each pair of bars is one key. A bar of 100 means that the key never gives its note. Of 599 keys on the 17 instruments, 36 failed in more than half of their notes before and 11 do now. The contrabassoon keeps a group of bad keys around 42 to 44.

<img src="figures/ramp.en.png" width="760" alt="Wrong notes against the number of periods over which the noise comes in, for alto saxophone, bassoon, clarinet and oboe. All have their lowest value at 12 or 24 periods. Without any noise the alto saxophone, clarinet and oboe are worst.">

**How to read it.** Left: the noise is there from the first moment. Right: no noise at all. Around 12 periods all four instruments do best. The blowing had been chosen with 12 periods, so this favours 12. It does not explain why having no noise is worse for three of the four. We did not look into that.

What each step does, counted with noises 1 to 12: with the new tube and noise but the old blowing, the 17 instruments have 4,017 wrong notes, more than the 3,507 before, because some tubes changed their length. Only the new blowing brings them to 1,169.

Slurs by 1, 2, 7 and 12 semitones: 278 of 8,088 ended on a wrong note before, 170 now ([slurs.csv](slurs.csv)). Most of what is left belongs to the contrabassoon, which became worse: 110 of 424 instead of 84.

## Spectrograms

Chromatic notes of half a second. Left: I-093. Right: this study.

| Instrument | I-093 | This study |
| --- | --- | --- |
| Bassoon, keys 70 to 74 and back | <img src="spectrograms/bassoon-old.webp" width="380" alt="Bassoon, I-093. From the third note on, a line near 270 hertz appears below the melody and the lines above lie half as far apart."> | <img src="spectrograms/bassoon-new.webp" width="380" alt="Bassoon, this study. The lowest line rises and falls with the melody near 500 hertz, and the lines above are evenly spaced."> |
| Alto saxophone, keys 61 to 64 and 78 to 80 | <img src="spectrograms/alto-saxophone-old.webp" width="380" alt="Alto saxophone, I-093. Partials of the notes two to four slide, and the seventh note shows a line at half its pitch."> | <img src="spectrograms/alto-saxophone-new.webp" width="380" alt="Alto saxophone, this study. All notes have steady partials. The seventh note starts at its own pitch. Notes two to four show a faint cloud of noise around the partials."> |

**How to read it.** Time runs to the right and pitch goes up. Brighter means louder. The lowest bright line is the note that is heard. In the bassoon on the left it drops to half the pitch for five notes.

## Other ways to do it

| Part | Built here | Run, not used | Described | Range |
| --- | --- | --- | --- | --- |
| Noise at the start | Slow entry with the square of time, reeds only | At once; 3, 6, 24, 48 periods; no noise; for all instruments | Entry when the level or the phase has settled; fixed random numbers per key; noise that depends on the opening | 0 to 200 periods, any smooth curve |
| Choice of the resonance | Vent hole at the nearest possible place | No hole; two holes (oboe) | Lower resonances damped by calculation for the first periods, start from the state of the wanted note, resonance of the player's mouth, tongue on the reed, tighter lips for high notes | 1 to 4 holes, 0 to 5 cm from the entry |
| Length | Rounds until 0.5 % | Four rounds | Bisection, Newton steps, a table, correction by the lips | 0.01 to 3 % |
| Test of the blowing | 9 further notes, then 48 per key | One noise | Growth rates from the linear equations, a map of breath and lip force, bifurcation analysis, learned classifier | 1 to 10,000 notes |
| Choice per key | Best of three, kept if within one note | One search for all keys | Smoothing over neighbouring keys, choice by listening | 2 to 100 candidates |
| During play | – | – | The program notices a wrong resonance within a few periods and changes breath, lips or hole | – |

These parts can be used with each other and with lips, free reeds, jets, bowed strings and other systems that can settle in more than one way, in hardware or software.

## Limits

- Some keys still fail in more than half of the test notes: clarinet 91, soprano saxophone 68, baritone saxophone 50, contrabassoon 23, 36 and 42 to 44, bass flute 48 to 50. The E♭ clarinet, contrabassoon and bass flute hardly improved.
- 24 instruments were not changed: 1,526 of their 45,120 test notes are wrong, 1,170 of them on the pipe organ.
- The count says nothing about tone, loudness or how natural the start sounds.
- The blowing was learned for this program. It contains no measurement of a player.
- Neighbouring keys may now use ways of blowing from different searches. We did not test whether a step in tone can be heard.
- Single notes and the slurs above were tested. Fast passages were not.

## Corrections to I-093

I-093 names keys of the saxophones, bassoon and oboe d'amore that sound an octave too low or too high, and suspects the search. The cause of the low ones was the missing vent hole. The remark that "the search does not notice a note made only of every second partial" is true but was not the reason.

## Sources

We checked that these records exist and match their titles. We did not open the full papers. The equations are our own derivation from general textbook physics.

- T. Colinot, C. Vergez, P. Guillemain, J.-B. Doc, *Multistability of saxophone oscillation regimes and its influence on sound production*, Acta Acustica 5, 33 (2021), [doi:10.1051/aacus/2021026](https://doi.org/10.1051/aacus/2021026)
- A. H. Benade, *On the Mathematical Theory of Woodwind Finger Holes*, J. Acoust. Soc. Am. 32, 1591–1608 (1960), [doi:10.1121/1.1907968](https://doi.org/10.1121/1.1907968)

Further sources are in I-093. No new patent search was made for this study.

## Reproduce

```sh
git worktree add --detach OLD bcbf6c5 && git -C OLD apply "$PWD/docs/disclosure/I-097/before.patch"      # only adds the counting command
git worktree add --detach SWEEP HEAD && git -C SWEEP apply "$PWD/docs/disclosure/I-097/ramp.patch"       # adds the variable RAMP
git worktree add --detach MIXED HEAD && git -C MIXED checkout bcbf6c5 -- shared/keisan-wind/src/skills.rs
for tree in OLD SWEEP MIXED .; do (cd $tree/shared/keisan-wind && cargo build --release --locked); done
p=shared/keisan-wind/target/release/keisan-wind
python3 docs/disclosure/I-097/measure.py OLD/$p $p CACHE      # about an hour on four cores
python3 docs/disclosure/I-097/measure.py ramp SWEEP/$p CACHE
python3 docs/disclosure/I-097/measure.py mixed MIXED/$p CACHE
python3 docs/disclosure/I-097/measure.py slurs OLD/$p $p
python3 docs/disclosure/I-097/measure.py pieces OLD/$p $p PIECES
python3 docs/disclosure/I-097/figures.py charts docs/disclosure/I-097/figures
python3 docs/disclosure/I-097/figures.py spectrograms PIECES docs/disclosure/I-097/spectrograms
(cd shared/keisan-wind && cargo test --release --locked)
```

`CACHE` is an empty folder. One key can be checked with `keisan-wind alto-saxophone hear 12 62 64`. The test `reeds_speak_whatever_the_noise` plays the keys that failed in I-093 24 times each and asks for 22 right notes.

To undo this study, revert its commits. No released instrument uses this program.

Code: Apache-2.0. No recordings, samples or trained models are used to make the sound.

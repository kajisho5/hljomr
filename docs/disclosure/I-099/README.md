# Starting and stopping the notes of a wind instrument with the tongue

**HLJOMR · Defensive publication I-099 · 2 January 2027 (JST)**

[日本語](README.ja.md) · [Program](../../../shared/keisan-wind/) · [Each instrument](touches.csv) · [Each key](notes.csv) · [Repeated notes](repeats.csv) · [Time of the release](floor.csv) · [Manifest](../I-099.sha256) · [Verify the evidence](../#verify-the-publication-history)

The wind instruments of [I-093](../I-093/) calculate the air in the tube and the reed, lips or jet of air that drives it. Until now every note began with breath alone: the pressure rose slowly, as if the player had no tongue. Players of reeds, brass and flutes mostly keep up the pressure and let the tongue hold back the air and release it. This study adds that movement. A score can ask for `breath`, `soft` (“du”) or `hard` (“tu”) before any note.

With the tongue, notes start sooner on all 34 instruments that have one. In the middle instrument the sound reaches half its level after 58 ms with breath alone, 33 ms with the soft tongue and 22 ms with the hard one. Repeated notes of the brass, which ran into each other, now have a gap. Of 112,416 test notes for each kind of start, 2,528 were wrong with breath alone, 1,676 with the soft tongue and 1,686 with the hard one. English horn, contrabass clarinet, contrabassoon, flute, alto flute and shinobue fail more often with the tongue than without.

**Prototype. Nobody has listened to this version when this is written.** The instruments on the website and in the plugins have not changed. A score that does not mention the tongue gives exactly the same samples as before, except on the five low instruments whose blowing was chosen again.

| Found during the work | Change | Before | This study |
| --- | --- | --- | --- |
| Every note began with breath alone | The tongue holds the air and lets it go in 8 or 3 ms | Trumpet, half level after 20.9 ms | 6.4 and 5.4 ms |
| A faster start alone did not separate repeated notes | The tongue also stops the old note in 5 ms and stays for 12 or 25 ms | Trumpet, same note twice: 2.4 dB dip with a 3 ms start alone | 19.6 dB |
| On low notes a release in 3 ms made the tube settle on another pitch | The breath never returns faster than in one period of the note | Hard tongue, keys up to 56: contrabassoon 440 of 1,536 wrong, bassoon 152 of 1,104 | 132 and 13 |
| The blowing of I-098 had been chosen for slow starts only | The search tries all three starts. Five low instruments chosen again, key by key | 911 of 18,528 wrong with breath alone | 797 |

## How it works

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/tongue.dark.svg"><img src="figures/tongue.light.svg" width="470" alt="How the tongue starts and ends a note. The lungs keep up the pressure. The tongue stops the air in 5 milliseconds. It stays for 12 milliseconds when soft or 25 when hard. It lets go, and the air is back in 8 or 3 milliseconds, or in one period of the note if that is longer. The reed, lips or jet of air starts again from rest. In the tube and the room the old note rings on under the new one. The next note begins again at the tongue."></picture>

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`b(t)`$ | breath that reaches the mouthpiece, 0 to 1 of the pressure the note asks for | – |
| $`t`$ | time since the note was asked for | s |
| $`t_c`$ | time for which the tongue stays | s |
| $`\beta`$ | $`b`$ of the old note when the new one is asked for | – |
| $`T_r,\ T_s`$ | time of the release and of the stop, each from 10 to 90 % | s |
| $`f`$ | pitch of the note | Hz |
| $`s`$ | strength of the note, 0 to 1 | – |
| $`p_m`$ | pressure in the mouth | Pa |

**Breath.** In all cases the program feeds the reed, lips or jet with $`p_m\,b(t)`$. For a jet of air it scales the speed with $`\sqrt{b}`$. Only $`b(t)`$ changes here. For a new note

```math
b(t)=\begin{cases}0 & t<t_c\\[2pt] 1-e^{-2.2\,(t-t_c)/T_r} & t\ge t_c\end{cases}
```

and for the note that ends

```math
b(t)=\beta\,e^{-2.2\,t/T_s}
```

The factor 2.2 is $`\ln 9`$ and turns a time from 10 to 90 % into a time constant.

| Start | Release $`T_r`$ | Contact $`t_c`$ after a sounding note | Stop $`T_s`$ |
| --- | --- | --- | --- |
| `breath` | $`T_b=T_0+(T_1-T_0)\,s`$, between 18 and 60 ms | none | 30 to 40 ms |
| `soft` | $`\min\big(T_b,\,\max(8\ \text{ms},\,1/f)\big)`$ | $`12\ \text{ms}\cdot\beta`$ | 5 ms before another note, else as `breath` |
| `hard` | $`\min\big(T_b,\,\max(3\ \text{ms},\,1/f)\big)`$ | $`25\ \text{ms}\cdot\beta`$ | 5 ms |

**Two columns of air.** With `breath`, a note played before the last one has ended is a slur: the new note takes over the air of the tube and the movement of the reed. With the tongue, the program starts a second tube at rest and lets the first ring out. The equations for the air are linear, so the two can be added. The old note therefore decays by the losses of the tube while the tongue is still on the reed. What the program does not do is let the remaining wave act on the new reed. If another note arrives while the tongue is still on the reed, it replaces the waiting one and the contact runs on. When a key is let go and an older one is still held, the program returns to it with a slur, not with a stroke of the tongue.

**One period as the lower limit.** The wave needs about one period to travel down the tube and back. Until it returns, the reed or lips do not feel the pitch of the tube. Our explanation is that a faster rise only adds energy to high resonances, and a low instrument can lock on one of them. We tested the limit, not the explanation. On loud notes below about 50 Hz one period is longer than the start with breath alone. There the tongue uses the time of the breath, so it is never the slower of the two.

**Which instruments.** Single and double reeds, brass and flutes. The pipe organ has a valve instead ([I-098](../I-098/)). Accordion, bandoneon, harmonica, melodica, reed organ and sho ignore the setting. On a harmonica and a melodica a player can use the tongue; the model does not.

**In a score.** `1.20 tongue hard` sets the start of all following notes. A phrase can mix all three: separate notes with `hard`, softer ones with `soft`, a slur with `breath`.

**Blowing of five low instruments.** The search of [I-097](../I-097/) checks a candidate with nine extra notes. Three of them now start softly and three hard. We searched with 48 and, except for the bass flute, 110 rounds. For each key we compared the old blowing and the new ones with 24 noises and the three starts. We took the one with the fewest wrong notes in total among those that were no worse with breath alone.

## Results

The count is the one of I-097: pitch within 30 cents, a waveform that repeats, no lower resonance, a steady level, from 0.16 s after the start; noises 1 to 12 and 25 to 36, four strengths and breath up to 6 % weaker or stronger. Noises 1 to 24 helped to choose the blowing of the five low instruments.

<img src="figures/rise.en.png" width="760" alt="Time until each of 34 instruments reaches half its level. Breath alone takes 16 to 93 milliseconds, the soft tongue 6 to 77, the hard one up to 74. Reeds and brass become much faster, flutes only by about 10 to 25 milliseconds.">

**How to read it.** Each row is one instrument. We took the median of the right notes of each key, separately for the two sets of noise, and then the median of those values. Wrong notes do not count, so a key with no right note (bass flute 48 and 49) has no time. Further left is faster. Flutes gain less. The jet of air and the wave in the tube build each other up over many periods, and the tongue does not change that. The time is read in steps of one or a few periods, so 0 means “within the first step”.

<img src="figures/wave.en.png" width="760" alt="Waveform of the same alto saxophone note played twice without a gap. With breath alone the old note fades over 30 milliseconds and the new one is still growing after 150. With the soft tongue it is back after about 110 milliseconds, with the hard one after about 80.">

**How to read it.** Alto saxophone, middle C twice; the dashed line is the second note. With breath alone the old note fades slowly and the new one is still growing after 150 ms. With the hard tongue the note is full again after about 80 ms. About 50 ms of that are nearly silent: this note needs many periods to build up in the model.

<img src="figures/floor.en.png" width="760" alt="Wrong notes with the hard tongue against the shortest time in which the breath returns. Contrabassoon falls from 29 to 18, 9 and 7 percent. Bassoon falls from 14 to 7 and 1 percent and rises to 2. Contrabass clarinet rises slowly from 0.7 to 1.5 percent. The tuba stays at zero.">

**How to read it.** From left to right the breath returns more slowly on low notes. At one period most of the gain is there. At 1.5 periods the contrabassoon still gets a little better (132 to 110 wrong notes), but the bassoon gets worse (13 to 22), and so does the baritone saxophone, whose blowing was not chosen again (8, 2, 0 and 21 of 1,008 wrong). We kept one period. Brass does not care ([floor.csv](floor.csv), noises 25 to 36). The blowing of the bassoons was chosen with the limit of one period, which favours that point.

<img src="figures/wrong.en.png" width="760" alt="Share of wrong notes for each instrument and start. With the tongue most reeds improve, brass is almost free of wrong notes, and English horn, contrabass clarinet, contrabassoon, flute, alto flute and shinobue get somewhat worse.">

**Repeated notes.** One middle key was played twice without a gap ([repeats.csv](repeats.csv)). The level between the two notes fell by this much:

| | Breath alone | Soft | Hard |
| --- | --- | --- | --- |
| Trumpet | 3.6 dB | 14.1 dB | 19.6 dB |
| Cornet | 3.3 | 12.5 | 22.0 |
| Trombone | 6.1 | 8.8 | 10.5 |
| Horn | 8.9 | 14.1 | 13.5 |
| Tuba | 1.4 | 6.8 | 7.0 |
| Sousaphone | 5.3 | 4.1 | 4.3 |

On reeds and flutes the gap was already 10 to 36 dB with breath alone, except on the contrabassoon (2.9 dB). There the tongue mainly brings the second note back sooner. On low brass the tube rings on through the gap. On the sousaphone the tongue makes no clearer gap at all.

**Five low instruments, breath alone.** Of 18,528 notes, 911 were wrong before the new choice and 797 after it. With noises 1 to 12, which helped to choose, 436 became 377. With noises 25 to 36, which did not, 475 became 420. Seven single keys got worse by one or two notes of 48: bassoon 40, 44, 53 and 73, contrabassoon 40 and 51, bass flute 53. Slurs: see [relearned.csv](relearned.csv); contrabassoon 72 to 64 of 424, bassoon 3 to 4 of 568, the others unchanged.

## Spectrograms

Alto saxophone, eight separate notes of 0.36 s.

| Breath alone | Hard tongue |
| --- | --- |
| <img src="spectrograms/breath.webp" width="380" alt="Breath alone. The partials of each note fade in one after the other, and the first note starts with noise."> | <img src="spectrograms/hard.webp" width="380" alt="Hard tongue. All partials of the repeated notes start together, and more partials are strong."> |

**How to read it.** Time runs to the right and pitch upwards; bright is loud. In the left picture the lines of a note begin one after the other. In the right one they begin almost together, most clearly in the first two and last two notes.

## Other ways to do it

| Part | Built here | Run, not used | Described | Range |
| --- | --- | --- | --- | --- |
| Release | Exponential, 3 or 8 ms, never shorter than one period | 5 and 12 ms; limits of 0, 0.5 and 1.5 periods | A straight or measured curve, a burst of pressure built up behind the tongue, time set by strength or speed of playing | 0.5 to 60 ms |
| Contact | 12 or 25 ms, shorter when the old note is already weak | 0 and 37 ms | Time taken from the speed of the passage, double and triple tonguing with two different strokes, flutter tongue | 0 to 80 ms |
| Stop | Breath cut in 5 ms | The normal end of 30 to 40 ms | Tongue damps the reed itself, half tonguing that leaves the reed swinging, stop by breath only | 1 to 100 ms |
| Where the tongue acts | On the breath, as a factor | – | On the reed as a force and added damping; on the opening between the lips; noise of the released air; syllables that change the mouth resonance | – |
| Old air in the tube | Rings out on its own, added to the new note | – | New reed driven by the remaining wave; same tube kept with the reed held shut | 1 to 4 columns |
| Who decides | A word in the score | – | Key strength, gap between notes, a controller, a program that reads the phrase | – |

These parts can be used with each other, with recordings of the start of a note, with digital waveguides, finite differences or modes, in hardware or software.

## Limits

- All times are design values. 25 ms lies within the spread that a study of clarinet players measured for the contact of the tongue in portato (37 ms on average, standard deviation 14 ms); our values were not fitted to it.
- The tongue never touches the reed in the model. It only changes the breath. There is no sound of the tongue and no puff of air.
- English horn (85 to 127 wrong notes), contrabass clarinet (4 to 144), contrabassoon (192 to 257), flute (79 to 99), alto flute (114 to 136) and shinobue (28 to 34) fail more often with the hard tongue than with breath alone. English horn 63, contrabassoon 23 and 36 and bass flute 48 and 49 fail in more than half of the notes.
- The limit of one period does not help every instrument. With the old blowing and noises 1 to 24, the contrabass clarinet failed in 79 of 3,744 hard notes at 3 ms and in 176 with the limit. We kept one rule for all.
- Some alto saxophone notes still build up slowly. With the hard tongue, B-flat below middle C goes from 10 to 70 percent of its size in 17 to 18 ms, but the notes measured from middle C to the F above it (60, 61, 62, 64 and 65) take 35 to 50 ms, and one loud D takes 108. We did not find the cause.
- One key for each instrument was tested for repeated notes. Fast passages, double tonguing and the change between slurred and tongued notes were not counted.
- The count says nothing about tone or how natural the start sounds.

## Correction to I-093 and I-098

I-093 says that there is no tongue stroke. This program has one now. Flutter, growl, mutes, key noise and the resonance of the mouth are still missing. I-098 gives 2,699 and 1,482 wrong notes for 41 instruments; those counts are with breath alone.

## Sources

Read in full text for this study:

- M. Pàmies-Vilà, A. Hofmann, V. Chatziioannou, *Analysis of tonguing and blowing actions during clarinet performance*, Front. Psychol. 9, 617 (2018), [doi:10.3389/fpsyg.2018.00617](https://doi.org/10.3389/fpsyg.2018.00617). Source of the contact time above, and of the observation that the pressure in the mouth stays up between tongued notes.

We checked that these records exist and match their titles. We did not open the papers:

- W. Li, A. Almeida, J. Smith, J. Wolfe, *How clarinettists articulate: The effect of blowing pressure and tonguing on initial and final transients*, J. Acoust. Soc. Am. 139, 825–838 (2016), [doi:10.1121/1.4941660](https://doi.org/10.1121/1.4941660)
- W. Li, A. Almeida, J. Smith, J. Wolfe, *The effect of blowing pressure, lip force and tonguing on transients: A study using a clarinet-playing machine*, J. Acoust. Soc. Am. 140, 1089–1100 (2016), [doi:10.1121/1.4960594](https://doi.org/10.1121/1.4960594)
- V. Chatziioannou, A. Hofmann, *Physics-based analysis of articulatory player actions in single-reed woodwind instruments*, Acta Acust. united Acust. 101, 292–299 (2015), [doi:10.3813/aaa.918827](https://doi.org/10.3813/aaa.918827)

Further sources are in [I-093](../I-093/#sources). No new patent search was made for this study.

## Reproduce

```sh
git worktree add --detach OLD 7855c4b
git worktree add --detach TRIAL HEAD && git -C TRIAL apply "$PWD/docs/disclosure/I-099/floor.patch"   # adds the variable PERIODS
for tree in OLD TRIAL .; do (cd $tree/shared/keisan-wind && cargo build --release --locked); done
p=shared/keisan-wind/target/release/keisan-wind
python3 docs/disclosure/I-099/measure.py OLD/$p $p CACHE      # roughly 20 minutes on four cores
python3 docs/disclosure/I-099/measure.py floor TRIAL/$p
python3 docs/disclosure/I-099/measure.py pieces $p PIECES
python3 docs/disclosure/I-099/figures.py charts docs/disclosure/I-099/figures
python3 docs/disclosure/I-099/figures.py spectrograms PIECES docs/disclosure/I-099/spectrograms
(cd shared/keisan-wind && cargo test --release --locked)
```

`CACHE` is an empty folder. Five tests cover the tongue: faster starts, the gap between repeated notes, a gap that survives a third note during the contact, no stroke when a key is let go, and a start that is never slower than with breath alone.

To undo this study, revert its commits. No released instrument uses this program.

Code: Apache-2.0. No recordings, samples or trained models are used to make the sound.

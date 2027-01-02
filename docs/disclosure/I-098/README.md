# An organ blown by a steady wind, and where a wind instrument changes register

**HLJOMR · Defensive publication I-098 · 2 January 2027 (JST)**

[日本語](README.ja.md) · [Program](../../../shared/keisan-wind/) · [Each instrument](instruments.csv) · [Each key](notes.csv) · [Each cause](steps.csv) · [Slurs](slurs.csv) · [Manifest](../I-098.sha256) · [Verify the evidence](../#verify-the-publication-history)

The wind instruments of [I-093](../I-093/) calculate the air in the tube and the reed, lips or jet of air that drives it. After [I-097](../I-097/), 1,170 of the 2,699 notes that still failed belonged to one instrument, the pipe organ. The program blew its pipes as a person blows a flute: harder for a stronger key stroke, and with a slow unsteadiness. An organ gets its wind from a blower at one pressure. This study gives it that wind. It also moves the point where three reed instruments change to the next resonance.

Of 73,872 test notes on 41 instruments, 2,699 were wrong before and 1,482 are wrong now. On the organ 1,170 became 152 of 4,080; with the steady wind the four strengths sound the same, so these are 38 of 1,020 different notes, each counted four times. Five instruments were changed. With breath noise that had played no part in choosing the blowing, their wrong notes fell from 1,638 to 579 of 10,944. On the organ, pipe 37 went from 43 to 44 wrong notes of 48 with the noises used for the choice, and pipes 68 and 71 from 3 to 4 with the others. No other key got worse. The other 36 instruments give exactly the same samples as before.

**Prototype. Nobody has listened to this version when this is written.** A note on the right pitch is not yet a good sound. The instruments on the website and in the plugins have not changed.

| Found during the work | Change | Before | This study |
| --- | --- | --- | --- |
| A stronger key stroke blew the organ harder | The wind has one speed | Keys 48 to 96 with the old blowing: 276 of 2,352 wrong | 60 |
| The slow unsteadiness of a player moved the pitch of the organ | None for the organ. The fine noise of the air stays | Pitch of key 72 moves by 5.8 cents | 0.3 cents, and steady after 0.8 s |
| The wind came in at a speed that depended on the key stroke | The valve opens in 20 ms, from 10 to 90 % | Keys 48 to 63, after the two changes above: 36 of 768 wrong | 0 |
| The contrabassoon overblew from key 42 up, on a resonance it did not hold | It stays on the first resonance up to key 46 | Keys 42 to 46: 240 of 480 wrong | 20 |
| Soprano saxophone 68 was the highest key of the first register | It is now the lowest of the second | 68 of 96 wrong | 18 |
| Clarinet 91 had no stable blowing on the third resonance | It uses the fourth | 73 of 96 wrong | 21 |
| The search had missed a working point for bass flute 50 | A grid over breath and lips found one | 96 of 96 wrong | 24 |

## How it works

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/wind.dark.svg"><img src="figures/wind.light.svg" width="470" alt="The organ in this study. A blower keeps the same pressure for every note. The key only says when. A valve opens in 20 milliseconds. A jet of air has a steady speed with a little noise and no slow drift. It drives three rows of pipes, at the key, one octave and two octaves higher. The room adds its echo. The pipe moves the jet."></picture>

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`f`$ | pitch of the pipe | Hz |
| $`t`$ | time since the key went down | s |
| $`W`$ | distance from the slit to the edge | m |
| $`U(t)`$ | speed of the jet | m/s |
| $`\theta`$ | speed of the jet in units of $`fW`$ | – |
| $`b(t)`$ | wind in the pipe, 0 to 1 | – |
| $`\tau`$ | time constant of the valve; it opens from 10 to 90 % in $`\tau\ln 9`$ | s |
| $`s`$ | strength of the key stroke, 0 to 1 | – |
| $`d(t)`$ | slow random drift, below about 2.5 Hz | – |
| $`n,\ L`$ | number of the resonance that is played, length of the tube | –, m |

**Before.** The program set the speed of the jet for every instrument with a mouth hole as

```math
U(t)=\theta(s)\,f\,W\,\sqrt{b(t)}\;\big(1+0.03\,d(t)\big)
```

and $`d(t)`$ also bent the wanted pitch by $`2\,d(t)`$ cents. For a flute both belong to the player.

**Now, for pipes.** Strength and drift are gone:

```math
U(t)=\theta_0\,f\,W\,\sqrt{b(t)},\qquad b(t)=1-e^{-t/\tau},\qquad \tau=\frac{20\ \text{ms}}{\ln 9}\approx 9.1\ \text{ms}
```

$`\theta_0`$ is the middle of the old range. The jet needs the time $`W/(0.4\,U)`$ to reach the edge, so one value of $`\theta_0`$ means the same share of a period on every pipe. Each pipe then has its own factor, found by the search of I-097. The fast noise of the air is unchanged. The key stroke no longer changes loudness or tone: a soft and a hard stroke give the same level within 1 %.

**Where the register changes.** A reed tube can be played on resonance $`n`$ at length $`L_n`$. Near the change, two lengths serve the same key. I-093 took the change from the fingering of real instruments. Here we tried the change at two or three other keys, ran the search of I-097 on the keys around it and kept the place with the fewest wrong notes:

| Instrument | Change before | Change now | Also tried |
| --- | --- | --- | --- |
| Contrabassoon, first to second resonance | key 42 | key 47 | 45: 69 of 576 wrong on keys 41 to 46, against 32 with 47 |
| Soprano saxophone, first to second | 69 | 68 | 67: that key fails in 67 of 96 |
| Clarinet, third resonance to another one | none | 91 on the fourth | 91 on the second: 96 of 96 wrong |

These counts come from the search with noises 1 to 24. This is a choice for the model. It is not a fingering chart.

**Choice for each pipe.** Three ways of blowing were ready for each pipe: the one of I-093 and new ones from 24 and 48 rounds of the search. Each played 24 noises with the new wind. The one from 24 rounds was replaced where another failed with fewer of them.

## Results

The count is the one of I-097: 12 noises, four strengths and breath up to 6 % weaker or stronger for every key. A note is right if its pitch is within 30 cents, its waveform repeats, no lower resonance sounds and its level is steady. It listens from 0.16 s after the start. Noises 1 to 24 helped to choose the blowing, 25 to 36 did not. The charts show 25 to 36. An organ pipe now gives the same note at all four strengths, so each of its results counts four times and its numbers are multiples of four. We kept this to compare with the old program on the same scale.

<img src="figures/organ.en.png" width="760" alt="Wrong notes of each organ pipe. Before, many of the low pipes fail in half of the notes, the middle ones in about 6 percent and the highest ones in up to 100 percent. Now only pipes 36 to 41 fail often, and 36 to 38 in more than half.">

**How to read it.** Each pair of bars is one pipe; 100 means it never sounded right. The keyboard ends at 96. The pipes above it sound only in the upper rows.

<img src="figures/steps.en.png" width="760" alt="Wrong notes after each change, with the old blowing. Keys 36 to 47 fall from 61 to 47, 38 and 40 percent, and to 8 percent when the count starts at 0.4 seconds. Keys 48 to 63 fall from 21 to 0. Keys 64 to 96 fall from 7 to 1. Pipes 97 to 120 fall from 35 to 30, then to 7, 5 and 6.">

**How to read it.** Each step keeps the changes to its left. The blowing is still the old one, so this shows the wind alone. The last point changes only the count: it listens from 0.4 s instead of 0.16 s. Most low notes that fail at 0.16 s pass at 0.4 s. Their tone builds up too slowly in this model. We did not change the count for the results.

<img src="figures/drift.en.png" width="760" alt="Pitch of organ key 72 over four seconds. Before, it wanders between about minus 3.6 and plus 2.3 cents. Now it stays within 0.3 cents.">

**How to read it.** 100 cents are one semitone. The grey line wanders like a player's breath. The blue one holds still, like a pipe on a steady wind. A shift of 3 cents is hard to hear in one note, but it makes the waveform change from period to period, and the count rejects that.

<img src="figures/others.en.png" width="760" alt="Wrong notes of each key of the clarinet, soprano saxophone, contrabassoon and bass flute. Clarinet 91, soprano 68, contrabassoon 42 to 46 and bass flute 50 become much better. Contrabassoon 23 and bass flute 48 and 49 stay above 50 percent.">

Of 228 keys and pipes on the five instruments, 24 failed in more than half of their notes before and 6 do now. Slurs by 1, 2, 7 and 12 semitones that end on a wrong note fell from 87 to 73 of 1,936 on the four other instruments ([slurs.csv](slurs.csv)).

## Spectrograms

Eight organ notes of half a second, in turn soft and strong key strokes.

| I-093 | This study |
| --- | --- |
| <img src="spectrograms/organ-old.webp" width="380" alt="Organ, I-093. The soft first and third notes are full of noise between the partials, and upper partials start later than the lowest ones."> | <img src="spectrograms/organ-new.webp" width="380" alt="Organ, this study. Soft and strong strokes look alike, and the partials are thin lines with little noise between them."> |

**How to read it.** Time runs to the right and pitch upwards; bright is loud. In the left picture the first and third note, played softly, have a haze of noise between the lines. In the right one the strength of the stroke makes no difference.

## Other ways to do it

| Part | Built here | Run, not used | Described | Range |
| --- | --- | --- | --- | --- |
| Wind pressure | One speed for all pipes, with a factor for each | Strength at its lowest or highest value | Pressure that sags when many pipes sound, a tremulant that shakes the wind on purpose, one pressure for each row, a swell box for loudness | 200 to 5,000 Pa |
| Valve | Exponential, 20 ms from 10 to 90 % | 5 and 15 ms | Opening that follows the travel of the key, a puff when the valve opens, electric action | 2 to 200 ms |
| Slow drift | None | The drift of a player | Drift shared by all pipes, slow detuning by temperature | 0 to 10 cents |
| Change of register | One key, chosen by counting wrong notes | Change at other keys | Two fingerings for one key, chosen by the note before; change by breath | 1 to 5 registers |
| Counting | From 0.16 s | From 0.4 s | From a fixed number of periods, a measure of the build-up time itself | 0.05 to 2 s |

These parts can be used with each other, with reed pipes, free reeds, flutes and other tubes, in hardware or software.

## Limits

- Six keys still fail in more than half of the notes: organ 36 to 38, contrabassoon 23, bass flute 48 and 49. A wide grid over breath and lips found no working point for the two flute keys.
- The low organ pipes speak slowly. We did not look for the cause in the model.
- We did not find out why strong strokes failed more often. The pitch of a steady note moved by about 1 cent between soft and strong ([strength.csv](strength.csv)), which does not explain it.
- Only flue pipes are calculated. The rows are fixed, without stops.
- The count says nothing about tone, loudness or how natural the start sounds. The blowing was learned for this program.
- The wind speed and the valve time are design values. No organ was measured.

## Correction to I-097

I-097 lists contrabassoon 42 to 44 among the keys that still fail and does not name a cause. The cause was the change of register at key 42. With the change at 47, 7 of 288 notes on these keys are wrong.

## Sources

We checked that this record exists and matches its title. We did not open the full paper. The equations describe our own program.

- N. H. Fletcher, *Sound production by organ flue pipes*, J. Acoust. Soc. Am. 60, 926–936 (1976), [doi:10.1121/1.381174](https://doi.org/10.1121/1.381174)

Further sources are in [I-093](../I-093/#sources). No new patent search was made for this study.

## Reproduce

```sh
git worktree add --detach OLD 62d0bfd
git worktree add --detach STEPS 62d0bfd && git -C STEPS apply "$PWD/docs/disclosure/I-098/steps.patch"   # adds the variables EVEN, DRIFT, START and FROM
for tree in OLD STEPS .; do (cd $tree/shared/keisan-wind && cargo build --release --locked); done
p=shared/keisan-wind/target/release/keisan-wind
python3 docs/disclosure/I-098/measure.py OLD/$p $p CACHE      # roughly 7 minutes on four cores
python3 docs/disclosure/I-098/measure.py steps STEPS/$p CACHE
python3 docs/disclosure/I-098/measure.py pitch OLD/$p $p
python3 docs/disclosure/I-098/measure.py pieces OLD/$p $p PIECES
python3 docs/disclosure/I-098/figures.py charts docs/disclosure/I-098/figures
python3 docs/disclosure/I-098/figures.py spectrograms PIECES docs/disclosure/I-098/spectrograms
(cd shared/keisan-wind && cargo test --release --locked)
```

`CACHE` is an empty folder. The test `organ_wind_is_steady` fails without the steady wind.

To undo this study, revert its commits. No released instrument uses this program.

Code: Apache-2.0. No recordings, samples or trained models are used to make the sound.

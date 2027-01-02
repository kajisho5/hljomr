# Choosing how to blow each key of the saxophones and clarinets, with the start of the note in view

**HLJOMR · Defensive publication I-101 · 3 January 2027 (JST)**

[日本語](README.ja.md) · [Program](../../../shared/keisan-wind/) · [Each instrument](instruments.csv) · [Each key](keys.csv) · [All candidates](candidates.csv) · [Choice](choose.py) · [Manifest](../I-101.sha256) · [Verify the evidence](../#verify-the-publication-history)

The wind instruments of [I-093](../I-093/) calculate the air in the tube and the reed that drives it. How far the reed is open and how hard the player blows is stored for every key. These values had been chosen for notes that hold their pitch and come close to the partials of a real instrument. Nothing in the choice asked how soon the note begins, and [I-099](../I-099/) found saxophone notes that still took long to build up with a clear stroke of the tongue.

This study chooses the values of four saxophones and three clarinets again. A candidate is refused if any kind of start fails more often than before or if the note begins later, unless it saves at least 5 % of the notes. With noises that took no part in the choice, 107 of 252 keys start sooner with the hard tongue, 140 start as before and 5 start later. Of 24,192 notes for each kind of start, 691 instead of 860 are wrong with breath alone, 119 instead of 353 with the soft tongue and 81 instead of 379 with the hard one. Slurs became worse: 57 instead of 41 of 3,416 are wrong.

**Prototype. Nobody has listened to this version when this is written.** The instruments on the website and in the plugins have not changed.

| Found during the work | Change | Before | This study |
| --- | --- | --- | --- |
| The choice ignored the time until a note speaks | Three candidates from a grid of 132 ways for each key, with points for a late start | Hard tongue, median of the alto saxophone 35.1 ms | 28.5 ms |
| The smallest total let single keys become slower | A slower candidate is refused | – | – |
| That rule alone also refused candidates that cured a failing key, because they were a few milliseconds slower | A candidate that saves 29 of 576 notes is never refused | Hard tongue, 224 of 24,192 wrong with the strict rule | 81 |
| One noise is not enough to time a start: two keys with unchanged values seemed to go from 50 to 67 ms | The median of 24 noises and four strengths | Strict rule judged with one noise: 11 keys slower in the later check | strict rule with the median: none of 252 |

## How it works

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/choice.dark.svg"><img src="figures/choice.light.svg" width="470" alt="How one way of blowing is chosen for each key. For one key the opening of the reed and the breath are free. There are five candidates: the old way, one search, and three from a grid of 132. Each plays 192 notes with each kind of start; wrong notes are counted, the start is timed and the partials are read. Candidates with more wrong notes or a slower start than before are dropped, unless they save five percent of the notes. Points are added for wrong notes, partials and time. The last step takes the best path over all keys, where jumps in tone between neighbours cost points."></picture>

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`k`$ | key | – |
| $`c,\ c_k`$ | a candidate, and the one taken for key $`k`$ | – |
| $`w_j(k,c)`$ | wrong notes of 192 with the start $`j`$: breath, soft or hard tongue | – |
| $`\tau(k,c)`$ | time to half the level with the hard tongue, median of the right notes | ms |
| $`d(k,c)`$ | mean distance from the partials of the real instrument used in I-093 | dB |
| $`p_i(k,c)`$ | level of partial $`i`$ under the strongest one, six partials at four strengths, not below −40 | dB |

**Candidates.** `old` is the way of I-099. `listen` comes from the search of I-099 with a term for slow starts. The other three come from a grid: 11 openings of the reed by 12 pressures, each tuned and then played with up to 24 notes ([search.patch](search.patch)). [join.py](join.py) takes one point of the grid for each key so that neighbours do not jump, with 0.2, 0.3 or 0.5 points for each millisecond.

**Refused.** A candidate is out if for any start

```math
w_j(k,c)>w_j(k,\text{old})\quad\text{or}\quad \tau(k,c)>\tau(k,\text{old})
```

except when it saves many notes in total:

```math
\sum_j w_j(k,\text{old})-\sum_j w_j(k,c)\ \ge\ 29 \qquad(5\ \%\text{ of }3\times192)
```

The old way always passes, so there is always an answer.

**Chosen.** The rest is a shortest path, found by dynamic programming over the keys from low to high:

```math
\min_{c_1\dots c_n}\ \sum_k\Big[\frac{1}{14}\sum_j w_j(k,c_k)+d(k,c_k)+\frac{\tau(k,c_k)}{6}\Big]+\frac12\sum_{k>1}\frac1{24}\sum_{i=1}^{24}\big|p_i(k,c_k)-p_i(k-1,c_{k-1})\big|
```

One more wrong note in each of the three starts therefore weighs as much as 0.21 dB of tone or 1.3 ms. These weights are our decision. They were not fitted to listening.

**Result of the choice.** 99 keys keep their old values, 77 take `listen`, 32 `rise-2`, 26 `rise-3` and 18 `rise-5`. Where `listen` has the same values as `old`, we count the key as unchanged.

## Results

The count is the one of [I-097](../I-097/#what-counts-as-wrong). The candidates were judged with the noises 0 to 23 and 100 to 123, the results below use 300 to 323. Each key plays 96 notes with each start.

<img src="figures/rise.en.png" width="760" alt="Time to half the level with the hard tongue for every key of seven instruments. Five of the new values lie above the old ones, the rest are equal or lower. The largest gains are on low keys of the baritone saxophone and the contrabass clarinet, by up to 38 milliseconds.">

**How to read it.** Each point is one key; lower is sooner. Where only blue is visible, both are equal. The time is read in steps of one or a few periods of the note, which explains the saw teeth and why many keys are exactly equal. The largest gain is 38 ms, key 39 of the baritone saxophone. The lines are not smooth: a neighbour can start twice as fast. We do not know whether that can be heard.

| Median over the keys, ms | Breath | | Soft | | Hard | |
| --- | --- | --- | --- | --- | --- | --- |
| | before | after | before | after | before | after |
| Alto saxophone | 85.8 | 69.3 | 45.3 | 39.2 | 35.1 | 28.5 |
| Tenor saxophone | 77.0 | 68.7 | 34.2 | 33.0 | 28.9 | 23.5 |
| Soprano saxophone | 64.8 | 55.4 | 34.3 | 30.6 | 24.1 | 20.4 |
| Baritone saxophone | 77.1 | 61.1 | 30.5 | 28.9 | 30.5 | 24.2 |
| Clarinet | 81.0 | 64.5 | 51.2 | 40.0 | 37.5 | 27.4 |
| E♭ clarinet | 70.7 | 66.2 | 45.8 | 38.5 | 37.8 | 28.8 |
| Contrabass clarinet | 70.1 | 51.4 | 61.1 | 42.8 | 61.0 | 42.8 |

<img src="figures/wave.en.png" width="760" alt="Waveform of the C sharp above middle C on the alto saxophone with the hard tongue. Before, the note grows for about 80 milliseconds. After, it is close to its full size after about 30.">

**How to read it.** One note of the alto saxophone, the C sharp above middle C. The dashed line is the moment the note is asked for. We show this key because the change is large; the D next to it starts as before.

<img src="figures/wrong.en.png" width="760" alt="Share of wrong notes before and after for each instrument and start. With the tongue every bar becomes shorter. With breath alone the tenor saxophone rises from 3.0 to 3.5 and the contrabass clarinet from 0.2 to 0.9 percent.">

**How to read it.** Shorter is better. With the tongue all seven instruments improved. With breath alone the tenor saxophone (91 to 106 wrong of 3,072) and the contrabass clarinet (8 to 33 of 3,744) got worse. This is the price of the 5 % rule: a few of their keys now hold well with the tongue and less well without it.

**Slurs.** 3,416 slurred pairs: alto 3 to 0 wrong, tenor 2 to 7, soprano 0 to 2, baritone 2 and 2, clarinet 0 and 0, E♭ clarinet 10 to 20, contrabass clarinet 24 to 26. They were not part of the choice.

**Tone.** The mean distance from the partials of the real instrument went from 5.6–7.1 dB to 5.7–6.8 dB (medians of the seven instruments). That is hardly a change.

## Spectrograms

Alto saxophone, eight separate notes with the hard tongue.

| Before | After |
| --- | --- |
| <img src="spectrograms/before.webp" width="380" alt="Before. After the second note the upper partials appear late, and a noisy region lies between the partials at the start of each note."> | <img src="spectrograms/after.webp" width="380" alt="After. Nearly the same picture. In some notes the partials between one and two kilohertz begin a little sooner."> |

**How to read it.** Time runs to the right, pitch upwards; bright is loud. The pictures are close to each other. Most notes of this phrase still begin with a blurred stretch before the partials stand clear.

## What listeners have said so far

One person, the owner of this project, compared older versions of these instruments, blind and with known tunes. We list all answers on wind instruments of that round, because they set the limits of what this study can claim.

| Compared | Answer |
| --- | --- |
| Clarinet, released or prototype | Released. In an earlier round ([I-095](../I-095/)) the prototype was preferred |
| Flute, released or prototype | Released. In the earlier round the prototype was preferred |
| Alto saxophone, prototype or recorded single notes joined | No choice. “A mix of A and B would be good” |
| Alto saxophone, with human-like timing or mechanical | No choice. “Both are somehow strange” |
| Trombone, prototype or recorded single notes joined | The recording |

The prototypes were earlier versions than the one of this study. In the saxophone phrase we later found a middle C that flipped to a higher note. We do not know whether that is what sounded strange. The released sounds therefore stay as they are.

## Other ways to do it

| Part | Built here | Run, not used | Described | Range |
| --- | --- | --- | --- | --- |
| Candidates | The old values, one search, a grid joined with three weights | The best of the grid alone; the smallest total without a refusal | Gradient or evolutionary search, Bayesian optimisation, a model that predicts the onset from the reed and the impedance of the tube, measured values of players | 2 to 1,000 for each key |
| Time of the start | Half the level, median over noises and strengths | 10 to 70 % of the level in one noise | Time to a stable pitch, growth rate of the first mode from linear stability analysis, time until a listener hears the note | 1 to 200 ms |
| Condition | Never worse than before in wrong notes and time, unless 5 % of the notes are saved | The strict rule without the exception; exceptions for named keys | A tolerance for each start, a limit in ms for each register | 2 to 10 % |
| Neighbours | Cost for jumps of the partials | Cost for jumps of opening and breath | Smooth curves through a few keys, cost for jumps of the start time | 0 to 5 points for each dB |
| Faster start by other means | – | – | Overpressure at the start that falls to the chosen breath, a reed opening that changes during the note, a resonance of the mouth tuned to the note | – |

The parts can be used with each other, for other instruments driven by a flow or a bow, with digital waveguides, finite differences or modes, in hardware or software.

## Limits

- Five keys start later with the hard tongue: tenor 45 (45 to 64 ms) and 47 (32 to 40), E♭ clarinet 88, 89 and 91 (by 5 to 10 ms). With breath alone 18 keys are later, by up to 34 ms (contrabass clarinet 53), and with the soft tongue 7. The choice looks at the time with the hard tongue only.
- In the check, 23 keys have more wrong notes with breath alone and 4 each with the soft and the hard tongue. The largest increases are contrabass clarinet 58 (0 to 13 of 96), baritone 43 (0 to 10), soprano 72 (0 to 7) and tenor 45 (15 to 22), all with breath alone. E♭ clarinet 80 still fails in 40 of 96 notes with breath alone.
- Ten saxophone keys still need more than 45 ms: alto 52, 53, 60 and 80, tenor 45, baritone 36, 37, 45, 51 and 52. Middle C of the alto saxophone did not change at all (45.8 ms).
- Slurs became worse on four instruments, most on the E♭ clarinet. They were not part of the choice.
- The time says nothing about how natural a start sounds.

## Sources

The model, its literature and the source of the partials are in [I-093](../I-093/#sources), the stroke of the tongue in [I-099](../I-099/#sources). The shortest path over the keys is the standard method of dynamic programming. No new literature or patent search was made for this study.

## Reproduce

```sh
git worktree add --detach OLD b388510
for tree in OLD .; do (cd $tree/shared/keisan-wind && cargo build --release --locked); done
p=shared/keisan-wind/target/release/keisan-wind
python3 docs/disclosure/I-101/choose.py check shared/keisan-wind/src/skills.rs     # the table follows from candidates.csv
python3 docs/disclosure/I-101/measure.py OLD/$p $p CACHE                          # roughly 20 minutes on four cores
python3 docs/disclosure/I-101/measure.py pieces OLD/$p $p PIECES
python3 docs/disclosure/I-101/figures.py charts docs/disclosure/I-101/figures
python3 docs/disclosure/I-101/figures.py spectrograms PIECES docs/disclosure/I-101/spectrograms
(cd shared/keisan-wind && cargo test --release --locked)
```

`CACHE` is an empty folder. The grid comes from a worktree of `b388510` with `search.patch`: `keisan-wind alto-saxophone route --like EX/alto-saxophone.txt > GRID.txt`, then `join.py`. `EX` is made from `measured.csv` of I-093 as described there. The program that measured the candidates is not included; `candidates.csv` holds its output. Each wrong-note count in it can be repeated with `keisan-wind NAME hear 24 LOW HIGH FIRST TOUCH`.

To undo this study, revert its commits. No released instrument uses this program.

Code: Apache-2.0. No recordings, samples or trained models are used to make the sound.

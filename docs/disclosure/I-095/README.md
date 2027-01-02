# The first listening: one person, 58 instruments, two versions each

**HLJOMR · Defensive publication I-095 · 2 January 2027 JST**

[日本語](README.ja.md) · [Answers](answers.csv) · [Scoring program](score.py) · [Project guide](../../../README.md) · [Manifest](../I-095.sha256) · [How to check the evidence](../README.md)

[I-090](../I-090/), [I-091](../I-091/) and [I-094](../I-094/) state, before anyone listened, which version of each instrument a listener should prefer. One person has now listened to 58 instruments in 59 pairs without being told which version was which. **The measurements did not predict the choices better than their stated confidence, and the newer models did not win clearly.** A second round of ten comparisons, which changed one thing at a time, points to a hammer that was too hard and drum beaters that were too soft. No sound or setting changes with this record.

## Result

| Group | Later model | Earlier model | No difference | No answer | Prediction right | Expected right |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Piano, two pieces | 1 | 1 | 0 | 0 | 1 of 2 | 1.2 |
| Plucked and bowed, 20 | 6 | 1 | 3 | 10 | 5 of 7 | 4.5 |
| Struck, 33 | 9 | 8 | 2 | 14 | 11 of 17 | 10.4 |
| Magnet and clavichord, 4 | 0 | 2 | 0 | 2 | 0 of 2 | 1.4 |
| **All, 59 pairs** | **16** | **12** | **5** | **26** | **17 of 28** | **17.6** |

Among the 28 pairs with a choice, 16 or more for the later model would happen by chance with probability 0.29. This is no evidence that the later models are better as a whole. The Brier score is 0.242, and always saying 0.5 would give 0.250. The probabilities were honest on average, but they carried almost no information about which instrument would win.

The strongest group is the plucked one: 4 of 4 choices went to the later model. The weakest is the electric guitar and bass: both lost, although the automatic classifier put both later versions first ([I-094](../I-094/)). That is a direct case of the classifier and a person disagreeing.

## What the listener heard

These remarks are short translations. They are the most useful part, because each names a fault to look for.

| Instrument | Remark | Was it visible in our measurements? |
| --- | --- | --- |
| Piano | The later version sounds electronic, more so in the slow piece | No. Decay, level and partials were all closer to published values |
| Harpsichord | Both sound like a guitar | No |
| Banjo | Too little metal | No |
| Lute, bouzouki | Far from the instrument; electronic | No |
| Taiko, tam-tam | No power | Not clear: drums were played back more quietly, see below |
| Kick drum | Sounds like a traditional drum | No |
| Snare, concert bass drum | Something is odd; the earlier version was chosen | No |
| Electric bass | The later version sounds played with a pick | No |

## How it was done

1. Each pair played the same notes through the default room of each program. The passages are those of [I-077](../I-077/), and two short pieces for the piano.
2. Integrated loudness (ITU-R BS.1770, measured with ffmpeg) was made equal within a pair. The target was −18 LUFS, lowered where a peak would have passed −1.5 dBTP.
3. A random draw decided for each pair which version was called A.
4. The listener could switch at the same position in the music, repeat freely, choose A, B or no difference, and leave a remark. A remark without a choice counts as no answer.
5. `python3 docs/disclosure/I-095/score.py` prints the table from [answers.csv](answers.csv).

## Second round: changing one thing at a time

After the first round we looked for causes, made ten new comparisons and asked the same listener. Each used the method above, with a new draw for the letters. The candidates are in [round2.csv](round2.csv), with every changed value.

| Question | Candidates | Answer |
| --- | --- | --- |
| Which piano is closest to a real one? | Six settings of the piano | The one with the softer hammer felt: `hard` 2.5 instead of 8 |
| Does the strong synthetic room cause the electronic sound? | Room at 1 and at 0.25: classical guitar, violin, harpsichord, banjo | No sign of it: violin better with the full room, guitar no difference, two without an answer. The dry piano was not chosen either |
| Do harder beaters, struck nearer the edge, give drums their power back? | I-077 against a changed I-091: kick, snare, taiko, tam-tam, concert bass drum | Yes for the four that were answered. The fifth had no answer |

Two things follow for this listener. First, the piano of [I-089](../I-089/) had been given a hard hammer so that its high partials at C4 would match a published figure, and that made it sound worse. Second, our guess about the room was wrong. In the first round the snare drum of I-091 lost against I-077. With the changes it wins. For the kick drum the remark was “close but not there”.

Six settings of one piano, one answer: chance alone gives each setting 1 in 6. Four of four drums has a probability of 0.06 by chance. These are leads, not proof. The changed values are not yet in the source code.

## Third round: wind instruments

The draft of [I-093](../I-093/) was compared with I-077 in the same way. The listener answered for ten of 17 instruments and left out the piano and guitar settings of the same round. The answers are in [round3.csv](round3.csv).

| Later model | Earlier model | No difference | No choice |
| --- | --- | --- | --- |
| Clarinet, flute, shakuhachi, pipe organ | Oboe, melodica, reed organ | Accordion | Alto saxophone, tenor saxophone |

The predictions of I-093 were right for 3 of the 7 choices, and 4.1 were expected from their confidence. They were based on the classifier. It had preferred the earlier clarinet, flute and pipe organ, and the listener chose the later ones. The page was made nine minutes before the predictions were stored in the version history, and we wrote them without having seen an answer.

The remark about the saxophones is the most useful one: “there is no breath in it”. The tenor saxophone of I-093 was heard as a string instrument. All ten instruments were changed after this round. The fingering and blowing of every wind instrument were learned again, and some dimensions were searched again. The answers therefore do not describe the final I-093. Playing the same passage with both, scaled to equal energy, bands of about one octave differ by up to 6 dB for the shakuhachi and 4 dB for the clarinet.

## Fourth round: familiar tunes

The listener said that the passages were hard to follow. We replaced them with public-domain tunes that most people know, asked seven questions and received six answers. They are in [round4.csv](round4.csv).

| Question | Answer |
| --- | --- |
| Piano, “Für Elise”, four settings | The softer hammer with a shorter ring, with the remark that all four sound wrong on this tune |
| Classical guitar, “Greensleeves”, four settings | I-077, ahead of three new settings |
| Trumpet, “When the Saints Go Marching In” | The draft of I-093 |
| Trombone, “Amazing Grace” | I-077 |
| Horn, Largo of the “New World” Symphony | The draft of I-093 |
| Tuba, “Ode to Joy” | No choice: “like an electric bass” |

One of the three wind choices agreed with the predictions of I-093, which makes 4 of 10 for both rounds. A forecast made from the classifier score was no better than a coin here. The tune mattered: the piano was accepted on short passages and rejected on a piece that the listener knows. We take from this that a listening test needs familiar music, and that choosing the best of several settings does not show that any of them is good.

## Limits

- One listener, who runs this project and is not a player of most of these instruments. For 24 of the 59 pairs the listener said that the instrument was unfamiliar or that they could not tell. Without those, the count is 15 to 10.
- No recording of the real instrument was part of the test. Without one, a listener who does not know the instrument cannot answer.
- Each pair was heard in one round. We do not know how stable the answers are.
- Short drum sounds have high peaks, so those pairs were as low as −32 LUFS, against −18 for most others. This may explain part of “no power”.
- The passages are not idiomatic. The listener said so for the harp.
- We do not know the playback device.
- The answers could be revealed at any time on the same page. We do not know whether that happened before the end.
- The koto of [I-082](../I-082/) was not included.

## What another test could do

| Variation | Why |
| --- | --- |
| Ask only about instruments the listener knows, and find players for the rest | Removes most of the 26 pairs without an answer |
| Add a licensed recording of the real instrument as a third hidden sound | Shows the distance of both versions from the target |
| Choose a passage written for the instrument | Strumming, rolls and patterns carry much of its identity |
| Repeat each pair in a new order | Gives the consistency of the listener |
| Use the remarks as names for new measurements, then test whether these predict the next round | The gap found here is in what we measure |

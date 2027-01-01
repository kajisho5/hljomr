# How far can a sound be corrected without listening? A prediction made in advance

**HLJOMR · Defensive publication I-090 · 1 January 2027 JST**

[日本語](README.ja.md) · [Predictions](predictions.csv) · [Project overview](../../../README.md) · [Manifest](../I-090.sha256) · [Verify the evidence](../#verify-the-publication-history)

The contact models of [I-086](../I-086/) and [I-089](../I-089/) were written and corrected by an AI agent using measurements alone. Nobody has judged them by ear. Before anyone does, this record states which version of each instrument the measurements favour and how sure that judgement is. A later study can then count how often a listener agrees.

No instrument, sound or setting changes here. The record also covers a rewritten project overview.

## The question

A measurement can show that a piano note fades too soon or that a bow scratches. It cannot show that a tone is convincing. We want to know where that border lies: which corrections made from numbers does a listener also prefer, and which faults does a listener hear that no measurement reported?

## The predictions

[predictions.csv](predictions.csv) has 28 rows.

| Comparison | Pairs | What changed between the two |
| --- | --- | --- |
| The playable models of [I-076](../I-076/) and [I-077](../I-077/) against I-089 | 21 instruments | A different method: the contact is solved during playing |
| I-086 against I-089 | Piano and six bowed instruments | The same method with corrected values |

The 14 plucked instruments are left out of the second comparison. Their values hardly changed between I-086 and I-089, so we expect no audible difference.

Each row names the favoured version, a probability that the listener prefers it, and the reason. The probabilities are judgements of the agent, based on the listed measurements. They are not calculated by a formula. The classifier scores behind them are in [I-086](../I-086/scores.csv), and its bowed scores were measured with the I-086 versions, not with those of I-089.

If the probabilities are right on average, a listener should agree in about 18 or 19 of the 28 pairs. Guessing would give 14.

## How to test them

These steps are proposed and have not been carried out.

1. **Render** both versions of a pair from the same score, with the same room setting. Match their loudness to within 0.5 LU, so that the louder one does not win by being louder.
2. **Hide** which is which. Draw the order at random for each pair and store it in a file the listener does not see.
3. **Ask** two questions for each pair: which sounds more like the real instrument, and what is wrong with each. Allow “no difference”. Write down the answer before the order is revealed.
4. **Repeat** each pair once in another order, mixed with the others. This shows how stable one listener is. **Only the first answer to each pair is scored.** The second is reported separately, with the number of pairs in which it differs.
5. **Count** agreements among the $`n`$ pairs whose first answer named a version, and report how many were “no difference”. The chance level is then $`n/2`$, and the probabilities below must be calculated again for that $`n`$. For probabilities $`p_i`$ and outcomes $`o_i`$ (1 for agreement, 0 otherwise), also report the Brier score:

```math
B = \frac{1}{n}\sum_{i=1}^{n}\left(p_i - o_i\right)^2
```

   Always answering 0.5 gives 0.25. A lower value means the stated confidence carried information.
6. **Sort** the listener's remarks into faults that a measurement had already reported, faults that a new measurement could report, and faults for which we know no measurement.

With 28 pairs and one listener the result is weak evidence. With all 28 pairs answered and both answers equally likely, 19 or more agreements would still happen by chance in 4.4 % of cases and 20 or more in 1.8 %. Several listeners, including players of each instrument, would give a better answer.

| Alternative | Why it might be better |
| --- | --- |
| Compare with a recording of the real instrument as a third, hidden item | Shows how far both versions are from the goal. Needs recordings with permission |
| Ask for a rating from 0 to 100 instead of a choice | Measures the size of the difference |
| Let the agent see the answers for half of the instruments, then predict the rest | Tests whether it can learn what the listener hears |

## Project overview

[README.md](../../../README.md) is now a full English guide: quick start, the 100 instruments by family, the method behind each group, results, limits, repository map and citation. [README.ja.md](../../../README.ja.md) has the same content in Japanese. The Japanese piano notes that used to be there moved to [docs/PIANO-NOTES.ja.md](../../PIANO-NOTES.ja.md). Their sections are unchanged apart from adjusted links. The introduction was rewritten, and the sections on AI agents and the license stayed out because the overview covers them. The evidence tool now includes the new file.

The commands in the overview for listing, playing and rendering were run on Linux. The plugin build was not repeated. It follows the steps used in [I-080](../I-080/).

## Limits

- The same agent built the instruments, measured them and made the predictions. It may share a blind spot across all three.
- The pairs are not independent. Six bowed instruments share one program, so they can all be right or wrong together.
- The predictions say which version is better. They do not say that either sounds real.

To go back, restore the earlier overview under a new record number. The predictions stay as they are.

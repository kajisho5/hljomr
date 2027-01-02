# 41 wind instruments calculated from the bore and from what closes it

**HLJOMR · Defensive publication I-093 · 2 January 2027 (JST)**

[日本語](README.ja.md) · [Program](../../../shared/keisan-wind/) · [Every key](keys.csv) · [Each instrument](instruments.csv) · [Input impedance](tubes.csv) · [Classifier scores](scores.csv) · [Predictions](predictions.csv) · [Measured partials of real instruments](measured.csv) · [Manifest](../I-093.sha256) · [Verify the evidence](../#verify-the-publication-history)

**Prototype. Nobody had listened to it when this was written.** One person has since compared a draft of ten of these instruments with I-077: four of the seven choices went to the new model ([I-095](../I-095/)). [I-077](../I-077/) plays wind instruments from a repeated waveform with a fixed list of partials. Here the bore, holes and bell give the resonances of the air. A reed, the lips, a metal tongue or a jet of air lets the breath in, and the pressure of the tube acts back on it at every step. The partials are a result, not an input. The instruments on the website and in the plugins have not changed.

| Found during the work | Change | Before | This study |
| --- | --- | --- | --- |
| A free reed gained energy from nothing | The air that the moving tongue displaces also enters the tube, and is solved together with the flow | Output grew without limit (melodica) | Dies away when the breath stops, all 6 instruments |
| The way of blowing learned for a key was often on the edge, and a slightly different breath gave another note | A way of blowing counts only if it also works with 7 % more and 7 % less breath | Not checked | Checked for every key with six more notes, and two at twice the sample rate. Where nothing passes, the best way is kept |
| After a slur across registers the old resonance went on | A new register starts a new attack while the old one fades. Lips change without it | 137 of 584 slurs ended on a wrong note (clarinet) | 3 of 584 |
| Flutes hissed for ever after the key was released | The jet really stops. The lower limit on its speed is now used only where the speed divides | Constant noise | Silent |
| A reset left traces in the next note | Coefficients move by a weighted mean, which is exact at the end | Differences in the last digits | Identical |
| Some high brass keys got a tube without a resonance at their pitch | The length follows the resonance with the same number, and the bell shrinks when the whole tube is shorter than it | trumpet key 74: 0.379 m, nearest resonance 67 cents low | 1.113 m; every key except those of free reeds has its resonance, tested |
| A key struck again on an instrument with many voices was cut off at once | The old voice fades as after a release, and a voice taken away leaves a tail of 3 ms | 0.04 to 0.001 within two samples (pipe organ) | no cut, tested |
| Level and pitch of a note depended on the sample rate | The inside always runs near 96 kHz: two steps per sample at 44.1 and 48 kHz, one at 96 kHz | up to 4.7 dB between 48 and 96 kHz (accordion, lowest key) | within 3 dB, tested for all 41 |
| High free reeds did not start | The chamber and the cavity at the reed get smaller for high keys, so that their own resonances stay 25 % above the note | bandoneon above key 80 and reed organ above key 83: no note | every key of all six free reed instruments plays at all four strengths |
| Tones were far too bright, and the search did not see it | The energy above 4 and 8 kHz is measured with a filter and counts in the search. Before, only 24 partials were looked at, which ends at 1.6 kHz for a low note | pipe organ: −14 dB between 8 and 16 kHz, −72 dB in I-077 | −36 dB |
| The way of blowing was chosen for its tone even when notes failed | The number of strengths that give the right note comes first | oboe 79 of 136, sousaphone 105 of 140 | oboe 128 of 136, sousaphone 140 of 140 |
| A free reed kept sounding after the breath had stopped | The pressure that the displaced air makes within one step now also acts on the tongue. Before, only the flow felt it, and together they made energy | melodica key 53 at full strength: constant for 11 s | silent within 2.5 s, tested |
| Some double reed keys got a tube without a resonance at their pitch | If the register hole moves the resonance out of the window, the next one above is used | oboe key 83: 18 % away; oboe d'amore keys 76 to 79: 15 to 32 % | every key within 3 %, tested |
| One key that did not play handed its way of blowing to the next | The search goes on from the last key that played, and also looks around the starting values | contrabassoon 92 of 128 strengths right, cor anglais 95 of 120 | contrabassoon 118 of 128, cor anglais 116 of 120 |
| After a slur the output jumped, which is heard as a click | The resonances of the old and the new tube were blended by number, and high ones do not match by number. Now the next tube takes over the air and the movement of the mouth, settles unheard for 4 ms and is faded in over the old one | 757 of 4,412 slurs by 1 or 2 semitones had a step of more than twice the largest step of the held notes, at worst 190 times (soprano saxophone) | 18 of 4,412, all sousaphone, at worst 4.8 times |
| A pipe that did not speak was amplified until its noise was as loud as a note | The level of a key is at most eight times that of the neighbour | 2,150 times for the highest pipe of the organ, 430 times its neighbour | 15 times |
| A free reed was still faintly audible after the key was released | The hole closes with the key | bandoneon key 38 at full strength: 0.13 % of the loudest moment after 2.5 s | below 0.1 %, tested |
| The example for the search was our own older model | Partials measured from recordings of 15 real instruments are the example for 30 instruments | tuba at G2, ff: the partials between 600 and 1,200 Hz lay 21 dB below the whole, in a recording 6 dB. A listener called it "like an electric bass" ([I-095](../I-095/)) | 9 dB below the whole |
| A note could begin with a bang and then sink to a whisper | The search also rates how loud the loudest moment is against the held part | top two keys of bandoneon and reed organ: 16 to 20 dB louder at the start | less than 1 dB |
| Noise that rings in the tube counted as a note | The wave must repeat its own shape: correlation over about 8 ms above 0.9. The search also checks the pitch more slowly, 32 periods instead of a fixed 13 ms | 11 of 41 instruments had held notes that broke up in 3 or more of 15 tries; alto saxophone keys up to 59: 6 of 6 | 3 of 41: oboe (3 of 15), contrabassoon (5), reed organ (3). Alto saxophone: none |

Words used here: **Built** means that the code exists and its tests pass. **Run** means that we tried it and give the result. **Described** means that we did not build it.

## How it works

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/wind.dark.svg"><img src="figures/wind.light.svg" width="490" alt="Signal path of a wind instrument. Breath passes a reed, lips, metal tongue or edge. The flow depends on the pressure on both sides and enters the air in the tube, whose resonances follow from the bore and the holes. The tube pushes back on the reed. The sound leaves through open holes, bell or mouth hole and goes into the room. The player listens and corrects the pitch."></picture>

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`p,\ u`$ | pressure and volume flow at the mouthpiece | Pa, m³/s |
| $`p_m`$ | pressure of the breath | Pa |
| $`Z_c=\rho c/S`$ | resistance of an endless tube with the cross-section $`S`$ | Pa s/m³ |
| $`\omega_n,\ \sigma_n,\ a_n`$ | angular frequency, decay rate and size of resonance $`n`$ | 1/s, 1/s, – |
| $`x,\ v`$ | opening of the reed, lips or tongue, and its speed | m or relative |
| $`\omega_r,\ q`$ | natural frequency and damping of the reed | 1/s, – |
| $`h,\ W,\ U_j`$ | thickness of the jet, distance to the edge, speed of the jet | m, m, m/s |
| $`\rho,\ c`$ | density of air and speed of sound, 1.18 and 346 | kg/m³, m/s |
| $`\Delta`$ | time step, near 1/96 000 s | s |

## The tube

**S1. Pieces.** The bore is divided into short cylinders of length $`\ell`$ and radius $`a`$. Each one turns pressure and flow at its far end into those at its near end.

```math
\begin{pmatrix}p_1\\u_1\end{pmatrix}=\begin{pmatrix}\cosh\Gamma\ell & Z_c\sinh\Gamma\ell\\ Z_c^{-1}\sinh\Gamma\ell & \cosh\Gamma\ell\end{pmatrix}\begin{pmatrix}p_2\\u_2\end{pmatrix},\qquad
\Gamma = \frac{3\cdot10^{-5}\sqrt f}{a}+ i\,\frac{\omega}{c}\Big(1+\frac{1.65\cdot10^{-3}}{a\sqrt f}\Big)
```

The first term is the loss at the wall. The second slows low notes in narrow tubes.

**S2. Ends and holes.** An open end and an open side hole of radius $`b`$ and depth $`t`$ are loads that contain the moving air and the sound that leaves.

```math
Z_{\mathrm{end}} = Z_c\left(\frac{(ka)^2/4}{1+(ka)^2/4} + i\,\frac{0.6133\,ka}{1+0.37(ka)^2}\right),\qquad
Z_{\mathrm{hole}} = \frac{\rho c}{\pi b^2}\left(\frac{(kb)^2}{4}+0.004+ i k\,(t+1.4\,b)\right)
```

The holes follow each other in semitones. Their radius comes from the frequency $`f_c`$ above which a row of open holes lets sound pass:

```math
f_c \approx 0.11\,c\;\frac{b}{a}\,\frac{1}{\sqrt{s\,(t+1.4\,b)}},\qquad s=\text{distance between holes}
```

**S3. Length.** For each key, the length is searched until the wanted resonance has the pitch of the key: the 1st, 2nd or 3rd for clarinets, which overblow at the twelfth, the 1st to 4th for conical and open tubes, and the 2nd to 16th for brass. The number of the resonance is counted from the turning angle of the reflection, so none is skipped. Higher registers get a small vent hole where the wanted resonance has no pressure.

**S4. Resonances.** The impedance is written as a sum with $`a_n\ge 0`$. A tube that can only lose energy on paper then also does so in the calculation.

```math
\frac{Z(\omega)}{Z_c}\approx\sum_n a_n\left(\frac{1}{\sigma_n+i(\omega-\omega_n)}+\frac{1}{\sigma_n+i(\omega+\omega_n)}\right)
```

The sound outside is the sum of the flows out of all holes and the bell, taken as its rate of change. It is fitted to the same resonances by least squares. For flutes the flow out of the mouth hole is added with the opposite sign.

<img src="figures/tubes.en.png" width="760" alt="Input impedance of three tubes. Clarinet D3: peaks near 1, 3 and 5 times the key. Alto saxophone D flat 3: peaks near 1, 2 and 3 times the key. Trumpet B flat 3: the played note lies on the second peak, and the peaks reach about 1.5 kHz.">

**How to read it.** High peaks are pitches that the tube supports. The dashed line is the key. A clarinet has its next peaks at three and five times the pitch, a cone at two and three times. That is why the two families sound different although both use a single reed.

**S5. Step.** With $`s_n=-\sigma_n+i\omega_n`$ each resonance moves exactly, and the flow of the step changes the pressure at once by $`R\,u`$.

```math
q_n \leftarrow q_n e^{s_n\Delta} + \frac{e^{s_n\Delta}-1}{s_n}\,u,\qquad p = p_0 + R\,u,\quad R = \sum_n 2a_n\,\mathrm{Re}\,\frac{e^{s_n\Delta}-1}{s_n}
```

**S6. Flow.** The flow through a gap depends on the pressure difference, which depends on the flow. Both are solved together. With $`g=RA`$ and $`d=p_m-p_0`$:

```math
u = \frac{A}{2}\left(\sqrt{g^2+4|d|}-g\right)\mathrm{sgn}(d)
```

Here $`A`$ is the opening. Units are chosen so that $`A\sqrt{|d|}`$ is the flow without the tube.

## What closes the tube

**S7. Reed.** Clarinets, saxophones and double reeds. Pressure is counted in units of the pressure that closes the reed.

```math
\ddot x = \omega_r^2\big(1-(p_m-p)-x\big)-q\,\omega_r\dot x,\qquad
A = A_0\cdot\tfrac12\Big(x+\sqrt{x^2+\varepsilon^2}-\varepsilon\,(1-x)\Big)
```

The reed rolls onto a curved surface, so the gap does not close at once; $`\varepsilon`$ sets how softly. At $`x<0`$ it bounces with 30 % of its speed.

**S8. Lips.** Brass. The breath pushes the lips open and the tube pushes them back. Their own frequency follows the played note.

```math
\ddot x = \omega_l^2(x_0-x)-\frac{\omega_l}{Q}\dot x+\mu\,(p_m-p),\qquad A = w\,\max(x,0)\sqrt{2/\rho}
```

**S9. Brassy tone.** A strong wave in a long narrow tube steepens, because its crests travel faster. The delay on the way to the bell depends on the wave itself:

```math
y(t)=p^{+}\!\left(t-\frac Lc+\frac{\gamma+1}{2}\,\frac{L_e}{\rho c^3}\,y(t)\right)
```

Four repetitions solve it. $`L_e`$ is the length of a straight tube with the same effect, from 0.4 to 2 m. A first-order high pass then stands for the bell.

**S10. Free reed.** Accordion, bandoneon, harmonica, melodica, reed organ and sho. A metal tongue swings through its frame. The gap is narrow inside the frame and opens on both sides. Above the resonance of the small chamber or of the cavity at the reed a tongue does not start, so both shrink with the key: cavity $`\le 0.2\,c/f`$, chamber volume $`\le (c/2\pi\cdot1.25 f)^2/N`$, with $`N`$ the length of the inlet divided by its area. The air in the gap has mass $`m_a=\rho\,(t_r+2e)/A`$, so the flow needs time to change, and the moving tongue pushes $`S_r v`$ into the tube.

```math
m_a\dot u = p_r-p-\frac{\rho}{2A^2}\,u|u|,\qquad p = p_0+R\,(u-S_r v),\qquad
\ddot x=\omega_r^2(x_0-x)-\frac{\omega_r}{Q}\dot x-\frac{1.6}{\rho_s t_r}(p_r-p)
```

$`p_r`$ is the pressure in the small chamber before the reed, which fills from the bellows or the mouth. $`u`$ is the positive root of the quadratic equation for the end of the step. The first version left $`S_r v`$ and $`R`$ out of this equation. The tongue then took more energy from the air than the air lost.

**S11. Jet.** Flutes and pipe organ. The root of the jet follows the air in the mouth hole. The movement grows on the way to the edge and arrives later.

```math
\eta(t) = -\,g\,e^{0.38\,W/h}\;h\,\frac{v_{ac}(t-\tau)}{U_j},\qquad \tau=\frac{W}{0.4\,U_j},\qquad
Q_1 = b\,U_j\tanh\!\Big(\frac{\eta}{b}-y_0\Big),\quad b=0.4\,h
```

```math
p_{\mathrm{src}} = \frac{\rho\,\delta}{W}\,\frac{dQ_1}{dt}-\frac{\rho}{2}\,\frac{v_{ac}|v_{ac}|}{0.36},\qquad \delta=\frac4\pi\sqrt{2hW}
```

$`y_0`$ is the position of the edge beside the middle of the jet. Without it, the even partials almost vanish and a flute sounds like a stopped pipe.

**S12. Breath.** The pressure rises within 18 to 60 ms and carries a little filtered noise. Vibrato changes pitch and breath slowly. A detector of zero crossings hears the pitch, and the tube is then retuned by up to 60 cents, as a player does with the mouth.

## Learning to play each key

A tube with a reed can play several notes. Which one comes out depends on the breath and on the grip of the mouth. For every key the program tries 48 to 192 ways of blowing and keeps the best. A try consists of four strengths, six more notes with other noise and up to 7 % more or less breath, and two at twice the sample rate. The note must have the right pitch, must not contain a lower resonance, must be steady, must start within 0.4 s and must not start much louder than it goes on. The number of strengths for which this holds counts more than the tone. The search starts from the neighbouring key and prefers small changes. The result is four numbers per key in [`skills.rs`](../../../shared/keisan-wind/src/skills.rs): grip, breath, tuning and level. `measure.py examples`, `reference.py examples` and then `keisan-wind NAME learn 48 --like FILE` prints them again.

The sizes of reed, lips, tongue and jet were searched in the same way, with a few keys per instrument. The partials of our own I-077 model served as an example to come close to: partials 1 to 12 at four strengths, and the energy above 4 and 8 kHz, which costs points only if it is more than 6 dB above the example. Those examples were design values, and for some instruments they were wrong (see the table above).

For 30 of the 41 instruments the example now comes from recordings of real instruments. The Electronic Music Studios of the University of Iowa offer single notes of 15 wind instruments at pp, mf and ff for any use without restrictions. [`reference.py`](reference.py) finds each note, reads off partials 1 to 12 and the energy above 4 and 8 kHz, and writes them to [measured.csv](measured.csv): 1,661 notes. pp, mf and ff stand for strengths 0.2, 0.45 and 0.95, and 0.7 lies between mf and ff. Three neighbouring notes are averaged so that the quirk of one note is not copied. Fifteen relatives without a recording, such as the sousaphone, take the values at the same place in the range of a near instrument. The other 11 keep the I-077 example: hichiriki, recorder, shakuhachi, shinobue, pipe organ and all free reeds. **The recordings are a ruler. No recording is in the program or in this repository, and no sound is made from one.** The recordings were made in an anechoic room and show one player and one instrument each.

| Family | Instruments | Resonances | Values used |
| --- | --- | --- | --- |
| Cylinder with a single reed | clarinet, E♭, bass and contrabass clarinet | up to 40 | reed 1.0 to 10.1 kHz |
| Cone with a single reed | soprano, alto, tenor and baritone saxophone | up to 40 | reed 1.3 to 14.1 kHz |
| Double reed | oboe, oboe d'amore, English horn, bassoon, contrabassoon, hichiriki | up to 40 | reed 0.9 to 1.9 kHz |
| Jet | flute, piccolo, alto and bass flute, recorder, shakuhachi, shinobue, pipe organ | up to 40 | jet 0.4 to 3.2 mm thick |
| Lips | trumpet, cornet, flugelhorn, piccolo trumpet, alto, tenor and bass trombone, horn, Wagner tuba, baritone horn, euphonium, tuba, sousaphone | up to 32 | breath 0.6 to 10 kPa at the middle of the range |
| Free reed | accordion, bandoneon, harmonica, melodica, reed organ, sho | 8 | chamber 1 to 62 cm³ |

These values were found by the search and are not measurements of a real instrument. Some are far from one, for example a reed frequency of 10.1 kHz for the contrabass clarinet, higher than that of the small E♭ clarinet (3.1 kHz). They are the values with which this simplified model plays well.

## Results

Every key was played for one second at three strengths, without vibrato and room: 4,473 notes. 4,390 (98 %) lie within 20 cents of the key and 75 sound on another resonance. A note counts as such if it is more than 100 cents away, if only every second or third partial is there, or if it contains partials of a lower tone. In the search, which uses four strengths and also asks for a steady tone, 5,967 of 6,156 notes passed. 27 of the 41 instruments passed on every key. Of the 189 that failed, 97 belong to pipes of the organ. 332 of 20,248 slurs by 1 to 12 semitones (1.6 %) end more than 40 cents away.

From soft to loud, brass becomes 10 to 21 dB louder, the other instruments 3 to 11 dB. The organ does not depend on the strength of the key.

<img src="figures/harmonics.en.png" width="820" alt="Partials 1 to 12 of clarinet, flute, oboe, alto saxophone, trumpet and harmonica at three strengths. In the clarinet partials 1 and 3 are equally strong and partial 2 is 30 dB weaker. Only the harmonica changes much with strength.">

**How to read it.** Each group of bars is one partial, soft to loud from left to right. 0 dB is the strongest partial of that note. Bars that grow from light to dark show a tone that becomes brighter with strength.

<img src="figures/bright.en.png" width="760" alt="Centre of the spectrum of 41 instruments at three strengths, as listed in instruments.csv.">

**How to read it.** Each row is one instrument, averaged over its keys. The trombones and the bass clarinet become clearly brighter with strength, as real ones do. Clarinet, contrabass clarinet, bassoon and accordion become darker, which is a fault of the model. Flutes hardly change.

## Spectrograms

The I-077 passage, same notes and equal loudness. Left: I-077. Right: this study.

| Instrument | I-077 | This study |
| --- | --- | --- |
| Clarinet | <img src="spectrograms/clarinet-old.webp" width="380" alt="Clarinet, I-077."> | <img src="spectrograms/clarinet-new.webp" width="380" alt="Clarinet, this study: both show rows of partials up to 12 kHz; this study adds weak noise between them and a short change at each note."> |
| Flute | <img src="spectrograms/flute-old.webp" width="380" alt="Flute, I-077."> | <img src="spectrograms/flute-new.webp" width="380" alt="Flute, this study: partials up to 9 kHz that waver with the vibrato, above noise; I-077 has even noise and few partials."> |
| Oboe | <img src="spectrograms/oboe-old.webp" width="380" alt="Oboe, I-077."> | <img src="spectrograms/oboe-new.webp" width="380" alt="Oboe, this study: partials between 1 and 9 kHz whose strength changes from note to note, with some noise."> |
| Alto saxophone | <img src="spectrograms/alto-saxophone-old.webp" width="380" alt="Alto saxophone, I-077."> | <img src="spectrograms/alto-saxophone-new.webp" width="380" alt="Alto saxophone, this study: many close partials; the first and last notes reach 12 kHz, the others stop near 7 kHz."> |
| Trumpet | <img src="spectrograms/trumpet-old.webp" width="380" alt="Trumpet, I-077."> | <img src="spectrograms/trumpet-new.webp" width="380" alt="Trumpet, this study: similar in both; partials up to about 9 kHz."> |
| Horn | <img src="spectrograms/horn-old.webp" width="380" alt="Horn, I-077."> | <img src="spectrograms/horn-new.webp" width="380" alt="Horn, this study: partials up to 9 kHz in the louder notes, 3 to 4 kHz in I-077."> |
| Trombone | <img src="spectrograms/trombone-old.webp" width="380" alt="Trombone, I-077."> | <img src="spectrograms/trombone-new.webp" width="380" alt="Trombone, this study: the loud notes fill the range up to 12 kHz, soft beginnings stay low."> |
| Shakuhachi | <img src="spectrograms/shakuhachi-old.webp" width="380" alt="Shakuhachi, I-077."> | <img src="spectrograms/shakuhachi-new.webp" width="380" alt="Shakuhachi, this study: wavering partials with noise that differs from note to note; I-077 has even noise."> |
| Harmonica | <img src="spectrograms/harmonica-old.webp" width="380" alt="Harmonica, I-077."> | <img src="spectrograms/harmonica-new.webp" width="380" alt="Harmonica, this study: partials up to 9 kHz in both; less strength between 1 and 3 kHz than in I-077."> |
| Pipe organ | <img src="spectrograms/pipe-organ-old.webp" width="380" alt="Pipe organ, I-077."> | <img src="spectrograms/pipe-organ-new.webp" width="380" alt="Pipe organ, this study: noise and partials up to 12 kHz and two short bursts when chords change; I-077 ends near 3 kHz."> |

**How to read it.** Time runs to the right and pitch goes up. Brighter means louder. The new horn and trombone reach higher in loud notes. The new flute and shakuhachi have more partials above 3 kHz. The organ has much more noise above 3 kHz than I-077 and two bursts at chord changes.

## An automatic listener

<img src="figures/scores.en.png" width="760" alt="Classifier score of 41 instruments in I-077 and in this study. 23 rise and 18 fall. Largest gains: bass flute, recorder, piccolo. Largest losses: pipe organ, melodica, sho.">

**How to read it.** Each row is one instrument. Blue to the right of grey means that the classifier finds the instrument easier to recognise now.

The mean rises from 0.381 to 0.397, which is no clear difference. 23 instruments score higher and 18 lower. The own name comes first for 24 instruments (28 in I-077) and among the first three for 35. Pipe organ (0.77 to 0.04), melodica (0.80 to 0.14) and sho (0.63 to 0.16) lose most. The model is the [AST model](https://huggingface.co/MIT/ast-finetuned-audioset-10-10-0.4593) used in I-086. We looked at its scores while choosing values, so they are not independent evidence. It lists no oboe, bassoon, tuba, shakuhachi, sho or hichiriki, for which we used the class given in [scores.csv](scores.csv).

[predictions.csv](predictions.csv) states which version we expect a listener to prefer, for all 41, written before anyone listened. The test is described in [I-090](../I-090/).

## Other ways to do it

| Part | Built here | Run, not used | Described | Range |
| --- | --- | --- | --- | --- |
| Tube | Resonances from a matrix product | – | Travelling waves in delay lines with filters, grid of the bore, measured impedance, finite elements, 3-dimensional bends | 4 to 200 resonances |
| Fit | Sizes ≥ 0, iteration per resonance | – | Least squares with other limits, rational fit, balanced reduction | – |
| Holes | Row in semitones, radius from $`f_c`$ | – | Real hole positions, cross fingerings, half holes, keys and pads, closed holes as volumes, holes that open slowly | 0 to 30 holes |
| Change of key | The next tube takes over the air and is faded in; new attack between registers | Blending the resonances of both tubes by number (clicks), one continued sound between registers (old note stays) | Opening a hole during the calculation, moving slide | 1 to 100 ms |
| Flow and tube | Solved together, closed form | Flow from the pressure of the last step | Newton, table, wave variables, iteration over sub-steps | $`\Delta`$ 1/384 000 to 1/44 100 s |
| Reed | One mass, soft closing | Sharp closing | Beam or plate, two masses, contact law as in I-091, flow induced by the moving reed | – |
| Lips | One mass, opens outwards | – | Two masses, sideways movement, asymmetric lips, mute, hand in the bell, vocal tract | – |
| Steepening | One delay that depends on the wave | – | Equation of Burgers, steepening in every piece, shock limit | – |
| Free reed | One mode, air mass in the gap | No displaced flow (gains energy) | Several modes and torsion, pitch bending by the mouth, two reeds in one chamber | – |
| Jet | Delay, growth, tanh | Edge in the middle (even partials vanish) | Flow field, vortex model, jet angle, turbulent noise shaped by the speed | – |
| Playing | Table learned per key | Same way for all keys (wrong notes) | Learning while playing, learned model, input from a breath sensor or a score | – |

Any of these parts can be used with the others, in any number of instruments, on a processor, graphics chip or dedicated circuit, and with keys, breath sensors, a score or a program as input. Parameters may be set by hand, by a search or by a learned model.

## Limits

- One person has compared ten of these instruments, in a draft. A better number does not mean a better sound.
- Sizes are design or searched values. The partials of real instruments come from recordings by others. We measured no bore, reed or lip.
- Some high keys sound about an octave too low: soprano saxophone 86 and 87, alto saxophone 80, tenor saxophone 75, bassoon 72 to 74, oboe d'amore 82, 87 and 88. Others sound an octave or a twelfth too high: soprano saxophone 68 to 70, alto saxophone 62 to 64, several bassoon keys between 34 and 45, and the lowest key of the bass flute. The search does not notice a note made only of every second partial.
- Key 74 of the oboe is 200 cents sharp and 19 dB louder than its neighbours.
- On the organ 97 of 340 tries fail (85 pipes, 4 strengths). The highest pipes do not speak and only hiss at their pitch.
- Next keys can differ in level: up to 12 dB in the bass flute and 10 dB in the clarinet, apart from that key of the oboe.
- 84 of 424 slurs of the contrabassoon end on a wrong note.
- Flutes, clarinets and reeds change too little with strength, in level and in tone.
- There is no tongue stroke, flutter, growl, mute or key noise, and no mouth resonance of the player.
- Only one note at a time sounds on tubes with one player. Organ, free reeds and sho play chords.
- The program works near 96 kHz inside. We did not test for aliasing of very high notes.
- CPU: 3 to 25 %, median 5 %, of one core for the passages above, with other programs running.

## Sources

Recordings: L. Fritts, *Musical Instrument Samples*, Electronic Music Studios, University of Iowa, [theremin.music.uiowa.edu/MIS.html](https://theremin.music.uiowa.edu/MIS.html).

For the papers below, we checked that these records exist and match their titles. We did not open the full papers, so the equations above are our own derivation from general textbook physics and not quotations.

- M. E. McIntyre, R. T. Schumacher, J. Woodhouse, *On the oscillations of musical instruments*, J. Acoust. Soc. Am. 74, 1325–1345 (1983), [doi:10.1121/1.390157](https://doi.org/10.1121/1.390157)
- D. H. Keefe, *Acoustical wave propagation in cylindrical ducts*, J. Acoust. Soc. Am. 75, 58–62 (1984), [doi:10.1121/1.390300](https://doi.org/10.1121/1.390300)
- R. Caussé, J. Kergomard, X. Lurton, *Input impedance of brass musical instruments*, J. Acoust. Soc. Am. 75, 241–254 (1984), [doi:10.1121/1.390402](https://doi.org/10.1121/1.390402)
- F. Silva, Ph. Guillemain, J. Kergomard, B. Mallaroni, A. N. Norris, *Approximation formulae for the acoustic radiation impedance of a cylindrical pipe*, J. Sound Vib. 322, 255–263 (2009), [doi:10.1016/j.jsv.2008.11.008](https://doi.org/10.1016/j.jsv.2008.11.008)
- J.-P. Dalmont, J. Gilbert, S. Ollivier, *Nonlinear characteristics of single-reed instruments*, J. Acoust. Soc. Am. 114, 2253–2262 (2003), [doi:10.1121/1.1603235](https://doi.org/10.1121/1.1603235)
- S. Adachi, M. Sato, *Trumpet sound simulation using a two-dimensional lip vibration model*, J. Acoust. Soc. Am. 99, 1200–1209 (1996), [doi:10.1121/1.414601](https://doi.org/10.1121/1.414601)
- A. Hirschberg, J. Gilbert, R. Msallam, A. P. J. Wijnands, *Shock waves in trombones*, J. Acoust. Soc. Am. 99, 1754–1758 (1996), [doi:10.1121/1.414698](https://doi.org/10.1121/1.414698)
- D. Ricot, R. Caussé, N. Misdariis, *Aerodynamic excitation and sound production of blown-closed free reeds without acoustic coupling*, J. Acoust. Soc. Am. 117, 2279–2290 (2005), [doi:10.1121/1.1852546](https://doi.org/10.1121/1.1852546)
- M.-P. Verge, A. Hirschberg, R. Caussé, *Sound production in recorderlike instruments. II. A simulation model*, J. Acoust. Soc. Am. 101, 2925–2939 (1997), [doi:10.1121/1.419481](https://doi.org/10.1121/1.419481)
- R. Auvray, A. Ernoult, B. Fabre, P.-Y. Lagrée, *Time-domain simulation of flute-like instruments: Comparison of jet-drive and discrete-vortex models*, J. Acoust. Soc. Am. 136, 389–400 (2014), [doi:10.1121/1.4875716](https://doi.org/10.1121/1.4875716)

## Reproduce

```sh
(cd shared/keisan-wind && cargo test --release --locked && cargo build --release --locked)
(cd shared/keisan && cargo build --release --locked)
python3 docs/disclosure/I-093/measure.py                 # keys.csv, instruments.csv and tubes.csv
python3 docs/disclosure/I-093/measure.py pieces OUT       # both models, same notes
python3 docs/disclosure/I-093/measure.py examples EX0     # partials of I-077
python3 docs/disclosure/I-093/reference.py measure        # measured.csv, needs the network
python3 docs/disclosure/I-093/reference.py examples EX0 EX   # examples from measured.csv
shared/keisan-wind/target/release/keisan-wind clarinet learn 48 --like EX/clarinet.txt   # one row of skills.rs
python3 docs/disclosure/I-093/figures.py charts docs/disclosure/I-093/figures
python3 docs/disclosure/I-093/figures.py spectrograms OUT docs/disclosure/I-093/spectrograms
shared/keisan-wind/target/release/keisan-wind clarinet slurs   # slurs that end on a wrong note
```

The tests check the textbook ratios of closed and open cylinders and of a cone, the resonance fit, block length, full-strength notes on every key, silence after release, reset, free reeds without breath, pitch, slurs, steps in the sound at a slur, the level of silent pipes, the resonance of every key, two sample rates and repeated notes. To undo this study, revert its commit. No released instrument uses this program.

Code: Apache-2.0. No recordings, samples or trained models are used to make the sound. Recordings served only to measure the partials in measured.csv.

# Equations, pictures, working ranges and other ways to build the I-086 instruments

**HLJOMR · Defensive publication I-087 · 1 January 2027 JST**

[日本語](README.ja.md) · [Sweep program](sweep/src/main.rs) · [Bow map](bow_map.csv) · [Hammer sweep](hammer_sweep.csv) · [Spectrogram bands](bands.csv) · [Manifest](../I-087.sha256) · [Verify the evidence](../#verify-the-publication-history)

[I-086](../I-086/) published three programs that calculate a piano, 14 plucked instruments and 6 bowed instruments from the contact between a string and a hammer, a finger or a bow. Its text described them in words, and the equations were only in the code. This study adds what was missing:

- the equations, with a table of symbols
- diagrams of the three signal paths
- how far the main values can move before the contact stops working, from 2,218 new runs
- other ways to build each part, including ways we have not built
- the published work each method rests on
- spectrograms of all 24 pieces, before and after

The sound has not changed. I-086 remains an experiment, and nobody has chosen it by ear.

| Mark used below | Meaning |
| --- | --- |
| Built | It runs in I-086 |
| Run | We changed the value in this study and measured the result |
| Described | A way to do it that we have not built or tested |

## Symbols

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`f_1, f_n, \omega_n`$ | Fundamental, partial $`n`$, and $`2\pi f_n`$ | Hz, rad/s |
| $`L, T, \mu, d`$ | String length, tension, mass per length, diameter | m, N, kg/m, m |
| $`E, A, I`$ | Young's modulus, area and second moment of the core | Pa, m², m⁴ |
| $`B`$ | Inharmonicity | |
| $`Z=\sqrt{T\mu}`$ | Wave impedance of one string | kg/s |
| $`\Delta t`$ | Time step | s |
| $`\delta, K, p, \tau_f`$ | Felt compression, stiffness, exponent, loss time | m, N/mᵖ, –, s |
| $`m, M_s, \omega_s`$ | Hammer mass, mass and angular frequency of the shank mode | kg, kg, rad/s |
| $`q_n`$ | Displacement of string mode $`n`$ | m |
| $`\phi_m(x)`$ | Body mode $`m`$ at bridge position $`x`$, scaled by mass | $`\mathrm{kg}^{-1/2}`$ |
| $`\bar Y, \Delta f`$ | Average mobility of the body, mean spacing of its modes | s/kg, Hz |
| $`v_b, N, \beta`$ | Bow speed, bow force, distance from the bridge divided by $`L`$ | m/s, N, – |
| $`u`$ | Rosin warmth, expressed as a speed | m/s |

## Piano

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/piano.dark.svg"><img src="figures/piano.light.svg" width="480" alt="Signal path of the piano. The key sets the speed of the hammer, which strikes the string. The string drives the bridge, soundboard and room. Side branches go to the key bed, damper, other strings, lid and rim."></picture>

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/hammer.dark.svg"><img src="figures/hammer.light.svg" width="480" alt="Hammer and string at the blow. The felt is crushed, the wooden shank is still bent, the leather roller passes the push, and the string does not curve next to the metal."></picture>

The code is in [hammer.rs](../../../instruments/piano/keisan-grand-strike/engine/src/hammer.rs), [design.rs](../../../instruments/piano/keisan-grand-strike/engine/src/design.rs), [keys.rs](../../../instruments/piano/keisan-grand-strike/engine/src/keys.rs) and [grand.rs](../../../instruments/piano/keisan-grand-strike/engine/src/grand.rs).

**P1. Partials of a stiff string.**

```math
f_n = n f_1 \sqrt{\frac{1+Bn^2}{1+B}}
```

**P2. How strongly the hammer drives each partial.** The string cannot curve within a length $`\varepsilon`$ of its ends. Here $`\alpha`$ is the striking point and $`w`$ the width of the hammer.

```math
\varepsilon = \sqrt{\frac{EI}{T}}, \qquad \lambda_n = \frac{n\pi\varepsilon}{L}, \qquad
g_n = \frac{\sin n\pi\alpha - \lambda_n\left(\cos n\pi\alpha - e^{-\alpha L/\varepsilon}\right)}{\sqrt{1+\lambda_n^2}} \cdot \frac{\sin(n\pi w/2L)}{n\pi w/2L}
```

**P3. Felt force with loss.** The force at step $`i`$ grows with the compression and with the speed at which it is compressed. In I-086 $`\tau_f = 40`$ µs and the step is 1/384000 s.

```math
F_i = \max\left(0,\; K\left[\delta_i^{\,p} + \frac{\tau_f}{\Delta t}\left(\delta_i^{\,p} - \delta_{i-1}^{\,p}\right)\right]\right)
```

**P4. Balance within one step.** First the hammer, shank and string each move one step as if no force acted. That gives the overlap $`\delta_\mathrm{free}`$. The force then pushes them apart within the same step. $`C`$ is the distance they give way per newton, and $`N_s`$ is the number of strings.

```math
\delta_i + C\,F_i(\delta_i) = \delta_\mathrm{free}, \qquad
C = \Delta t^2\left(\frac{1}{m} + \frac{1}{M_s} + \frac{4f_1}{N_s Z}\sum_n g_n^2\right)
```

Four Newton iterations solve it. The overlap includes the vibration left from earlier blows, so the hammer lands on a moving string.

**P5. Shank that is still bent at the blow.** The key pushes the hammer over 45 mm to reach speed $`v`$ and stops pushing 2 mm before the string. The leather of the roller softens the release over a time $`\tau_r`$.

```math
P = \frac{1.6\,m v^2}{2 \cdot 0.045}, \qquad
\tau_r = \frac{1}{v}\left(\frac{P}{3\times10^6}\right)^{1/1.6}, \qquad
s_0 = \frac{-P}{M_s\omega_s^2\sqrt{1+(\omega_s\tau_r)^2}}
```

The bend $`s`$ starts at $`s_0`$ and rings at $`\omega_s/2\pi`$ = 430 to 534 Hz with a decay rate of 70 1/s.

**P6. Pitch and tension.** $`A_n`$ is the present amplitude of partial $`n`$. The vibration stretches the core and raises every partial. The shift is limited to 0.4%, about 7 cents.

```math
\bar\epsilon = \sum_n \frac{1}{8}\left(\frac{n\pi A_n}{L}\right)^2, \qquad
\frac{\Delta\omega}{\omega} = \frac{EA}{2T}\,\bar\epsilon
```

Below about D4, the square of the string force, less its mean, also drives four longitudinal modes. They lie near $`1, 2, 3`$ and $`4`$ times the longitudinal fundamental of the string.

**P7. Two or three strings on one bridge.** $`d_j`$ is the complex rate of string $`j`$ on its own and $`Y_b`$ the pull of the bridge. The roots $`s_j`$ give the shared motion, including the beat and the slow second decay.

```math
\prod_j (s-d_j) + Y_b \sum_j \prod_{k\ne j}(s-d_k) = 0
```

**P8. Damper.** The felt sinks towards $`h=1`$ in 11 to 28 ms. Its grip grows with the square of the depth. $`x_d`$ is where it touches, and $`G`$ runs from 13 1/s in the bass to 70 1/s in the treble.

```math
\sigma_n = G\left(0.25 + 1.5\sin^2 n\pi x_d\right)\left(1 + \frac{f_n}{2\,\mathrm{kHz}}\right)h^2
```

**P9. Soundboard, lid and rim.** Each is a set of modes with random spacing around a fixed density: 0.05 per Hz for the board, 0.06 for the lid and 0.04 for the rim and key slip. Their responses are added in advance into one impulse response for each of five places on the bridge. Five delayed copies stand for the underside of the lid.

### What the hammer does when the values change

<img src="figures/hammer-force.en.png" width="800" alt="Line chart of force in newtons against time in milliseconds at middle C. Hard blow: peak 59 N, contact 2.0 ms. Medium: 21 N, 2.2 ms. Soft: 8 N, 2.5 ms.">

**How to read it.** The line shows how hard the hammer pushes the string at each moment. Its height is the force and its length is the time in contact. Dots mark the peaks.

<img src="figures/hammer-sweep.en.png" width="800" alt="Dot chart of peak force and contact time when one value changes. Hammer mass has the widest range, then shank flexibility, felt stiffness and felt loss.">

**How to read it.** Each row changes one value and keeps the rest. Each dot is one run. A wide row means that the value matters. The dashed line is the setting in I-086.

We changed one value at a time, with the string at rest, at three keys and three speeds. This table is for middle C at 2 m/s.

| Value | Factor | Contact | Peak force |
| --- | --- | --- | --- |
| As published | 1 | 2.20 ms | 21.3 N |
| Felt stiffness | 0.25 to 4 | 2.40 to 2.07 ms | 19.7 to 22.9 N |
| Felt loss | 0 to 4 | 2.19 to 2.13 ms | 22.9 to 20.2 N |
| Shank compliance | 0 (rigid) to 4 | 1.94 to 2.51 ms | 24.0 to 16.3 N |
| Hammer mass | 0.5 to 2 | 1.85 to 2.76 ms | 13.6 to 33.0 N |

Contact is the time during which the force exceeds 2% of its peak. Shank compliance divides the effective mass of the bending mode and leaves its frequency alone. The hammer left the string in all 180 runs, with contact times from 0.46 to 5.12 ms. The shank changes the peak force more than a sixteenfold change in felt stiffness does. 

**Correction to I-086.** It listed contact times of 2.65, 2.31 and 2.12 ms for middle C at 0.8, 2 and 5 m/s, and 3.56 and 1.25 ms for the lowest and highest keys at 2 m/s. Its published code does not give those numbers. Its own test, timed at 48 kHz, prints 2.48, 2.19 and 2.04 ms, and 3.15 and 1.23 ms. We have not found which settings produced the older values. Use the values here instead.

### Other ways to build the piano

| Part | Built | Run | Described |
| --- | --- | --- | --- |
| Felt | Power law with loss, P3 | Stiffness ×0.25 to 4, loss ×0 to 4 | Force from a history integral with one or more relaxation times. Separate curves for pressing and release. A table measured on a real hammer. Layers of different stiffness. Felt that stays compressed for a while, so a fast repeat meets a harder hammer |
| Solving the contact | Four Newton steps at 384 kHz | – | Bisection or a fixed-point loop. A table of solved forces. An energy-conserving scheme. Steps of 96 to 768 kHz, or a finer step only during contact |
| Shank | One bending mode, bent at the start | Compliance ×0 to 4 | Two or more modes. A beam divided into elements. Hammer head rotation, so it also rubs along the string. Shank torsion for a hammer struck off centre |
| Roller and key | Leather softens the release, P5 | – | A spring and damper for the leather, solved with the key, jack and lever as moving masses. Let-off distance set for each key. Roller wear as a flat spot |
| String | Modes in one plane, plus one slow plane | – | Finite differences, finite elements or a digital waveguide. Two full planes that exchange energy. Tension solved within the step |
| String ends | Stiff-string end shape, P2 | – | Clamped or partly elastic ends. Agraffe and bridge pins as contacts that can buzz |
| Duplex lengths | Seven modes with fixed extra loss | – | Lengths taken from a real scale, coupled both ways at the bridge. Friction at the metal that depends on amplitude |
| Damper | Grip from depth, P8 | – | Felt as a one-sided contact along a line, which can bounce and hiss. Different felt shapes for bass and treble |
| Board and case | Statistical modes, added in advance | – | Measured mobility. A finite-element plate with ribs. Modes updated while playing so the string and board exchange energy both ways. Separate outputs for lid, rim and key bed |

The same hammer works for an upright piano, a fortepiano, a clavichord tangent that stays on the string, a cimbalom, a dulcimer, or a struck bar or plate. The struck object only needs modes and a weight $`g_n`$.

## Plucked strings

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/pluck.dark.svg"><img src="figures/pluck.light.svg" width="480" alt="A finger pulls a string and lets go. The string may graze a surface near one end and buzz. It drives the body, and the body moves the other strings."></picture>

The code is in [string.rs](../../../shared/keisan-pluck/src/string.rs), [body.rs](../../../shared/keisan-pluck/src/body.rs), [engine.rs](../../../shared/keisan-pluck/src/engine.rs) and [makes.rs](../../../shared/keisan-pluck/src/makes.rs).

**S1. Each mode is a rotation.** $`p_n`$ is the velocity divided by $`\omega_n`$. A force $`F`$ at $`x`$, spread over a width $`w`$, enters as follows.

```math
\begin{pmatrix} q_n \\ p_n \end{pmatrix} \leftarrow e^{-\sigma_n\Delta t}
\begin{pmatrix} \cos\omega_n\Delta t & \sin\omega_n\Delta t \\ -\sin\omega_n\Delta t & \cos\omega_n\Delta t \end{pmatrix}
\begin{pmatrix} q_n \\ p_n + b_n F \end{pmatrix}, \qquad
b_n = \frac{2\Delta t}{\mu L\omega_n}\sin\frac{n\pi x}{L}\,\frac{\sin(n\pi w/2L)}{n\pi w/2L}
```

**S2. Pull and release.** The force rises smoothly to $`F_0`$ over 6 to 12 ms, then falls over the release time $`t_r`$.

```math
F(t) = \frac{F_0}{2}\left(1 + \cos\frac{\pi t}{t_r}\right), \qquad 0 \le t < t_r
```

**S3. Loss of each partial.** The terms are air, string material and the body at that bridge position. $`\rho`$ is the density of the string, $`\rho_a`$ and $`\nu`$ the density and kinematic viscosity of air.

```math
\sigma_n = \pi f_n\frac{\rho_a}{\rho}\,\frac{2\sqrt2\,M+1}{M^2}
+ \pi f_n\left(\eta_0 + \eta_1\frac{f_n}{1\,\mathrm{kHz}} + \eta_2 B n^2\right)
+ \frac{T}{L}\,\mathrm{Re}\,Y(x,\omega_n), \qquad M = \frac d4\sqrt{\frac{\omega_n}{\nu}}
```

**S4. Body.** The lowest modes come from a list. Above them the modes follow from the average mobility of the plate or skin, so one number sets how strongly a wooden or skin body takes energy. The mass of the bridge foot lowers $`\phi_m`$ at high frequencies.

```math
\mathrm{Re}\,Y(x,\omega) = \sum_m \phi_m^2(x)\,\frac{2\sigma_m\omega^2}{(\omega_m^2-\omega^2)^2 + (2\sigma_m\omega)^2}, \qquad
\phi_m(x) = \sqrt{4\,\Delta f\,\bar Y}\;\sqrt2\cos(\kappa_m x + \theta_m)
```

<img src="figures/body.en.png" width="800" alt="Mobility of a banjo and a classical guitar body against frequency, both on logarithmic axes. Between 200 Hz and 3 kHz the banjo is higher on average. Below 200 Hz the guitar is higher.">

**How to read it.** A high point means that the body moves easily at that pitch, so it takes energy from the string quickly. The note is then loud and short. Between 200 Hz and 3 kHz the geometric mean is 0.015 for the banjo and 0.0055 for the guitar. Below 200 Hz the guitar moves more easily. These are $`\mathrm{Re}\,Y`$ from S4, calculated by the I-086 program below the fourth string. The data are in [body_mobility.csv](body_mobility.csv).

**S5. Buzz.** A surface lies at distance $`g`$ below the string at $`x_b`$. It pushes only while the string is pressed into it. The stiffness $`k`$ is limited by what the string can give way in one sample, so the contact cannot overshoot.

```math
F_b = k\,\max\left(0,\,-g-\sum_n q_n\sin\frac{n\pi x_b}{L}\right), \qquad
k = \min\left(15\,000\ \mathrm{N/m},\; \frac{0.5}{\sum_n c_n}\right), \qquad
c_n = \frac{2\Delta t}{\mu L\omega_n}\sin^2\!\frac{n\pi x_b}{L}\,\sin\omega_n\Delta t
```

**S6. Tension.** The added tension is smoothed over 6 ms and raises the pitch.

```math
T' = \frac{EA}{4}\sum_n\left(\frac{n\pi q_n}{L}\right)^2, \qquad \frac{\Delta\omega}{\omega} = \frac{T'}{2T}
```

### What the pluck does when the values change

<img src="figures/pluck-release.en.png" width="800" alt="Line chart of the share of sound above 2 kHz against release time. It is level up to 0.2 ms, then falls by about 40 dB at 2 ms.">

**How to read it.** To the left the finger lets go suddenly, and to the right slowly. Lower means fewer high partials and a darker tone. The dashed lines are the release times of the I-086 classical guitar.

These runs use the open G string of the classical guitar on a rigid bridge, plucked with 2 N at 0.154 of its length. At the sample rate of 48 kHz, 0.02 ms is a single step, so that column means an immediate release.

| Release time | 0.02 ms | 0.20 ms | 0.50 ms | 0.80 ms | 2.00 ms |
| --- | --- | --- | --- | --- | --- |
| Power above 2 kHz | −37.4 dB | −39.4 dB | −50.6 dB | −62.1 dB | −79.1 dB |

A release shorter than 0.2 ms changes little here, because by S2 it weakens 2 kHz by only about 1 dB. A release of 0.5 ms weakens it by about 10 dB, so above that the release decides the tone. The 3 mm width of the finger hardly matters below 8 kHz. [pluck_release.csv](pluck_release.csv) has five plucking points.

We also looked for growth in the buzz. In all 63 runs the sound was falling: the bridge force 0.9 s after the pluck was at most 14% of its value at 0.1 s. The runs cover sample rates from 16 to 192 kHz, gaps from 4 µm to 0.3 mm and plucks from 0.5 to 10 N. [buzz_stability.csv](buzz_stability.csv) lists them.

### Other ways to build the plucked strings

| Part | Built | Run | Described |
| --- | --- | --- | --- |
| Pluck | A force with a timed release, S2 | 0.02 to 2 ms, points at 0.05 to 0.5 of the length | A fingertip or plectrum as a mass and spring that sticks and slips. A nail after the flesh, as two releases. A quill that bends and returns past the string. A measured force curve |
| String | Modes in two directions | – | Waveguide, finite differences, or both directions coupled by tension |
| Body | Listed low modes and average mobility | – | Measured mobility at each string. Finite elements. Two-way coupling solved within the step. Air modes of the sound hole with their own output |
| Buzz | One contact point | Gap 4 µm to 0.3 mm, rate 16 to 192 kHz | A curved bridge with several contact points. An energy-conserving contact. A surface that wears or is filed for each note. A thread under the string that moves the contact point |
| Evenness | 70% of the deviation removed | – | Another share, a curve for each string, or a correction that follows the force of the player |
| Sympathy | Open strings driven by the bridge, one way | – | Strings that also drive the plucked string. Extra strings tuned by the player |

The same parts suit a koto, guzheng, kora, charango, dulcimer, pipa, tanpura or bass guitar. A plucked tongue such as a kalimba needs the modes of a bar in S1.

## Bowed strings

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/bow.dark.svg"><img src="figures/bow.light.svg" width="480" alt="A bow grips and releases a string, which sways and twists. The ear corrects the finger by pitch and eases the bow if it is too heavy."></picture>

The code is in [string.rs](../../../shared/keisan-bow/src/string.rs), [engine.rs](../../../shared/keisan-bow/src/engine.rs) and [makes.rs](../../../shared/keisan-bow/src/makes.rs).

**B1. Force under the bow.** Waves $`a`$ and $`c`$ arrive from the bridge and the finger, $`w_1`$ and $`w_2`$ are the arriving twisting waves. The force that would hold the string to the bow is limited by friction.

```math
v_0 = v_b - (a+c) - (w_1+w_2), \qquad
Y_s = \frac{1}{2Z} + \frac{0.16}{Z}, \qquad
F = \mathrm{clip}\left(\frac{v_0}{Y_s},\, -\mu_f(u)N,\, \mu_f(u)N\right)
```

Then $`a + F/2Z`$ travels to the finger and $`c + F/2Z`$ to the bridge. The bridge takes the force $`Z(v_\mathrm{in} - v_\mathrm{out})`$ and returns its own velocity. Twisting waves travel 5.2 times faster and lose 7% at each end, and more at high frequencies.

**B2. Rosin.** Friction depends on warmth. Sliding at speed $`|v|`$ warms it, sticking cools it, and both happen faster for high notes.

```math
\mu_f(u) = 0.35 + 0.45\,e^{-u/0.1} + 0.40\,e^{-u/0.01}
```

```math
\dot u = 2\pi f_c\max\left(1,\frac{f}{f_p}\right)\left(|v|-u\right), \qquad
f_c = \begin{cases} 2600\ \mathrm{Hz} & |v| > u \\ 1100\ \mathrm{Hz} & |v| \le u \end{cases}
```

$`f_p`$ is 200 to 480 Hz, depending on the instrument. A slow random factor makes the grip uneven by up to about 30%, as the hair is not perfectly even.

**B3. Force chosen by the player.** The limit is the force at which the string can no longer let go. The program plays at a share $`\ell`$ of it. A new stroke bites harder at first, by up to 35%, and the extra force fades with a time constant of 50 ms. Here $`t`$ is the time since the stroke began.

```math
N = \ell\left(1 + 0.35\,e^{-t/50\,\mathrm{ms}}\right)N_\mathrm{max}, \qquad N_\mathrm{max} = \frac{2Zv_b}{0.8\,\beta}
```

**B4. The ear.** The time between two catches of the string gives the pitch $`f_h`$ that is really sounding. A time more than 7% away from the wanted period is ignored. The finger moves by $`c`$ cents until it matches the wanted pitch $`f^*`$.

```math
\dot c = \frac{1}{0.15\,\mathrm{s}}\,\mathrm{clip}\left(1200\log_2\frac{f^*}{f_h},\,-40,\,40\right), \qquad -15 \le c \le 80
```

**B5. The hand.** When catches repeatedly come more than 7% late, the bow is too heavy. The force is then reduced at a rate of 6 per second, down to 45%, and recovers at 0.25 per second. A catch that comes too early changes nothing. The hand starts to act 60 ms after the note begins.

### Where one slip per period is possible

<img src="figures/bow-motion.en.png" width="800" alt="Two line charts of sliding speed in metres per second against time in milliseconds on violin D4. At 0.4 of the force limit one large slip appears every 3.4 ms. At 0.12 a smaller slip appears between the large ones.">

**How to read it.** At zero the bow holds the string and carries it along. Each hump is a slip. A normal tone slips once per period, which is 3.4 ms for D4. With a light bow a second, smaller slip appears between the large ones.

 We bowed three open strings on a rigid bridge, with steady speed and force, and without the ear, the hand or the vibrato. Each point is one of 1,920 runs.

<img src="figures/bow-map.en.png" width="800" alt="Six maps of bow force against bow speed and bow position for violin D4, violin E5 and cello C2. Blue squares mark one even slip per period. The region narrows at high speed and near the bridge. The I-086 violin setting leaves the blue region as it gets louder. The cello setting stays inside or near it.">

**How to read it.** Blue squares are good. They mean one slip per period on average, within 10%, with at least 90% of the slips evenly spaced. Above them the bow presses too hard, and below them too lightly. The green line is the setting of I-086 from soft to loud. On the violin it leaves the blue region as the playing gets louder. On the cello it stays in or near it.

The force must lie between two limits. They close as the bow moves nearer to the bridge, as in the work of Schelleng. In this model they also close as the bow moves faster. Between 0.05 and 0.3 m/s the result depends mostly on the share of the limit.

| Bow force / limit | Violin D4 | Violin E5 | Cello C2 |
| --- | --- | --- | --- |
| 0.05 to 0.15 | 10 of 35 | 16 of 35 | 0 of 35 |
| 0.15 to 0.3 | 12 of 21 | 21 of 21 | 2 of 21 |
| **0.3 to 0.5** | **17 of 21** | **21 of 21** | **19 of 21** |
| 0.5 to 0.8 | 1 of 14 | 2 of 14 | 6 of 14 |
| above 0.8 | 0 of 42 | 0 of 42 | 1 of 42 |

The violin in I-086 bows at a share of 0.53 to 0.78, plus the extra bite in B3, so a stroke can begin near the limit itself. It relies on the hand in B5 to ease it, which begins only after 60 ms. That lies above the best range here. It may explain the long scratch at the start of its notes, but we have not tested this in the full instrument.

### Other ways to build the bowed strings

| Part | Built | Run | Described |
| --- | --- | --- | --- |
| Friction | Two exponentials of warmth, B2 | – | Friction from sliding speed alone. A heat balance with contact size and conduction. Bristles that bend before they slip. Any measured curve of friction against warmth |
| Contact | One point | Position 0.03 to 0.25 of the length | Two or more points across the width of the hair. Hair and stick with their own springs and modes |
| String | Waveguide at about 192 kHz with twisting | – | Modes or finite differences. Motion in two directions, so the bow angle matters |
| Player's force | A share of the limit, B3 | Share 0.04 to 3, speed 0.02 to 0.6 m/s | A share kept between 0.3 and 0.5 from the first moment. A minimum force from the body mobility. A table made from a map like the one above |
| Ear | Period between catches, integral control | – | Pitch from zero crossings, autocorrelation, a phase-locked loop or the bridge force. Control of tension or delay instead of the finger. A learned correction stored for each note |
| Hand | Eases the force when catches are late | – | Slows or speeds the bow, or moves it away from the bridge. Adds force when slips are doubled. Acts on noise, on the evenness of the period or on a listening model |
| Body | Modes driven and heard in the same step | – | As for the plucked strings |

B1 to B5 also apply to a hurdy-gurdy wheel, a nyckelharpa, a bowed bar or plate, a wet finger on glass, and a wolf-note damper. The ear and hand can follow any self-sustained source, including a reed, lips or an air jet.

## Combinations and ways to run them

The parts exchange only forces and velocities, so any contact here can drive any string, and any string any body. Each can be used alone or with parts from [I-076](../I-076/), [I-077](../I-077/), [I-082](../I-082/) or the studies in [I-075](../I-075/). Described, not built:

- running the contact in advance and storing the force for each key and speed, or running it during playing only for repeated notes
- using a fine step for the contact and a coarse one for the body
- processing modes in groups with vector instructions, on a graphics processor, or with fixed-point numbers
- running in a plugin, a browser, a phone, a keyboard instrument or a haptic device
- fitting any value in the tables to a recording or measurement by search, gradients or a learned model
- changing any value while playing, by key, pressure, position, pedal or sensor
- choosing the random parts again for each copy of an instrument

## Spectrograms

A spectrogram is a picture of sound. Time runs across in seconds and pitch goes up in kHz. Brighter means stronger. The bar at the right gives the strength in dB, where 0 is the strongest point of the two sounds and every 20 dB down is a tenth of the amplitude.

| Piano, hard chords | Violin |
| --- | --- |
| <img src="spectrograms/read-piano.webp" width="480" alt="Spectrogram of hard piano chords. Arrows 1 to 4 point to a vertical line, horizontal stripes, the sloping edge where high notes fade first, and the low ring."> | <img src="spectrograms/read-violin.webp" width="480" alt="Spectrogram of a violin. Arrows 5 to 8 point to a hazy vertical band, wavy lines, a slanted line and the lowest strong line."> |

| Number | What it shows |
| --- | --- |
| 1 | The blow of the hammer. A short knock contains every pitch at once |
| 2 | Partials of the string. Their spacing and strength make the tone colour |
| 3 | High partials fade first |
| 4 | The low strings ring longest |
| 5 | Noise of the bow scraping the string. It has no single pitch |
| 6 | Vibrato. The wave looks larger on higher partials |
| 7 | A finger sliding to the next note |
| 8 | The pitch of the note |

Both sounds were set to the same loudness in LUFS and drawn on one scale, so a difference in brightness is a difference in tone. Each column covers 4,096 samples at 48 kHz, or 0.085 s, and moves on by 0.01 s. Differences in dB below are averages over the part shown: up to 15 s for the piano, 9 s for plucked and 11.5 s for bowed instruments. Longer pieces are cut there. Loudness was set over the whole piece. The values are in [bands.csv](bands.csv). The current sounds come from I-076 for the piano and I-077 for the others.

### Piano

**Piano: hard chords.** The current sound has a hazy vertical band near 7.1 s. It matches no key and no pedal movement, so it is stray noise. The new sound does not have it. We have not looked for the cause. The ring still fades from the top down, as it should.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/chords-old.webp" width="480" alt="Spectrogram of Piano: hard chords, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/chords-new.webp" width="480" alt="Spectrogram of Piano: hard chords, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Piano: soft to hard.** The highest key comes near 4 s. In the new sound the vertical lines of the blow are strong up to 8 kHz (+9 dB between 5 and 8 kHz). From 7 s on, one key is played harder and harder. The stripes reach higher each time, and that is how a harder blow sounds brighter.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/scale-old.webp" width="480" alt="Spectrogram of Piano: soft to hard, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/scale-new.webp" width="480" alt="Spectrogram of Piano: soft to hard, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Piano: Bach.** The lowest strip, below 0.2 kHz, is brighter (+6 dB). This is the low knock of hammers and keys reaching the wood. Above 3 kHz the sound is about 3 dB weaker, and the vertical lines at the start of notes are easier to see.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/bach-old.webp" width="480" alt="Spectrogram of Piano: Bach, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/bach-new.webp" width="480" alt="Spectrogram of Piano: Bach, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Piano: Satie.** Soft playing has hardly changed. There is only slightly more between 1 and 3 kHz (+3 dB).

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/satie-old.webp" width="480" alt="Spectrogram of Piano: Satie, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/satie-new.webp" width="480" alt="Spectrogram of Piano: Satie, I-086 sound. Time across, 0 to 8 kHz upward."> |

### Plucked

**Classical guitar.** The clearest example. In the current sound every note has a vertical line up to 8 kHz, which is a click. In the new sound the part above 5 kHz is 13 dB weaker and the stripes are sharp. This is the shape of a round tone plucked with a fingertip.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/classical-guitar-old.webp" width="480" alt="Spectrogram of Classical guitar, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/classical-guitar-new.webp" width="480" alt="Spectrogram of Classical guitar, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Acoustic guitar.** A pick on steel strings went the other way and became brighter. The range from 1 to 5 kHz is about 10 dB stronger and the stripes run unbroken up to 8 kHz.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/acoustic-guitar-old.webp" width="480" alt="Spectrogram of Acoustic guitar, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/acoustic-guitar-new.webp" width="480" alt="Spectrogram of Acoustic guitar, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Biwa.** The high lines sink slowly to the right. A hard pluck stretches the string, so the note starts sharp and settles as the swing dies down. The buzz adds about 10 dB between 1 and 5 kHz and keeps ringing.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/biwa-old.webp" width="480" alt="Spectrogram of Biwa, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/biwa-new.webp" width="480" alt="Spectrogram of Biwa, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Harp.** The part above 5 kHz is 17 dB weaker and the specks of noise in the current sound are almost gone. The rising curve from 4.3 to 5.5 s is a glissando.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/harp-old.webp" width="480" alt="Spectrogram of Harp, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/harp-new.webp" width="480" alt="Spectrogram of Harp, I-086 sound. Time across, 0 to 8 kHz upward."> |

<details><summary>Ten more plucked instruments</summary>

**Ukulele.** Noise above 5 kHz fell by 20 dB. The vertical lines are still there but much darker.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/ukulele-old.webp" width="480" alt="Spectrogram of Ukulele, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/ukulele-new.webp" width="480" alt="Spectrogram of Ukulele, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Mandolin.** The fine vertical stripes are tremolo, the same note repeated quickly. Below 1 kHz the sound is 7 to 11 dB stronger and the low strip stands out. That may be a little too much.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/mandolin-old.webp" width="480" alt="Spectrogram of Mandolin, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/mandolin-new.webp" width="480" alt="Spectrogram of Mandolin, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Bouzouki.** There is less haze between the stripes, so each one can be seen. More energy lies below 1 kHz and the balance has moved down.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/bouzouki-old.webp" width="480" alt="Spectrogram of Bouzouki, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/bouzouki-new.webp" width="480" alt="Spectrogram of Bouzouki, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Lute.** As expected of gut strings, the part above 5 kHz is 14 dB weaker. Most of the sound is in the stripes below 2 kHz.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/lute-old.webp" width="480" alt="Spectrogram of Lute, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/lute-new.webp" width="480" alt="Spectrogram of Lute, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Oud.** The range from 3 to 5 kHz is 6 dB stronger. Rows of short stripes look a little like a piano. This may be one reason for its low classifier score, but that is a guess.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/oud-old.webp" width="480" alt="Spectrogram of Oud, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/oud-new.webp" width="480" alt="Spectrogram of Oud, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Banjo.** The current sound leaves haze between notes. It is gone in the new sound, and 1 to 8 kHz is 6 to 10 dB stronger. This is the shape of a crisp, bright tone.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/banjo-old.webp" width="480" alt="Spectrogram of Banjo, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/banjo-new.webp" width="480" alt="Spectrogram of Banjo, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Shamisen.** At 4.1 s an open string shows stripes almost up to 8 kHz. The string lightly touches the neck and buzzes. Above 3 kHz the sound is 7 to 11 dB stronger overall.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/shamisen-old.webp" width="480" alt="Spectrogram of Shamisen, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/shamisen-new.webp" width="480" alt="Spectrogram of Shamisen, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Sitar.** Above 3 kHz the sound is 10 to 14 dB stronger. The curved lines, for example from 1.8 to 2.6 s, are notes bent by pulling the string sideways.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/sitar-old.webp" width="480" alt="Spectrogram of Sitar, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/sitar-new.webp" width="480" alt="Spectrogram of Sitar, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Harpsichord.** Below 1 kHz the sound is 2 to 6 dB stronger, which gives it more body. The sharp vertical lines of the quill and the stripes up to 8 kHz remain.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/harpsichord-old.webp" width="480" alt="Spectrogram of Harpsichord, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/harpsichord-new.webp" width="480" alt="Spectrogram of Harpsichord, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Zither.** Above 3 kHz the sound is 7 to 9 dB stronger and the lines are clearer. In the last chord the low lines last to the end of the picture.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/zither-old.webp" width="480" alt="Spectrogram of Zither, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/zither-new.webp" width="480" alt="Spectrogram of Zither, I-086 sound. Time across, 0 to 8 kHz upward."> |

</details>

### Bowed

**Violin.** In the new sound a bright vertical band appears at every change of bow. Each one lasts about 0.15 s. It is the scratch before the bow catches the string, and the current sound has almost none. Our first suspect for its lower classifier score is that this noise is too strong or too long, but that is a guess. The vibrato waves are also larger.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/violin-old.webp" width="480" alt="Spectrogram of Violin, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/violin-new.webp" width="480" alt="Spectrogram of Violin, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Cello.** The range from 1 to 3 kHz is 10 dB stronger and the blurred stripes have become clear. The bands at the start of notes are weaker than on the violin. The last chord reaches above 7 kHz.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/cello-old.webp" width="480" alt="Spectrogram of Cello, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/cello-new.webp" width="480" alt="Spectrogram of Cello, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Double bass.** The current sound stops at 4 kHz. The new one reaches 8 kHz, but haze fills the space between the lines, which means a lot of noise. After the bow leaves at 8.4 s the low strings ring on for a long time.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/double-bass-old.webp" width="480" alt="Spectrogram of Double bass, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/double-bass-new.webp" width="480" alt="Spectrogram of Double bass, I-086 sound. Time across, 0 to 8 kHz upward."> |

<details><summary>Three more bowed instruments</summary>

**Viola.** The bands at the start of notes last about 0.1 s, shorter than on the violin. The last note is an open string, so there is no vibrato and the lines are straight.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/viola-old.webp" width="480" alt="Spectrogram of Viola, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/viola-new.webp" width="480" alt="Spectrogram of Viola, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Viola da gamba.** All three strings of the chord at 6.3 s are open. The current sound puts vibrato on them, while the new sound gives straight lines.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/viola-da-gamba-old.webp" width="480" alt="Spectrogram of Viola da gamba, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/viola-da-gamba-new.webp" width="480" alt="Spectrogram of Viola da gamba, I-086 sound. Time across, 0 to 8 kHz upward."> |

**Erhu.** The slanted lines between notes show a finger sliding along the string. What looked like steps is now smooth. There is also more noise at the start of notes.

| Current sound | I-086 |
| --- | --- |
| <img src="spectrograms/erhu-old.webp" width="480" alt="Spectrogram of Erhu, current sound. Time across, 0 to 8 kHz upward."> | <img src="spectrograms/erhu-new.webp" width="480" alt="Spectrogram of Erhu, I-086 sound. Time across, 0 to 8 kHz upward."> |

</details>

There is no picture of how sound spreads through a room. The programs do not calculate motion through space.

## Published work behind each method

These methods were known before this study. The right column says what we could read. We did not compare our results with theirs.

| Method | Source | Read |
| --- | --- | --- |
| P1 stiff string | Fletcher (1964), *J. Acoust. Soc. Am.* 36, 203–209. [doi](https://doi.org/10.1121/1.1918933) | Abstract |
| P3, P4 hammer and string in the time domain | Chaigne and Askenfelt (1994), *J. Acoust. Soc. Am.* 95, 1112–1118 and 1631–1640. [Part I](https://doi.org/10.1121/1.408459), [Part II](https://doi.org/10.1121/1.408549) | Abstracts |
| Felt with memory | Stulov (1995), *J. Acoust. Soc. Am.* 97, 2577–2585. [doi](https://doi.org/10.1121/1.411912) | Abstract |
| P5 flexible shank | Chabassier and Duruflé (2014), *J. Sound Vib.* 333, 7198–7215. [doi](https://doi.org/10.1016/j.jsv.2014.08.017) | Title only |
| Whole piano | Chabassier, Chaigne and Joly (2013), *J. Acoust. Soc. Am.* 134, 648–665. [doi](https://doi.org/10.1121/1.4809649) | Abstract |
| P6 longitudinal modes | Bank and Sujbert (2005), *J. Acoust. Soc. Am.* 117, 2268–2278. [doi](https://doi.org/10.1121/1.1868212) | Abstract |
| P7 coupled strings | Weinreich (1977), *J. Acoust. Soc. Am.* 62, 1474–1484. [doi](https://doi.org/10.1121/1.381677) | Abstract |
| P6, S6 tension modulation | Tolonen, Välimäki and Karjalainen (2000), *IEEE Trans. Speech Audio Process.* 8, 300–310. [doi](https://doi.org/10.1109/89.841212) | Abstract |
| S1 to S3 guitar plucks | Woodhouse (2004), *Acta Acust. united Acust.* 90, 928–944 and 945–965 | Titles only |
| S1, S4 modal guitar | Debut and Antunes (2020), *J. Acoust. Soc. Am.* 148, 575–587. [doi](https://doi.org/10.1121/10.0001635) | Abstract |
| S4 average mobility | Skudrzyk (1980), *J. Acoust. Soc. Am.* 67, 1105–1135. [doi](https://doi.org/10.1121/1.384169) | Abstract |
| S4 skin body | Woodhouse, Politzer and Mansour (2021), *Acta Acust.* 5, 15 and 16. [Measurements](https://doi.org/10.1051/aacus/2021009), [theory](https://doi.org/10.1051/aacus/2021008) | Abstracts |
| S5 string against a surface | van Walstijn and Bridges (2016), *EUSIPCO*, 1023–1027. [doi](https://doi.org/10.1109/EUSIPCO.2016.7760403) | Abstract |
| Digital waveguide | Smith (1992), *Comput. Music J.* 16, 74. [doi](https://doi.org/10.2307/3680470) | Title only |
| B2 warm rosin | Smith and Woodhouse (2000), *J. Mech. Phys. Solids* 48, 1633–1681. [doi](https://doi.org/10.1016/S0022-5096(99)00067-8) | Title only |
| Friction laws compared | Galluzzo, Woodhouse and Mansour (2017), *Acta Acust. united Acust.* 103, 1080–1099. [doi](https://doi.org/10.3813/AAA.919136) | Abstract |
| Bristles and warmth together | van Walstijn and others (2026), *Acta Acust.* 10, 47. [doi](https://doi.org/10.1051/aacus/2026042) | Abstract |
| B3 limits of bow force | Schelleng (1973), *J. Acoust. Soc. Am.* 53, 26–41. [doi](https://doi.org/10.1121/1.1913322) | Abstract |
| Minimum force with a body | Mansour, Woodhouse and Scavone (2017), *Acta Acust. united Acust.* 103, 317–330. [doi](https://doi.org/10.3813/AAA.919060) | Abstract |
| Bow hair, stick and body | Mansour, Woodhouse and Scavone (2016), *Acta Acust. united Acust.* 102, 1094–1107. [doi](https://doi.org/10.3813/AAA.919026) | Abstract |

Bibliographic data came from Crossref and OpenAlex on 1 January 2027. We found no DOI for the two guitar papers by Woodhouse. OpenAlex lists an erratum to the second.

The Scientific Agent Skills guide helped us check citations and mark uncertainty in this text: Kassis, T., Agarwal, V., He, Y., Patel, D., and Brueckner, A. M. (2026). *Scientific Agent Skills: A Library of Procedural Knowledge for Research Agents*. [arXiv:2609.00065](https://doi.org/10.48550/arXiv.2609.00065).

We could not find a published source for B4 and B5, the ear and the hand, in the exact form used here. We did not search for one systematically, so this says nothing about whether one exists.

## Run it again

Run this from the repository root with Rust, Python 3, NumPy, Matplotlib, Pillow and ffmpeg.

```sh
set -eo pipefail
out=$(mktemp -d)
for crate in docs/disclosure/I-087/sweep shared/keisan shared/keisan-pluck shared/keisan-bow \
  instruments/piano/keisan-grand/engine instruments/piano/keisan-grand-strike/engine; do
  cargo build --release --locked --offline --manifest-path $crate/Cargo.toml
done
docs/disclosure/I-087/sweep/target/release/sweep "$out"
for name in hammer_sweep hammer_force bow_map bow_motion pluck_release body_mobility buzz_stability; do
  cmp "$out/$name.csv" docs/disclosure/I-087/$name.csv
done
python3 docs/disclosure/I-087/figures.py "$out"
cmp "$out/bands.csv" docs/disclosure/I-087/bands.csv
echo "Pictures are in $out"
```

The sweep includes the I-086 source files without changing them. If those files change later, use the commit that published this study. We used Linux on x86-64 with Rust 1.100.1. Another processor can round differently, and near the edge of the bow map that can move a point to the other side.

The four diagrams of mechanisms were drawn with VOLUND parts. That drawing script is not part of this repository. Every chart of a measurement comes from the CSV files here through [figures.py](figures.py). The Japanese charts need the font Noto Sans CJK JP.

## What failed along the way

- The first bow map counted every brief release as a slip and looked random. It now ignores releases shorter than 5% of a period, as the I-086 test does.
- The first version of that map assigned slips to fixed periods. A tone slightly off pitch then seemed irregular. It now measures the time between slips.
- Review of this text found five errors before publication: the reason for the effect of a short release, the cause of the I-086 contact times, a result credited to Schelleng, the missing bite in B3, and the time span of the averages. They are corrected above.
- The earlier spectrogram of the current viola da gamba used notes from before a correction to the piece. We made all pictures again from the published programs. The other 23 pieces gave the same sound as before.

## What remains uncertain

- Nobody has compared these sounds by ear or with real instruments.
- The bow map has a rigid bridge, open strings and no player. In the full instrument the limits will move.
- The hammer runs start from a string at rest.
- Ways marked as described have not been built. Some may need more work than the text suggests.
- The dimensions and most resonances are still design values, as listed in [I-086](../I-086/#where-the-values-come-from).
- No new patent search was made. [I-074](../I-074/prior-art.md) and [I-078](../I-078/prior-art-jp.md) remain the record.

## Rights and rollback

We publish these descriptions, measurements and alternatives so that others can use and cite them. We make no claim of novelty, patentability or freedom to operate. Whether a description is enough to count against a later patent is a legal question.

The code, text and pictures are covered by the repository's [Apache License 2.0](../../../LICENSE). Audio files and the cited papers are not included.

To withdraw the study, remove this folder's links under a new study number. The instruments do not depend on it.

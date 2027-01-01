# 33 struck instruments calculated from their dimensions and from the blow

**HLJOMR · Defensive publication I-091 · 1 January 2027 (JST)**

[日本語](README.ja.md) · [Program](../../../shared/keisan-strike/) · [Every key](keys.csv) · [Each instrument](instruments.csv) · [Force of a blow](contact.csv) · [Classifier scores](scores.csv) · [Predictions](predictions.csv) · [Manifest](../I-091.sha256) · [Verify the evidence](../#verify-the-publication-history)

**Prototype. Nobody had listened to it when this was written.** The first listening is in [I-095](../I-095/). [I-077](../I-077/) plays struck instruments from lists of partials and a fixed push. Here the size and material of the instrument give the ways in which it can vibrate. The stick, mallet or hand is a moving mass, and the force is solved together with the surface while the two touch. The instruments on the website and in the plugins have not changed.

| Found during the work | Change | Before | This study |
| --- | --- | --- | --- |
| A hard stick on a light skin made the force chatter at every step of the calculation | The force is solved at the middle of the step, damping included | Peaks of 298 N, contact lost 64 times in one blow | 32 N, one smooth push |
| The same drum sounded up to 6.7 dB louder or softer at another sample rate | Same | −6.7 dB (rototom) | within 2 dB, all 33, mean of six keys at 44.1, 48 and 96 kHz |
| A pitch that bends added energy to the vibration | The extra rotation keeps the length of the vector exactly | Output became invalid (talking drum) | No growth |
| Splitting the audio into blocks of another length changed the snare drum by 12 % | Tiny values are cleared at fixed times, not at the end of a block | 12 % | identical |
| Keys of one instrument differed by up to 24 dB | One correction per key | 24.4 dB (electric piano) | 0.15 dB |
| A soft blow on an instrument that still rang changed the level of the old sound at once, by up to 13 dB | The strength now changes only the speed of the stick, never the gain | 13 dB (steelpan) | no change |
| The stretching force of a loud gong faded to a fraction and sometimes changed its sign | The force is solved from the energy of the present shape at every step | 17 % of the right value 0.2 s after the blow (tam-tam) | follows the shape |
| The second partial of carved bars was up to 17 % flat on high keys | The arch is searched for each key, shear included | 3.28 instead of 3.94 (marimba) | 3.94 on every key |
| Gongs and large cymbals had up to 10 dB too much treble, and the excess changed with the key | Vibrations that stand for several are driven harder, but not also heard louder | +10 dB (tam-tam) | within 2 dB of the full set |

Words used here: **Built** means that the code exists and its tests pass. **Run** means that we tried it and give the result. **Described** means that we did not build it.

## How it works

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/strike.dark.svg"><img src="figures/strike.light.svg" width="490" alt="Signal path of a struck instrument. A stick, mallet or hand with mass and speed meets a surface with 6 to 320 ways to vibrate. The surface pushes back while they touch. Loose parts such as snare wires and jingles, and the stretch of a skin or metal plate, act on the surface. The sound goes through the air to the left and right ear and then into the room."></picture>

| Symbol | Meaning | Unit |
| --- | --- | --- |
| $`q_n,\ \omega_n,\ \sigma_n`$ | size, angular frequency and decay rate of vibration $`n`$, scaled to a mass of 1 kg | m, 1/s, 1/s |
| $`\phi_n(s)`$ | movement of vibration $`n`$ at place $`s`$ | – |
| $`F,\ x,\ v,\ M`$ | force, position, speed and mass of the stick | N, m, m/s, kg |
| $`y,\ u`$ | position and speed of the surface at the place of the blow | m, m/s |
| $`K,\ p,\ \mu`$ | hardness, exponent and damping of the contact | N/m^p, –, s/m |
| $`T,\ m,\ a`$ | tension, mass per area and radius of a skin | N/m, kg/m², m |
| $`\rho,\ c`$ | density and speed of sound of air | kg/m³, m/s |
| $`h,\ c_L,\ R`$ | thickness, $`\sqrt{E/\rho_s}`$ and radius of curvature of a plate | m, m/s, m |
| $`\Delta`$ | time step, 1/96 000 s in most instruments | s |

## The blow

**S1. Vibrations.** Each vibration turns and shrinks exactly between two steps. Forces act on the speed.

```math
\ddot q_n + 2\sigma_n \dot q_n + \omega_n^2 q_n = \phi_n(s)\,F, \qquad y = \sum_n \phi_n(s)\,q_n
```

**S2. Force at the middle of the step.** Let $`d_0`$ be the overlap in the middle of the step if no force acted. The force pushes both bodies apart, and $`G`$ says how far.

```math
d_0 = x - y + \tfrac{\Delta}{2}(v-u), \qquad G = \tfrac{\Delta^2}{2}\Big(\tfrac1M + \sum_n \phi_n(s)^2\Big), \qquad d + G K d^{\,p} = d_0
```

Five steps of Newton's method solve for $`d`$. They start at $`d_0`$ and stay between 0 and $`d_0`$.

**S3. Damping of the contact.** The approach speed is also taken after the force has acted. This needs no further iteration.

```math
F_0 = K d^{\,p}, \qquad F = F_0\,\frac{1+\mu (v-u)}{1 + 2\mu F_0 G/\Delta}, \qquad 0 \le F \le 1.8\,F_0
```

<img src="figures/contact.en.png" width="820" alt="Force of the stick on the skin of a rototom during 4 ms. In the first version the force jumps between 0 and up to 298 N. In this study it rises to 32 N and returns to zero once.">

**How to read it.** The same blow on the same drum (rototom, key 64). A real stick pushes once, or a few times when the skin throws it back. Spikes on the left come from the calculation, not from the drum: the damping was still taken from the speed before the step, so it overshot and changed its sign at each step.

Snare wires, jingles and the edges of two cymbals use S2 and S3 with $`p=1`$, for which S2 has a closed solution. The stick is removed once it moves away and is more than 1 mm from the skin. Removing it at the first loss of contact made neighbouring keys differ by about 13 dB.

## Drums

**S4. Skin.** For each number $`m`$ of nodal diameters, 90 rings of the skin give a symmetric three-diagonal matrix. Rings may be heavier, such as the paste in the middle of a tabla.

```math
-T\left(u'' + \frac{u'}{r} - \frac{m^2}{r^2}u\right) = \omega_0^2\, m(r)\, u, \qquad u(a) = 0
```

**S5. Air that moves along.** The shape is split into waves of fineness $`\kappa`$. Waves finer than the sound wave only carry air with them and lower the pitch. Coarser waves send sound away and make the vibration fade. $`S`$ is the number of faces that touch the air, and $`k=\omega/c`$.

```math
U(\kappa) = \int_0^a u(r) J_m(\kappa r)\, r\, dr, \qquad
\omega = \frac{\omega_0}{\sqrt{1 + S\rho A}}, \quad A = \gamma_m\!\int_k^{\infty}\! \frac{U^2\kappa\, d\kappa}{\sqrt{\kappa^2-k^2}}, \qquad
\sigma_{\mathrm{air}} = \frac{\rho\,\omega}{2(1+S\rho A)}\,\gamma_m\!\int_0^{k}\! \frac{U^2\kappa\, d\kappa}{\sqrt{k^2-\kappa^2}}
```

with $`\gamma_0=2\pi`$ and $`\gamma_m=\pi`$ otherwise. The upper limit is cut at 2.5 times the fineness of the vibration plus $`12/a`$. This is the effect that brings the sideways vibrations of a kettledrum close to 1 : 1.5 : 2. The program gives 1 : 1.47 : 1.92 : 2.35 for C3, with 130.8 Hz as the lowest.

**S6. Air in the shell.** Only round vibrations change the volume $`V`$ of the shell. With $`V_i=\int\!\!\int u_i\,dA`$, negative for the lower skin, they are joined by

```math
K_{ij} = \omega_i^2\,\delta_{ij} + \frac{\rho c^2}{V}\,V_i V_j
```

and the eigenvectors give new vibrations in which both skins move. The tension is changed until the lowest vibration, or the one with one nodal diameter for timpani, has the pitch of the key.

**S7. Pitch that falls.** Stretch raises the tension of a skin. All vibrations then run faster by the same factor. With $`\theta_n=\omega_n\Delta`$ the extra turn is

```math
b = \sqrt{1 + \textstyle\sum_n e_n q_n^2} - 1, \quad \alpha_n = \tfrac12\theta_n b, \qquad
\begin{pmatrix}\dot q_n\\ \omega_n q_n\end{pmatrix} \leftarrow \frac{1}{1+\alpha_n^2}
\begin{pmatrix}1-\alpha_n^2 & -2\alpha_n\\ 2\alpha_n & 1-\alpha_n^2\end{pmatrix}
\begin{pmatrix}\dot q_n\\ \omega_n q_n\end{pmatrix}
```

The matrix is a pure rotation for every $`b`$, which is limited to 0.25.

**S8. Microphone.** The sound at each ear is the sum of the waves from all parts of the skin, at the distance each part really has, for a microphone 12 to 60 cm away.

| Drum | Radius (mm) | Skin (kg/m²) | Lower skin (kg/m²) | Shell (mm) | Stick or hand (g) | Place of the blow |
| --- | --- | --- | --- | --- | --- | --- |
| Bass drum | 280 | 0.36 | 0.27 | 450 | 110 | 0.08 |
| Orchestral bass drum | 450 | 0.42 | 0.42 | 500 | 280 | 0.30 |
| Floor tom | 200 | 0.36 | 0.27 | 400 | 20 | 0.15 |
| Tom-tom | 150 | 0.36 | 0.27 | 220 | 20 | 0.15 |
| Rototom | 150 | 0.27 | – | open | 20 | 0.25 |
| Snare drum | 178 | 0.36 | 0.11 | 140 | 20 | 0.15 |
| Taiko | 240 | 2.2 | 2.2 | 600 | 160 | 0.10 |
| Timpani | 320 | 0.262 | – | 450, closed | 30 | 0.74 |
| Bongos | 95 | 0.9 | – | open | 40 | 0.55 |
| Conga | 140 | 1.6 | – | open | 40 | 0.60 |
| Djembe | 160 | 0.8 | – | open | 40 | 0.60 |
| Frame drum | 200 | 0.5 | – | open | 40 | 0.50 |
| Tabla | 68 | 0.38, ninefold in the middle | – | 250, closed | 12 | 0.72 |
| Talking drum | 85 | 0.5 | 0.5 | 350 | 30 | 0.20 |
| Tsuzumi | 100 | 0.5 | 0.5 | 250 | 40 | 0.10 |
| Tambourine | 125 | 0.45 | – | open | 40 | 0.50 |

The radius belongs to the middle key and changes with the pitch. The place is a fraction of the radius. These are design values near common instruments. We did not measure a drum.

## Bars, tubes and plates

**S9. Carved bars.** The bar is divided into beam elements. The arch below it is deepened until the second vibration is 3.94 times (marimba), 3.98 times (vibraphone) or 3 times (xylophone) as high as the first. Uniform bars, tubes and the bent rod of a triangle use the same solver without the arch. The chime is set so that its fourth vibration lies an octave above the key.

```math
\big(E I(x)\,w''\big)'' = \omega^2 \rho_s A(x)\,w, \qquad w''=w'''=0 \text{ at both ends}
```

Short, thick bars also shear, and their sections turn. Both lower the upper vibrations. For each vibration the energy of shear and rotation is compared with that of bending, with $`H`$ the thickness and $`L`$ the length of the bar, $`\hat I,\hat A`$ the shapes of $`I,A`$ scaled by $`H`$, and $`\lambda_n`$ the eigenvalue:

```math
f_n \leftarrow \frac{f_n}{\sqrt{1+r_n}}, \qquad
r_n = \Big(\frac HL\Big)^2 \left[\frac{3.2}{\lambda_n}\int \frac{\big((\hat I w_n'')'\big)^2}{\hat A}\,dx + \int \hat I\, w_n'^2\, dx\right]
```

The depth of the arch is found for each key with this term included. The factor 3.2 stands for metal. Wood shears more easily.

**S10. Cymbals and gongs.** A shallow dome of thickness $`h`$ with a free edge has very many vibrations. We use a rule for their fineness $`k_{mn}`$, not a full solution.

```math
\omega_{mn}^2 = \frac{h^2 c_L^2}{12(1-\nu^2)}\,k_{mn}^4 + \Big(\frac{c_L}{R}\Big)^2, \qquad k_{mn}\,a \approx \pi n + \gamma_n m
```

The second term is left out for vibrations without a nodal circle. Up to 320 are kept. Where the plate has more, the lowest stay, and higher up only one in $`\nu_s`$ is kept. The stick drives each of these $`\sqrt{\nu_s}`$ times harder. Each then carries the energy of $`\nu_s`$ vibrations, and the way to the ear stays as it is.

**S11. Crash.** A plate that bends far must stretch. Its energy is taken at six points $`x_j`$ of the surface. The slopes there form the vector $`\mathbf s`$ with twelve numbers, $`g_{n,a}`$ is the slope of vibration $`n`$ there, and $`B`$ says how strongly a force at one of them moves another.

```math
V = \tfrac{\kappa}{2}\sum_j |\nabla w(x_j)|^4, \qquad \mathbf f(\mathbf s) = \frac{\partial V}{\partial \mathbf s}, \qquad
\mathbf s^* + \Delta^2 B\,\mathbf f(\mathbf s^*) = \mathbf s, \quad B_{ab} = \sum_n g_{n,a}\,g_{n,b}
```

The force $`\mathbf f(\mathbf s^*)`$ acts on the vibrations. At most four steps of Newton's method with a 12 by 12 system solve the equation. This force is the slope of a slightly softened energy. The energy can therefore wander by a small amount but does not pile up, and a very stiff plate does not blow up.

The first version stored $`\sqrt{2V}`$ as a separate variable and updated it with the speeds. It never added energy, but the stored value drifted away from the shape. On a loud tam-tam it stood at 17 % of the right value after 0.2 s and was negative in 29 % of the steps.

Energy moves from low to high vibrations after a strong blow, as in a real crash. The soft-to-loud brightness of the crash cymbal goes from 2.0 to 4.0 kHz.

**S12. Steelpan and handpan.** A curved note area stretches when it bends. The square of the first vibration $`a`$ then pushes the second one $`b`$, which is tuned an octave higher.

```math
V = \tfrac{k}{2}\left[(a^2+2\eta b)^2 - (2\eta b)^2\right]
```

**S13. Electric piano.** A thin steel rod, clamped at one end, moves in front of a magnet. The output is the change of the magnetic flux, with offset $`o`$ and distance $`g`$.

```math
e = \frac{d}{dt}\,\frac{1}{1+\left((y-o)/g\right)^2}
```

<img src="figures/bright.en.png" width="760" alt="Centre of the spectrum of 33 instruments at three strengths. Cymbals, gong, glockenspiel, steelpan, handpan and electric piano become much brighter with strength. Marimba, celesta, conga and tabla hardly change. Snare drum and tambourine become darker.">

**How to read it.** Each row is one instrument, averaged over all its keys. The further apart the dots, the more the strength changes the colour of the sound. Marimba, celesta, conga and tabla hardly change, which is probably wrong. On the snare drum and the tambourine a strong blow raises the skin more than the wires or jingles, so the centre moves down.

## Level of each key

The strength of a note sets only the speed of the stick, $`v = v_0\,R^{\,g-0.6}`$ for a strength $`g`$ from 0 to 1. $`v_0`$ is a design value. $`R`$ is found by playing five keys soft (0.24) and loud (0.94) until they differ by 22 dB on average. It lies between 4.2 (steelpan) and 70 (rototom). Then every key is played at 0.6, and one constant gain per key evens out the instrument. Because this gain never changes, a new blow does not touch the sound that is still ringing.

The level is the energy of both channels in the first 0.4 s, in which sound below about 150 Hz counts less. All 1,009 keys at three strengths are in [keys.csv](keys.csv). The columns without correction use the design speeds. The table in the program was made with the same rule, so the small remainder shows that it is applied correctly. It is not independent evidence of a good balance.

## Spectrograms

The I-077 passage, same notes and equal loudness. Left: I-077. Right: this study.

| Instrument | I-077 | This study |
| --- | --- | --- |
| Timpani | <img src="spectrograms/timpani-old.webp" width="380" alt="Timpani, I-077: clicks up to 12 kHz at each blow."> | <img src="spectrograms/timpani-new.webp" width="380" alt="Timpani, this study: partials up to about 2 kHz, highest at the strongest blow."> |
| Snare drum | <img src="spectrograms/snare-drum-old.webp" width="380" alt="Snare drum, I-077."> | <img src="spectrograms/snare-drum-new.webp" width="380" alt="Snare drum, this study."> |
| Tom-tom | <img src="spectrograms/tom-tom-old.webp" width="380" alt="Tom-tom, I-077."> | <img src="spectrograms/tom-tom-new.webp" width="380" alt="Tom-tom, this study."> |
| Djembe | <img src="spectrograms/djembe-old.webp" width="380" alt="Djembe, I-077."> | <img src="spectrograms/djembe-new.webp" width="380" alt="Djembe, this study."> |
| Tambourine | <img src="spectrograms/tambourine-old.webp" width="380" alt="Tambourine, I-077."> | <img src="spectrograms/tambourine-new.webp" width="380" alt="Tambourine, this study."> |
| Marimba | <img src="spectrograms/marimba-old.webp" width="380" alt="Marimba, I-077."> | <img src="spectrograms/marimba-new.webp" width="380" alt="Marimba, this study."> |
| Vibraphone | <img src="spectrograms/vibraphone-old.webp" width="380" alt="Vibraphone, I-077: partials up to about 2.5 kHz."> | <img src="spectrograms/vibraphone-new.webp" width="380" alt="Vibraphone, this study: partials up to 12 kHz."> |
| Crash cymbal | <img src="spectrograms/crash-cymbal-old.webp" width="380" alt="Crash cymbal, I-077: dense sound that lasts several seconds."> | <img src="spectrograms/crash-cymbal-new.webp" width="380" alt="Crash cymbal, this study: separate lines, shorter."> |
| Tam-tam | <img src="spectrograms/tam-tam-old.webp" width="380" alt="Tam-tam, I-077: full range at each blow."> | <img src="spectrograms/tam-tam-new.webp" width="380" alt="Tam-tam, this study: high partials build up during the first second after a blow, and reach higher after the strongest one."> |
| Electric piano | <img src="spectrograms/electric-piano-old.webp" width="380" alt="Electric piano, I-077."> | <img src="spectrograms/electric-piano-new.webp" width="380" alt="Electric piano, this study."> |

**How to read it.** Time runs to the right and pitch goes up. Brighter means louder. The crash cymbal of this study shows separate lines where the earlier one is filled. It has too few vibrations, which may sound like a bell.

## An automatic listener

<img src="figures/scores.en.png" width="760" alt="Classifier score of 33 instruments in I-077 and in this study. Tam-tam, timpani, marimba, djembe and castanets rise most. Vibraphone, glockenspiel and rototom fall.">

**How to read it.** Each row is one instrument. Blue to the right of grey means that the classifier finds the instrument easier to recognise now.

The mean score went from 0.13 to 0.24. It rose by 0.05 or more for 15 instruments and fell by as much for vibraphone, glockenspiel and rototom. The model is the [AST model](https://huggingface.co/MIT/ast-finetuned-audioset-10-10-0.4593) used in I-086. We looked at its scores while choosing values, so they are not independent evidence. It lists no taiko, tsuzumi, djembe, conga or celesta, for which we used the nearest class given in [scores.csv](scores.csv).

[predictions.csv](predictions.csv) states which version we expect a listener to prefer, for all 33, written before anyone listened. The test is described in [I-090](../I-090/).

## Other ways to do it

| Part | Built here | Run, not used | Described | Range |
| --- | --- | --- | --- | --- |
| Time at which the force is solved | Middle of the step, Newton | End of the step (energy falls too much or grows); damping from the last step (chatter) | Finite-step energy form of the contact, auxiliary variable, table, bisection, penalty with sub-steps | $`\Delta`$ from 1/192 000 to 1/44 100 s |
| Contact law | $`K d^p(1+\mu\dot d)`$ | – | Hysteresis as in felt, sum of springs over the contact area, memory terms, a fixed recorded force | $`p`$ 1 to 3.5, $`K`$ 10³ to 10¹¹ |
| Skin | Rings in one direction | – | Bessel functions, grid or finite elements in two directions, waveguide mesh, uneven tension at the lugs | 20 to 500 rings |
| Air outside | Split into waves, baffle assumed | Fixed mass | Boundary elements, grid of the air, measured ratios | – |
| Air inside | One volume, round vibrations | – | Pipe or grid of air, ports, openings in the shell | 0.1 to 500 l |
| Several skins | Joined before playing | – | Joined during playing, by pressure; three or more skins; shell vibrations | – |
| Plate | Rule for the fineness | – | Finite elements, von Kármán plate on a grid or in vibrations, measured list | 20 to 5,000 vibrations |
| Stretch of the plate | Six points, softened energy, Newton | Auxiliary variable without drift control (force too weak) | Auxiliary variable with drift control, all combinations of vibrations, one global tension, energy transfer by rule, sub-steps | 1 to 1,000 points |
| Snare wires | 8 masses on springs | – | Strings along the skin, one plane with friction, filtered noise driven by the skin | 1 to 42 |
| Strength | Speed of the stick | Gain that follows the strength (old sound jumps) | Mass or hardness of the stick, place of the blow | 0.1 to 15 m/s |
| Correction per key | Table made by playing every key | – | Correct speed or mass of the stick, correct while playing, fit a curve | ±40 dB |

Any of these parts can be used with the others, in any number of instruments, on a processor, graphics chip or dedicated circuit, and with keys, pads, sensors, a score or a program as input. Parameters may be set by hand, by a search or by a learned model.

## Limits

- This was written before anyone listened; see [I-095](../I-095/). A better number does not mean a better sound.
- Sizes and materials are design values. We measured no real instrument.
- The plate rule S10 is an approximation, and the correct list of vibrations of a hammered cymbal is unknown to us.
- Drum shells, rims, stands and the room near the instrument do not vibrate.
- There is one place to strike on each instrument. Rim shots, open and closed hi-hat, rolls with two hands and brushes are missing.
- The classifier hardly recognises bass drum, concert bass drum, taiko, tsuzumi, tabla, hi-hat, ride cymbal, steelpan, handpan, triangle and tubular bells, before or after.
- The program is heavy. For the passages above, one core spent between 3 % (castanets) and 112 % (taiko) of the playing time. Other programs ran at the same time, so this is an upper estimate. Taiko, talking drum, hi-hat and tom-tom are probably too slow for a plugin in this form.
- The stretching force S11 is softened, so a very loud gong or cymbal is a little less bright than the equation without softening. We did not measure by how much.
- The energy test looks at three keys of each instrument at full strength. Between two blocks of 32 samples it allows a rise of 2 % plus one millionth of the maximum.
- Pitch is tested on every fifth key at a soft stroke, for bars, steelpan, handpan, electric piano and timpani. It lies within 12 cents.

## Sources

We checked that these records exist and match their titles. We did not open the full papers, so the equations above are our own derivation from general textbook physics and not quotations.

- R. S. Christian, R. E. Davis, A. Tubis, C. A. Anderson, R. I. Mills, T. D. Rossing, *Effects of air loading on timpani membrane vibrations*, J. Acoust. Soc. Am. 76, 1336–1345 (1984), [doi:10.1121/1.391449](https://doi.org/10.1121/1.391449)
- L. Rhaouti, A. Chaigne, P. Joly, *Time-domain modeling and numerical simulation of a kettledrum*, J. Acoust. Soc. Am. 105, 3545–3562 (1999), [doi:10.1121/1.424679](https://doi.org/10.1121/1.424679)
- S. Bilbao, *Time domain simulation and sound synthesis for the snare drum*, J. Acoust. Soc. Am. 131, 914–925 (2012), [doi:10.1121/1.3651240](https://doi.org/10.1121/1.3651240)
- F. Avanzini, R. Marogna, *A modular physically based approach to the sound synthesis of membrane percussion instruments*, IEEE Trans. Audio Speech Lang. Process. 18, 891–902 (2010), [doi:10.1109/TASL.2009.2036903](https://doi.org/10.1109/tasl.2009.2036903)
- V. Chatziioannou, M. van Walstijn, *Energy conserving schemes for the simulation of musical instrument contact dynamics*, J. Sound Vib. 339, 262–279 (2015), [doi:10.1016/j.jsv.2014.11.017](https://doi.org/10.1016/j.jsv.2014.11.017)
- A. Chaigne, V. Doutaut, *Numerical simulations of xylophones. I*, J. Acoust. Soc. Am. 101, 539–557 (1997), [doi:10.1121/1.418117](https://doi.org/10.1121/1.418117)
- A. Chaigne, C. Touzé, O. Thomas, *Nonlinear vibrations and chaos in gongs and cymbals*, Acoust. Sci. Technol. 26, 403–409 (2005), [doi:10.1250/ast.26.403](https://doi.org/10.1250/ast.26.403)
- M. Ducceschi, C. Touzé, *Modal approach for nonlinear vibrations of damped impacted plates*, J. Sound Vib. 344, 313–331 (2015), [doi:10.1016/j.jsv.2015.01.029](https://doi.org/10.1016/j.jsv.2015.01.029)
- M. Ducceschi, S. Bilbao, *Non-iterative simulation methods for virtual analog modelling*, IEEE/ACM Trans. Audio Speech Lang. Process. 30, 3189–3198 (2022), [doi:10.1109/TASLP.2022.3209934](https://doi.org/10.1109/taslp.2022.3209934)
- A. Achong, *The steelpan as a system of non-linear mode-localized oscillators, I*, J. Sound Vib. 197, 471–487 (1996), [doi:10.1006/jsvi.1996.0543](https://doi.org/10.1006/jsvi.1996.0543)

## Reproduce

```sh
(cd shared/keisan-strike && cargo test --release --locked && cargo build --release --locked)
(cd shared/keisan && cargo build --release --locked)
python3 docs/disclosure/I-091/measure.py                 # keys.csv and instruments.csv
python3 docs/disclosure/I-091/measure.py pieces OUT       # both models, same notes
python3 docs/disclosure/I-091/figures.py charts docs/disclosure/I-091/figures
python3 docs/disclosure/I-091/figures.py spectrograms OUT docs/disclosure/I-091/spectrograms
shared/keisan-strike/target/release/keisan-strike rototom force 64 0.5984   # "final" in contact.csv
```

The "first" rows of contact.csv come from an earlier, unpublished state of the same program, in which S3 used the speed before the step. To repeat it, replace the fraction in S3 by $`1+\mu(v-u)`$. `levels` prints a new row for the correction table.

The 12 tests check the textbook ratios of a plain skin and bar, the kettledrum, the second vibration of every carved bar, the treble of thinned cymbals, and for every instrument: pitch, level, a second blow, block length, sample rate, energy, silence after release and reset. To undo this study, revert its commit. No released instrument uses this program.

Code: Apache-2.0. No recordings, samples or trained models were used to make the sound.

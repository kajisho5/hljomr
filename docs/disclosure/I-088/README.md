# Real-Time Contact Models for Struck, Plucked and Bowed String Synthesis: Formulation and Parameter Sensitivity

Shogo Kajiyama  
SEVENTHWELL  
HLJOMR research record I-088, 1 January 2027. Not peer reviewed.

[PDF](paper.en.pdf) · [日本語](README.ja.md) · [日本語PDF](paper.ja.pdf) · [Hammer contacts](contacts.csv) · [Other data and programs](../I-087/) · [Chart program](figures.py) · [Manifest](../I-088.sha256) · [Verify the evidence](../#verify-the-publication-history)

## Abstract

Physical modelling of string instruments depends on how the excitation is represented. This paper describes models that run during performance for the contact of a string with a piano hammer, a finger or plectrum, and a bow. The hammer model combines a power-law felt with rate-dependent loss, one bending mode of the shank and the residual motion of the string, and is solved implicitly at 384 kHz. The plucked-string model combines a prescribed force of finite release time, a modal string, a body described by low-frequency modes and a mean mobility, and an optional unilateral contact. The bowed-string model combines a digital waveguide at approximately 192 kHz, torsional waves and a friction law governed by a thermal state variable. The models were implemented for a grand piano, 14 plucked and 6 bowed instruments. Parameter sensitivity was examined in 2,353 simulations. At C4 and an impact velocity of 2 m/s, varying the shank compliance from zero to four times its nominal value changed the peak force from 24.0 to 16.3 N, whereas a sixteenfold variation in felt stiffness changed it from 19.7 to 22.9 N. In the bowed-string simulations, regular single-slip motion occurred in 57 of 63 cases when the bow force was 0.3 to 0.5 times a nominal upper limit and the bow speed was 0.06 to 0.24 m/s. The results characterize the models only. They have not been validated against measured instruments or by listening tests.

**Keywords:** physical modelling, sound synthesis, piano hammer, plucked string, bowed string, friction, modal synthesis, digital waveguide

## 1. Introduction

In a string instrument, the initial spectrum and much of the dynamic response are determined while the string is in contact with a hammer, a finger or a bow. Each contact is nonlinear. Its force depends on the motion of the string, and the string in turn responds to the force within the contact period. A synthesis method that prescribes the excitation in advance cannot represent, for example, a hammer striking a string that is already vibrating.

These mechanisms have been studied extensively. Hammer–string interaction has been simulated in the time domain [1, 2], the hysteresis of hammer felt has been modelled [3], and the influence of shank flexibility on piano sound has been investigated [4]. Complete piano models have also been reported [5]. For plucked strings, synthesis from measured body behaviour [6, 7], modal formulations [8] and models of distributed contact [9] are available. For bowed strings, Schelleng related the usable bow force to bow speed and position [10], and the thermal behaviour of rosin has led to friction laws that do not depend on sliding speed alone [11–13].

The present work does not propose a new physical law for any of these contacts. Its objectives are (i) to formulate the three contacts so that they can be computed during performance within a common structure, and (ii) to quantify how the contact in each model responds to its principal parameters. The second objective matters in practice because many of these parameters are not known for a given instrument and must be assigned by design.

## 2. Models

### 2.1 Common structure

Figure 1 summarizes the three signal paths. The hammer, the bow and the surface below a plucked string exert forces that depend on the motion of the string at each time step. The force of the finger or plectrum is prescribed and does not respond to the string. The bridge force of each string drives a body. The piano and the plucked strings are represented by modes, and the bowed string by a digital waveguide [14]. The principal symbols are listed in Table 1.

**(a)**

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/model-hammer.en.dark.svg"><img src="figures/model-hammer.en.light.svg" width="400" alt="Hammer and string: felt, shank with one bending mode, roller and the boundary layer at the string end."></picture>

**(b)**

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/model-pluck.en.dark.svg"><img src="figures/model-pluck.en.light.svg" width="400" alt="Plucked string: finger or plectrum, surface contact, body and sympathetic strings."></picture>

**(c)**

<picture><source media="(prefers-color-scheme: dark)" srcset="figures/model-bow.en.dark.svg"><img src="figures/model-bow.en.light.svg" width="400" alt="Bowed string: bow with thermal friction, transverse and torsional waves, and the player model that feeds back."></picture>

**Figure 1.** Contact models for (a) the piano hammer, (b) the plucked string and (c) the bowed string.

**Table 1.** Principal symbols.

| Symbol | Quantity | Unit |
| --- | --- | --- |
| $`f_n,\ \omega_n,\ \sigma_n`$ | Frequency, angular frequency and decay rate of string mode $`n`$ | Hz, rad/s, 1/s |
| $`L,\ T,\ \mu`$ | String length, tension and mass per unit length | m, N, kg/m |
| $`E,\ A,\ I`$ | Young's modulus, core area and second moment of area | Pa, m², m⁴ |
| $`B`$ | Inharmonicity coefficient | – |
| $`Z=\sqrt{T\mu}`$ | Characteristic impedance of a string | kg/s |
| $`\delta,\ K,\ p,\ \tau_f`$ | Felt compression, stiffness, exponent and loss time | m, N/mᵖ, –, s |
| $`m,\ M_s,\ \omega_s`$ | Hammer mass, and effective mass and angular frequency of the shank mode | kg, kg, rad/s |
| $`Y,\ \bar Y`$ | Driving-point mobility at the bridge and its mean value | s/kg |
| $`v_b,\ N,\ \beta`$ | Bow speed, bow force and relative bow–bridge distance | m/s, N, – |
| $`\Delta t`$ | Time step | s |

### 2.2 Piano hammer

The partials of the stiff string follow the relation given by Fletcher [15], here normalized to the sounding fundamental:

```math
f_n = n f_1\sqrt{\frac{1+Bn^2}{1+B}}. \qquad \text{(1)}
```

Bending stiffness produces a boundary layer of length $`\varepsilon=\sqrt{EI/T}`$ at each termination. With $`\lambda_n=n\pi\varepsilon/L`$, relative striking position $`\alpha`$ and hammer width $`w`$, the modal weight of the hammer force is

```math
g_n = \frac{\sin n\pi\alpha-\lambda_n\left(\cos n\pi\alpha-e^{-\alpha L/\varepsilon}\right)}{\sqrt{1+\lambda_n^2}}\;\frac{\sin(n\pi w/2L)}{n\pi w/2L}. \qquad \text{(2)}
```

The felt is represented by a power law with a loss term proportional to the rate of change of the elastic force:

```math
F_i=\max\left(0,\;K\left[\delta_i^{\,p}+\frac{\tau_f}{\Delta t}\left(\delta_i^{\,p}-\delta_{i-1}^{\,p}\right)\right]\right), \qquad \text{(3)}
```

where $`\tau_f=40`$ µs. At each step of $`\Delta t=1/384\,000`$ s, the hammer, shank and string are first advanced without contact force, which gives a predicted compression $`\delta_\mathrm{free}`$. The actual compression then satisfies

```math
\delta_i+C\,F_i(\delta_i)=\delta_\mathrm{free},\qquad C=\Delta t^2\left(\frac1m+\frac1{M_s}+\frac{4f_1}{N_sZ}\sum_n g_n^2\right), \qquad \text{(4)}
```

where $`N_s`$ is the number of strings per note. Equation (4) is solved with four Newton iterations. Because $`\delta_\mathrm{free}`$ includes the current displacement of the string, the contact depends on vibration remaining from earlier notes.

The shank is represented by a single bending mode at 430 to 534 Hz with a decay rate of 70 s⁻¹. Its effective mass $`M_s`$ is nominally 2.6 times the hammer mass. The mode is given an initial deflection, calculated from the acceleration of the hammer before escapement, so that the shank is still deflected at the moment of contact.

Three further effects are included. The mean-square slope of the string raises its tension and frequency [16], with an upper limit of 0.4%. In the bass, the square of the string force at the bridge, less its running mean, drives four longitudinal modes [17]. Strings of a unison are coupled through the bridge [18].

### 2.3 Plucked string and body

Each mode is advanced by an exact rotation with exponential decay. A pluck is represented by a prescribed force that rises to $`F_0`$ over 6 to 12 ms and is then released over a time $`t_r`$:

```math
F(t)=\frac{F_0}{2}\left(1+\cos\frac{\pi t}{t_r}\right),\qquad 0\le t<t_r. \qquad \text{(5)}
```

The decay rate of each partial is the sum of contributions from air, string material and the body. The body contribution is

```math
\sigma_{n,\mathrm{body}}=\frac TL\,\mathrm{Re}\,Y(x,\omega_n), \qquad \text{(6)}
```

where $`x`$ is the position of the string on the bridge. The body is described by a list of low-frequency modes and, above them, by a statistical series of modes. The amplitude of the series is set by the mean mobility, following the mean-value approach of Skudrzyk [19]:

```math
\mathrm{Re}\,Y(x,\omega)=\sum_m\phi_m^2(x)\frac{2\sigma_m\omega^2}{(\omega_m^2-\omega^2)^2+(2\sigma_m\omega)^2},\quad \phi_m(x)=\sqrt{\frac{4\,\Delta f\,\bar Y}{1+(\omega_mM_f\bar Y)^2}}\,\sqrt2\cos(\kappa_mx+\theta_m), \qquad \text{(7)}
```

where $`\Delta f`$ is the mean modal spacing, $`M_f`$ the mass of the bridge foot, and $`\kappa_m`$ and $`\theta_m`$ are random. The expression for $`\phi_m`$ applies to the statistical series, whose level is set by $`\bar Y`$. The listed modes, $`\Delta f`$, $`M_f`$ and the loss factors are also specified for each body. A wooden body and a membrane body such as that of the banjo [20, 21] differ in all of these values.

Instruments such as the sitar, biwa and shamisen include a surface at distance $`g`$ below the string at $`x_b`$. It exerts a unilateral force

```math
F_b=k\max\left(0,\,-g-\sum_nq_n\sin\frac{n\pi x_b}{L}\right), \qquad \text{(8)}
```

where $`q_n`$ is the displacement of mode $`n`$. The stiffness $`k`$ is bounded by the displacement that a unit force produces within one sample.

The motion of the string also raises its tension by $`T'=\frac{EA}{4}\sum_n(n\pi q_n/L)^2`$, smoothed over 6 ms, and its frequencies by the ratio $`T'/2T`$ [16].

### 2.4 Bowed string

Transverse waves $`a`$ and $`c`$ and torsional waves $`w_1`$ and $`w_2`$ arrive at the bowing point. The friction force is the force that would hold the string to the bow, limited by the friction coefficient $`\mu_f`$:

```math
F=\mathrm{clip}\left(\frac{v_b-(a+c)-(w_1+w_2)}{Y_s},\,-\mu_fN,\,\mu_fN\right),\qquad Y_s=\frac1{2Z}+\frac{0.16}{Z}. \qquad \text{(9)}
```

The friction coefficient depends on a state variable $`u`$ that represents the temperature of the rosin in units of velocity:

```math
\mu_f(u)=0.35+0.45\,e^{-u/0.1}+0.40\,e^{-u/0.01},\qquad \dot u=2\pi f_c\max\left(1,\frac f{f_p}\right)\left(|v|-u\right), \qquad \text{(10)}
```

where $`v`$ is the sliding velocity, $`f`$ the fundamental frequency and $`f_p`$ an instrument-dependent reference of 200 to 480 Hz. The rate $`f_c`$ is 2600 Hz during heating and 1100 Hz during cooling. The coefficients are design values. They were not fitted to measurements of rosin. In the complete instruments, the friction limit is also multiplied by $`1+gr`$, where $`r`$ is uniform white noise passed through a first-order low-pass filter at approximately 4 kHz and $`g`$ is 0.22 to 0.32. The resulting fluctuation of 3 to 5% root mean square represents irregularity of the bow hair.

The bow force is specified relative to a nominal upper limit of the form discussed by Schelleng [10]:

```math
N=\ell N_\mathrm{max},\qquad N_\mathrm{max}=\frac{2Zv_b}{0.8\,\beta}. \qquad \text{(11)}
```

In the synthesizer, $`v_b`$ is not taken below 0.05 m/s in this equation, so that soft notes retain sufficient force. At the start of a stroke, $`\ell`$ is increased by up to 35%, and this increase decays with a time constant of 50 ms.

### 2.5 Player model

Two feedback rules act on the bowed string. The first estimates the sounding pitch from the interval between successive captures of the string and adjusts the effective string length until the intended pitch is reached. The second reduces the bow force when captures repeatedly occur more than 7% later than the intended period. These rules represent actions of the player. They were not derived from observations of players.

## 3. Evaluation

The study is descriptive and exploratory. No hypotheses or acceptance criteria were registered in advance. All simulations used the source code of the synthesizer without modification.

**Hammer.** Felt stiffness, felt loss, shank compliance and hammer mass were varied one at a time over five factors, at three keys (C2, C4 and C6) and three impact velocities (0.8, 2 and 5 m/s). Shank compliance was varied by dividing $`M_s`$ at constant frequency, and hammer mass was varied with $`M_s`$ held constant. In a fifth series both masses were scaled together, which corresponds to a heavier hammer assembly. The initial deflection of the shank follows from both masses and therefore changed with them. To separate this effect, the shank compliance and hammer mass series were repeated with the initial deflection of the nominal condition. In total, 315 simulations were performed, in which the nominal condition was repeated for each series. The string was initially at rest. Contact duration was defined as the time between the first and last instants at which the force exceeded 2% of its peak. Within this interval, the numbers of times at which the force and the felt compression $`\delta`$ returned to zero were counted separately.

**Pluck.** The open G string of the classical guitar was plucked with 2 N on a rigid bridge, with 11 release times from 0.02 to 2 ms and five plucking positions (55 simulations). The outcome was the power above 2 kHz relative to the total. The stability of Equation (8) was examined in 63 further simulations at sampling rates from 16 to 192 kHz, clearances from 4 µm to 0.3 mm and forces from 0.5 to 10 N.

**Bow.** Open strings (violin D4 and E5, cello C2) were bowed at constant speed and force on a rigid bridge, without the player model and without the random factor in the friction limit. Two maps were calculated for each string, one of force against speed at $`\beta=0.12`$ and one of force against position at $`v_b=0.15`$ m/s. Each map contains 16 × 20 conditions, giving 1,920 simulations. After 1.0 s of settling, slips were counted for 0.5 s. A slip was counted when the string was captured again, so that permanent sticking and permanent sliding both gave a count of zero. Releases shorter than 5% of the period were ignored. A condition was classified as *single slip* when the mean number of slips per period was within 10% of one and at least 90% of the intervals between slips were within 10% of the period.

**Complete instruments.** Every key of the 20 plucked and bowed instruments was synthesized at two dynamic levels, and its deviation from equal temperament was measured. In addition, 24 short pieces were rendered with these models and with the previous versions of the same instruments. Both sets were scored with a pretrained audio classifier, the Audio Spectrogram Transformer [22]. Because the scores were also consulted while parameter values were being chosen, they are not independent evidence of quality.

## 4. Results

### 4.1 Hammer–string contact

Figure 2 shows the contact force at C4. Increasing the impact velocity from 0.8 to 5 m/s raised the peak force from 7.7 to 59.0 N and shortened the contact from 2.48 to 2.04 ms.

<img src="figures/hammer.en.svg" width="860" alt="Three charts for C4. Contact force over time at 0.8, 2 and 5 m/s, then peak force and contact duration against the scale factor of felt stiffness, felt loss, shank compliance and hammer mass. Hammer mass has the steepest curves.">

**Figure 2.** Hammer–string contact at C4. (a) Contact force at three impact velocities. (b) Peak force and (c) contact duration at 2 m/s when one parameter is scaled. Open symbols denote a factor of zero.

Table 2 gives the relative changes at 2 m/s. Hammer mass had the largest effect on peak force at all three keys. Shank compliance had a larger effect than felt stiffness at C4 and C6, and a comparable effect at C2. At C6, the highest felt loss, shank compliance and hammer mass each more than doubled the contact duration. With the initial deflection fixed, the changes in peak force and contact duration differed from those in Table 2 by at most 2 percentage points. In 13 of the 315 simulations the force fell below 2% of its peak and rose again during contact. In 7 of these it reached zero. In 6 of the 7, the felt loss cancelled the elastic force while the compression $`\delta`$ remained positive. In the remaining one, with the highest felt loss at C6 and 5 m/s, the compression also returned to zero twice. The hammer finally left the string in every simulation, with contact durations from 0.46 to 5.19 ms.

**Table 2.** Change in peak force and contact duration relative to the nominal condition at 2 m/s, for the lowest and highest factor of each parameter. Hammer mass was varied at constant shank mass. The initial deflection of the shank follows from the two masses.

| Parameter | Factor | C2: force | C2: duration | C4: force | C4: duration | C6: force | C6: duration |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Felt stiffness | 0.25 | −16% | +15% | −7% | +9% | −10% | +45% |
|  | 4 | +17% | −11% | +8% | −6% | +8% | −15% |
| Felt loss | 0 | +9% | 0% | +8% | 0% | +7% | −1% |
|  | 4 | −14% | −2% | −5% | −3% | −6% | +107% |
| Shank compliance | 0 | +12% | +10% | +13% | −12% | +21% | −1% |
|  | 4 | −24% | −2% | −23% | +14% | −33% | +139% |
| Hammer mass | 0.5 | −23% | −35% | −33% | −25% | −30% | −25% |
|  | 2 | +22% | +51% | +47% | +29% | +35% | +147% |
| Hammer and shank mass | 0.5 | −29% | −18% | −36% | −16% | −37% | −26% |
|  | 2 | +31% | +47% | +55% | +25% | +56% | +53% |

The nominal values are 22.1 N and 3.09 ms at C2, 21.3 N and 2.20 ms at C4, and 39.1 N and 0.79 ms at C6.

### 4.2 Release time and body mobility

The relative power above 2 kHz was almost independent of release time below 0.2 ms (Figure 3a). At the plucking position of 0.154, it fell from −37.4 dB at 0.02 ms to −39.4 dB at 0.2 ms, −50.6 dB at 0.5 ms and −79.1 dB at 2 ms. Of the 63 stability simulations, 7 had no contact: at the clearance of 0.3 mm and 0.5 N, the string did not reach the surface at any sampling rate. In the 56 simulations with contact, the bridge force had decayed by 0.9 s to at most 14% of its root-mean-square value at 0.1 s. No growth was observed.

<img src="figures/body.en.svg" width="860" alt="Left: power above 2 kHz against release time for five plucking points, level up to 0.2 ms and then falling. Right: mobility of a banjo and a classical guitar against frequency. The banjo is higher on average from 200 Hz to 3 kHz.">

**Figure 3.** (a) Power above 2 kHz relative to the total as a function of release time. (b) Real part of the driving-point mobility calculated for the banjo and the classical guitar.

Between 200 Hz and 3 kHz, the geometric mean of $`\mathrm{Re}\,Y`$ was 0.0146 s/kg for the banjo and 0.0055 s/kg for the guitar (Figure 3b), a ratio of 2.6. Below 200 Hz the relation was reversed. By Equation (6), the same string would lose energy to the body more rapidly on the banjo within the higher range.

### 4.3 Bowed-string regimes

Figure 4 compares two relative bow forces on the violin D4 string. At $`\ell=0.4`$ one slip occurred per period of 3.4 ms. At $`\ell=0.12`$ an additional, smaller slip appeared between the main slips.

<img src="figures/motion.en.svg" width="860" alt="Sliding speed over time. At a relative force of 0.4 one slip occurs per period. At 0.12 a smaller slip appears between the main slips.">

**Figure 4.** Sliding speed at the bowing point, violin D4, for two values of the relative bow force $`\ell`$.

The single-slip region narrowed as the bow approached the bridge and, in these simulations, as the bow speed increased (Figure 5). Its extent depended on the string. For the seven bow speeds between 0.06 and 0.24 m/s, single slip was most frequent at relative forces from 0.3 to 0.5, where it occurred in 57 of 63 conditions (Table 3).

<img src="figures/map.en.svg" width="860" alt="Six maps of relative bow force against bow speed and bow position for violin D4, violin E5 and cello C2. Blue squares mark single slip, mostly between 0.3 and 0.5 of the limit.">

**Figure 5.** Oscillation regimes of the bowed string. (a–c) Bow force against bow speed at $`\beta=0.12`$. (d–f) Bow force against bow position at $`v_b=0.15`$ m/s. The grey band marks $`0.3\le\ell\le0.5`$. The green line is the setting used in the synthesizer from soft to loud, excluding the increase at the start of a stroke. It is drawn at $`\beta=0.12`$, whereas the synthesizer moves the bow from $`\beta=0.13`$ to 0.10 (violin) or 0.095 (cello) with increasing loudness.

**Table 3.** Number of single-slip conditions for the seven bow speeds between 0.06 and 0.24 m/s at $`\beta=0.12`$.

| Relative bow force $`\ell`$ | Violin D4 | Violin E5 | Cello C2 |
| --- | --- | --- | --- |
| 0.05–0.15 | 10/35 | 16/35 | 0/35 |
| 0.15–0.3 | 12/21 | 21/21 | 2/21 |
| 0.3–0.5 | 17/21 | 21/21 | 19/21 |
| 0.5–0.8 | 1/14 | 2/14 | 6/14 |
| > 0.8 | 0/42 | 0/42 | 1/42 |

The force used by the synthesizer for the violin lies between $`\ell=0.53`$ and 0.78, above the most reliable range. For the cello it lies between 0.38 and 0.55, within or close to it. This range includes the lower limit of 0.05 m/s described in Section 2.4, which raises $`\ell`$ to 0.46 at the softest level. These comparisons apply to $`\beta=0.12`$. In loud playing the synthesizer bows closer to the bridge, where the single-slip region is narrower. On the cello at 0.15 m/s, single slip occurred at 4 of 20 relative forces at $`\beta=0.123`$, but only at $`\ell=0.39`$ at $`\beta=0.093`$. The loud cello setting, with $`\ell=0.55`$ and $`\beta=0.095`$, therefore probably lies outside the single-slip region.

### 4.4 Complete instruments

At the lower dynamic level, at most one key per instrument deviated by more than 10 cents from equal temperament. At the higher level, up to 11 of 39 keys did so on the sitar and up to 2 of 40 on the double bass. For the plucked instruments, part of this deviation is expected from tension modulation, and it was not separated from tuning error. The bowed-string model contains no tension modulation, and the cause of the deviation on the double bass was not identified. The computational load was 7–12% of one processor core for the piano, 4–18% for plucked and 4–10% for bowed instruments. The processor model was not recorded.

The mean classifier score changed from 0.52 to 0.55 for the piano pieces, from 0.11 to 0.29 for the plucked instruments and from 0.37 to 0.45 for the bowed instruments. The score decreased in 7 of the 24 pieces: two piano pieces, the oud, shamisen, zither, violin and viola.

## 5. Discussion

Within the ranges examined, the flexibility of the shank influenced the peak hammer force more strongly than the felt stiffness did at C4 and C6. This suggests that a rigid-hammer model whose felt stiffness is adjusted to match a desired peak force may compensate for a missing mechanical degree of freedom. The present simulations cannot show whether this occurs in real pianos. The ranges of the parameters also differ, so the comparison applies to the stated factors and is not a general ranking of importance.

The effect of release time is consistent with the spectrum of Equation (5). A release that is short relative to the period of the partials considered acts as an instantaneous release. For the timbre above 2 kHz, release times below approximately 0.2 ms are therefore interchangeable in this model.

The narrowing of the single-slip region near the bridge agrees qualitatively with the limits described by Schelleng [10]. Its narrowing with increasing bow speed is a property of the present friction law and parameters and should not be generalized. The violin setting lies above the most reliable range. This may contribute to the noise audible at the start of its notes, but the hypothesis was not tested in the complete instrument, where the compliant bridge and the player model will shift the limits.

### Limitations

First, no result was compared with measurements on real instruments, and no listening test was conducted. Agreement with physical instruments and perceived quality are therefore unknown. Second, most dimensions, resonances and friction coefficients are design values. Exceptions are the string data and body characteristics of the banjo [23], three resonances of the shamisen [24] and the string tensions of the classical guitar. Third, parameters were varied one at a time, so interactions were not examined. Fourth, the bow maps apply to open strings on a rigid bridge with a uniform friction limit. Near the boundaries, the classification can change with floating-point rounding on another processor. Fifth, the force of the pluck does not respond to the string, and the contact of the finger with a string that is already vibrating is approximated by a fixed damping during the first 4 ms of the new pluck. Sixth, the classifier scores are not independent of parameter selection.

## 6. Conclusion

Three contact models for struck, plucked and bowed strings were formulated for computation during performance and implemented for 21 instruments. In the simulations, shank compliance affected the peak hammer force more than felt stiffness in the middle and upper registers, release times below 0.2 ms had little effect on the spectrum above 2 kHz, and single-slip bowing was most frequent at 0.3 to 0.5 times the nominal force limit. Comparison with measured instruments and controlled listening tests are required before conclusions can be drawn about realism.

## Data and code availability

The source code, simulation programs and numerical data are publicly available under the Apache License 2.0 in the HLJOMR repository, https://github.com/kajisho5/hljomr, as records I-086, I-087 and I-088. The simulations were performed on Linux (x86-64) with Rust 1.100.1. No audio recordings were used in the synthesis.

## Use of artificial intelligence

An AI coding assistant (Claude Code, Anthropic) was used to write the software, run the simulations and draft this manuscript. Scientific Agent Skills [25] was used as guidance for citation and reporting.

## Note on sources

Bibliographic data were checked against Crossref and OpenAlex. Of the journal and conference papers cited for the physical models, only abstracts or titles were consulted, as listed in record I-087. Statements about them are limited accordingly. The author of the shamisen thesis [24] is given as on its title page. The cover sheet added by the repository shows a different name.

## References

1. A. Chaigne and A. Askenfelt, “Numerical simulations of piano strings. I. A physical model for a struck string using finite difference methods,” *J. Acoust. Soc. Am.* **95**(2), 1112–1118 (1994). https://doi.org/10.1121/1.408459
2. A. Chaigne and A. Askenfelt, “Numerical simulations of piano strings. II. Comparisons with measurements and systematic exploration of some hammer-string parameters,” *J. Acoust. Soc. Am.* **95**(3), 1631–1640 (1994). https://doi.org/10.1121/1.408549
3. A. Stulov, “Hysteretic model of the grand piano hammer felt,” *J. Acoust. Soc. Am.* **97**(4), 2577–2585 (1995). https://doi.org/10.1121/1.411912
4. J. Chabassier and M. Duruflé, “Energy based simulation of a Timoshenko beam in non-forced rotation. Influence of the piano hammer shank flexibility on the sound,” *J. Sound Vib.* **333**(26), 7198–7215 (2014). https://doi.org/10.1016/j.jsv.2014.08.017
5. J. Chabassier, A. Chaigne, and P. Joly, “Modeling and simulation of a grand piano,” *J. Acoust. Soc. Am.* **134**(1), 648–665 (2013). https://doi.org/10.1121/1.4809649
6. J. Woodhouse, “On the synthesis of guitar plucks,” *Acta Acust. united Acust.* **90**, 928–944 (2004).
7. J. Woodhouse, “Plucked guitar transients: Comparison of measurements and synthesis,” *Acta Acust. united Acust.* **90**, 945–965 (2004). An erratum was published in 2005.
8. V. Debut and J. Antunes, “Physical synthesis of six-string guitar plucks using the Udwadia-Kalaba modal formulation,” *J. Acoust. Soc. Am.* **148**(2), 575–587 (2020). https://doi.org/10.1121/10.0001635
9. M. van Walstijn and J. Bridges, “Simulation of distributed contact in string instruments: A modal expansion approach,” in *Proc. 24th European Signal Processing Conference (EUSIPCO)*, 1023–1027 (2016). https://doi.org/10.1109/EUSIPCO.2016.7760403
10. J. C. Schelleng, “The bowed string and the player,” *J. Acoust. Soc. Am.* **53**(1), 26–41 (1973). https://doi.org/10.1121/1.1913322
11. J. H. Smith and J. Woodhouse, “The tribology of rosin,” *J. Mech. Phys. Solids* **48**(8), 1633–1681 (2000). https://doi.org/10.1016/S0022-5096(99)00067-8
12. P. M. Galluzzo, J. Woodhouse, and H. Mansour, “Assessing friction laws for simulating bowed-string motion,” *Acta Acust. united Acust.* **103**(6), 1080–1099 (2017). https://doi.org/10.3813/AAA.919136
13. M. van Walstijn, V. Chatziioannou, A. Lampis, and E. Matusiak, “A thermal elasto-plastic friction model for bowed-string simulation,” *Acta Acust.* **10**, 47 (2026). https://doi.org/10.1051/aacus/2026042
14. J. O. Smith, “Physical modeling using digital waveguides,” *Comput. Music J.* **16**(4), 74 (1992). https://doi.org/10.2307/3680470
15. H. Fletcher, “Normal vibration frequencies of a stiff piano string,” *J. Acoust. Soc. Am.* **36**(1), 203–209 (1964). https://doi.org/10.1121/1.1918933
16. T. Tolonen, V. Välimäki, and M. Karjalainen, “Modeling of tension modulation nonlinearity in plucked strings,” *IEEE Trans. Speech Audio Process.* **8**(3), 300–310 (2000). https://doi.org/10.1109/89.841212
17. B. Bank and L. Sujbert, “Generation of longitudinal vibrations in piano strings: From physics to sound synthesis,” *J. Acoust. Soc. Am.* **117**(4), 2268–2278 (2005). https://doi.org/10.1121/1.1868212
18. G. Weinreich, “Coupled piano strings,” *J. Acoust. Soc. Am.* **62**(6), 1474–1484 (1977). https://doi.org/10.1121/1.381677
19. E. Skudrzyk, “The mean-value method of predicting the dynamic response of complex vibrators,” *J. Acoust. Soc. Am.* **67**(4), 1105–1135 (1980). https://doi.org/10.1121/1.384169
20. J. Woodhouse, D. Politzer, and H. Mansour, “Acoustics of the banjo: measurements and sound synthesis,” *Acta Acust.* **5**, 15 (2021). https://doi.org/10.1051/aacus/2021009
21. J. Woodhouse, D. Politzer, and H. Mansour, “Acoustics of the banjo: theoretical and numerical modelling,” *Acta Acust.* **5**, 16 (2021). https://doi.org/10.1051/aacus/2021008
22. Y. Gong, Y.-A. Chung, and J. Glass, “AST: Audio Spectrogram Transformer,” in *Proc. Interspeech 2021*, 571–575 (2021). https://doi.org/10.21437/Interspeech.2021-698
23. Euphonics, Section 5.5, “An extreme case: the banjo.” https://euphonics.org/5-4-an-extreme-case-the-banjo/ (accessed 1 January 2027).
24. K. Kokubun, “Shamisen no shindō to onkyō” [Vibration and sound of the shamisen], Master’s thesis, Hosei University (2012), in Japanese. https://hosei.ecats-library.jp/da/repository/00008389/
25. T. Kassis, V. Agarwal, Y. He, D. Patel, and A. M. Brueckner, “Scientific Agent Skills: A library of procedural knowledge for research agents,” arXiv:2609.00065 (2026). https://doi.org/10.48550/arXiv.2609.00065

## About this record

This paper restates [I-086](../I-086/) and [I-087](../I-087/) in the form of a scientific article. The sound has not changed. Review against the source code led to one new calculation and seven corrections to I-087.

- **Hammer mass.** In I-087 the shank mass changed together with the hammer mass. Here the two are separated. [contacts.csv](contacts.csv) holds 315 blows, of which 180 reproduce I-087. It also counts how often the force and the felt compression return to zero during contact, and shows what the starting bend of the shank contributes.
- **Buzz runs.** I-087 tested 63 buzz settings for growth. In 7 of them the string never reached the surface, so 56 had contact.
- **Bow map.** I-087 did not say that its map leaves out the random unevenness of the grip.
- **No slip.** The dots marked “No slip” in the I-087 map also include strings that slide all the time, which happens with a fast and very light bow.
- **Uneven grip.** I-087 called it slow and up to about 30%. It is noise up to about 4 kHz, and its typical size is 3 to 5%.
- **Cello setting.** The green line in the I-087 map leaves out a lower limit of 0.05 m/s on the bow speed used to set the force. The softest cello notes are played at 0.46 of the limit, not 0.36. The line is also drawn at one bow position, while the synthesizer bows closer to the bridge in loud playing. Loud cello notes therefore probably leave the blue region, although I-087 said that they stay in or near it.
- **Body.** I-087 said that one number sets how strongly a wooden or skin body takes energy. The listed modes, spacing, losses and bridge-foot mass differ as well.

```sh
cargo run --release --locked --offline --manifest-path docs/disclosure/I-088/contacts/Cargo.toml > contacts.csv
cmp contacts.csv docs/disclosure/I-088/contacts.csv
```

To draw the charts again, run `python3 docs/disclosure/I-088/figures.py OUT` from the repository root. The programs that produced the other data are described in [I-087](../I-087/#run-it-again). The PDF files contain the same text as these pages, without this section. The scripts that set the pages and draw Figure 1 are not included.

We make no claim of novelty, patentability or freedom to operate. The text, figures and program are covered by the repository's [Apache License 2.0](../../../LICENSE). To withdraw the record, remove its links under a new study number.

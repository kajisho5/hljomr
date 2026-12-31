# Patent and literature review

[Design index](README.md) · [Test protocol](protocol.md) · 31 December 2026 JST

## Scope

We examined a selected set of 19 US grants, following citations in the Smith, Yamaha and related tone-synthesis literature and checking recent entries in the [Yamaha assignee index](https://patents.justia.com/assignee/yamaha-corporation). We read the specified claims in the grants, using text extraction or OCR for scanned pages. The original PDF controls. The following are short technical summaries of selected elements. They omit limitations. The comparison questions are our own.

This is a first technical screen for the 100 designs. A mapping indicates a relevant comparison, sometimes a contrasting hardware implementation. It does not establish a claim match, novelty, enforceability or freedom to operate. We did not complete a jurisdiction-by-jurisdiction search. J-PlatPat returned a maintenance page and the Google Patents query did not return usable results. Before commercial adoption, search the [Japanese register](https://www.j-platpat.inpit.go.jp/), [Espacenet](https://worldwide.espacenet.com/), [PATENTSCOPE](https://patentscope.wipo.int/) and [USPTO](https://ppubs.uspto.gov/) using the mechanism, instrument name, family and latest classification. Check live claims, dates, continuations, legal events and territory with a qualified professional. A software license does not clear third-party rights.

Start with G10H and combine “physical model” or “musical tone synthesis” with terms such as “sympathetic string”, “reed pressure”, “bore”, “collision”, “damper” and “guided wave”. Expand to G10D, G10F, G10G, G10C and G10K as appropriate. For Japan try 楽音合成, 物理モデル, 共鳴弦, 簧, 管体, 打撃 and 消音. Include specialist terms from each proposed experiment, such as jawari, sawari and syahi. For the keyboard transition grant, PCT/JP2021/040722 is a family search lead.

## Selected claims

### US5290969

[US 5290969 · grant 1994-03-01 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US5290969.pdf)

Simultaneous excitation of multiple loops with potentially unequal delays, using operating data and feedback from at least one loop.

**Design review** — Several pitched elements can exchange energy. Trace the work received by each passive element before attributing any change to coupling.

### US5286915

[US 5286915 · grant 1994-02-15 · claims 1, 7–8](https://patentimages.storage.googleapis.com/pdfs/US5286915.pdf)

A performer-operated control with acceleration sensing and integration to velocity. Dependent claims add a string loop, excitation and position integration.

**Design review** — Supply the hammer trajectory as test data. Keep acquisition hardware separate from the simulation.

### US5777255

[US 5777255 · grant 1998-07-07 · claims 1–2](https://patentimages.storage.googleapis.com/pdfs/US5777255.pdf)

A resonator-dependent excitation pulse passes through a trigger-dependent filter into a filtered delay-line model. A dependent claim uses collision velocity.

**Design review** — Resolve force during contact and log mechanical work. Compare against a fixed impulse at equal energy.

### US5512705

[US 5512705 · grant 1996-04-30 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US5512705.pdf)

A reciprocating vibration loop uses delay-period memory and delay-ratio memory to partition delay according to pitch and excitation location.

**Design review** — Distinguish a moving contact force from reading an already computed vibration at another location.

### US4649783

[US 4649783 · grant 1987-03-17 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US4649783.pdf)

Cyclic storage initialized at least partly randomly, combination of delayed values and selected write-back at a pitch-independent readout rate.

**Design review** — Compare deterministic initial displacement with subsequent energy transfer. Do not count a different noise seed as a change in mechanism.

### US5587548

[US 5587548 · grant 1996-12-24 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US5587548.pdf)

A pitch-related filtered delay loop is excited using one part of a resonator response. Another part acts on the output.

**Design review** — Compare two-way loading with the same resonator applied only after synthesis.

### US5781461

[US 5781461 · grant 1998-07-14 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US5781461.pdf)

Two delay readers, a crossfade and controller coordinate a legato transition between positions.

**Design review** — Track the continuity of stored displacement and velocity during changes in geometry.

### US5403969

[US 5403969 · grant 1995-04-04 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US5403969.pdf)

Key-on and key-off plus other performance data select different filter coefficients in a driven feedback loop.

**Design review** — Test a continuous damper force with intermediate contact states and measure residual vibration.

### US5286913

[US 5286913 · grant 1994-02-15 · claims 1–2](https://patentimages.storage.googleapis.com/pdfs/US5286913.pdf)

Player variation controls a time-varying loop filter. Excitation also responds to delayed output. Claim 2 includes lip or mouth sensing.

**Design review** — Distinguish a prescribed filter sweep from a pressure or impedance change at the source.

### US6284965

[US 6284965 · grant 2001-09-04 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US6284965.pdf)

An acoustic tube uses a pitch-related filtered delay loop and an IIR response truncated after a predetermined sample count.

**Design review** — Measure inlet pressure and outgoing power separately. For the proposed modal loads use stable poles and retain the tail.

### US5192825

[US 5192825 · grant 1993-03-09 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US5192825.pdf)

Noise independent of performance information is combined inside a delay loop whose return contributes to excitation.

**Design review** — Remove the noise term and test whether pressure feedback alone still explains onset or decay.

### US5157216

[US 5157216 · grant 1992-10-20 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US5157216.pdf)

A deterministic component is combined with periodically gated high-frequency noise synchronized to pitch.

**Design review** — Log physical event times. Compare their interval distribution with a periodic gate.

### US5578780

[US 5578780 · grant 1996-11-26 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US5578780.pdf)

Detected and designated pitch drive real-time delay correction from an initial delay.

**Design review** — Measure pitch without closing a tuning correction loop around the candidate.

### US4984276

[US 4984276 · grant 1991-01-08 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US4984276.pdf)

Digital reverberation through lossy paired delay paths and scattering at junctions, including a junction with at least three ends.

**Design review** — Keep the radiation and room paths separate. A branched acoustic model alone is not the entire claim.

### US5317104

[US 5317104 · grant 1994-05-31 · claim 1](https://patentimages.storage.googleapis.com/pdfs/US5317104.pdf)

Noise is split into bands, tapered with decaying and constant portions, recombined and spatially convolved with a dry signal.

**Design review** — Check the decay before adding a room response. Do not credit the hall with energy transfer inside the instrument.

### US12770606

[US 12770606 · grant 2026-10-20 · claim 1](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12770606)

Binaural and transaural processing of reverberation feeds a dipole loudspeaker alongside a separate direct speaker.

**Design review** — Test at the dry radiation ports. Revisit the speaker chain if a physical playback system is added.

### US12793682

[US 12793682 · grant 2026-11-10 · claim 10](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12793682)

A percussion kit mounts an actuator externally across a gap from the vibrating surface and drives it with an electrical signal representing percussion performance sound.

**Design review** — A numerical contact patch does not describe this hardware. Recheck when integrating actuators.

### US12802668

[US 12802668 · grant 2026-11-17 · claim 1](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12802668)

A physical reed uses laminated plastic sheets with a specified stretch direction, elastic anisotropy and longitudinal alignment.

**Design review** — A scalar or distributed compliance model does not specify how to manufacture a laminate. Separate reed construction from the flow solver.

### US12818870

[US 12818870 · grant 2026-12-01 · claim 1](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12818870)

The duration of a first operation affects a following pitch transition between operators, with a longer first operation giving a longer transition.

**Design review** — Hold the physical trajectory fixed while varying preceding dwell. Check whether any history effect comes from stored state or a programmed glide.

## Technical reading

Julius O. Smith III, *Physical Audio Signal Processing*. These sections provide background models. Where a section describes a different instrument, it supplies an analogy only. For example a single-reed valve does not by itself predict two-blade contact or free-reed oscillation.

- [Digital Waveguide Bowed String](https://www.dsprelated.com/freebooks/pasp/Digital_Waveguide_Bowed_String.html) — Incident waves on the two sides of the bow and nonlinear interaction.
- [Ideal Plucked String](https://www.dsprelated.com/freebooks/pasp/Ideal_Plucked_String.html) — Dependence of modal excitation on pluck position.
- [Two Resonance Guitar Bridge](https://www.dsprelated.com/freebooks/pasp/Two_Resonance_Guitar_Bridge.html) — Mechanical bridge admittance with two resonances.
- [Electric Guitars](https://www.dsprelated.com/freebooks/pasp/Electric_Guitars.html) — Spatial pickup response and string motion.
- [Piano Hammer Modeling](https://www.dsprelated.com/freebooks/pasp/Piano_Hammer_Modeling.html) — Compliant hammer contact.
- [Coupled Piano Strings](https://www.dsprelated.com/freebooks/pasp/Coupled_Piano_Strings.html) — Interaction of strings on a common bridge.
- [Flutes Recorders Pipe Organs](https://www.dsprelated.com/freebooks/pasp/Flutes_Recorders_Pipe_Organs.html) — Transport from a jet to an edge.
- [Single Reed Instruments](https://www.dsprelated.com/freebooks/pasp/Single_Reed_Instruments.html) — Aperture and pressure feedback in reed excitation.
- [Brasses](https://www.dsprelated.com/freebooks/pasp/Brasses.html) — Lip vibration, mouthpiece and horn loading.
- [Percussion Instruments](https://www.dsprelated.com/freebooks/pasp/Percussion_Instruments.html) — Parameterized impact and resonant response.
- [State Space Modal Synthesis](https://www.dsprelated.com/freebooks/pasp/State_Space_Modal_Synthesis.html) — Modal realization with multiple inputs and outputs.

### Distributed contact

Bilbao, Torin and Chatziioannou, [Numerical Modeling of Collisions in Musical Instruments](https://arxiv.org/abs/1405.2589), sections 2 and 4–8. Energy-based contact, a beating reed, a string against a distributed barrier including sitar, a mallet on a membrane and snare wires interacting with a drum are documented precedents. Neither a contact potential nor a coupled snare alone is a defensible novelty claim. Compare the clearance, routing and time-resolved observations in the proposed trials against those precedents.

The [grant inventory](grants.csv) records the exact PDFs inspected. A fresh PDF served by a dynamically generated endpoint can have a different timestamp and digest. Search by publication number and check the claims in the official record.

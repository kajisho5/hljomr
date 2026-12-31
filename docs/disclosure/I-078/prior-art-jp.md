# Japanese patent review

[I-078](README.md) · [Families](families.csv) · [Pages read](grants.csv) · [Sources and search log](sources.md) · 1 January 2027 JST

## Scope

This page extends the [US review in I-074](../I-074/prior-art.md) to Japan. It starts from the same 19 US grants and adds Japanese grants published since 2020. We read the listed claims in Japanese on Google Patents pages. The official gazette controls. The summaries are short, cover selected elements and omit limitations. The comparison questions are our own.

A mapping indicates a relevant comparison. It does not establish a claim match, novelty, enforceability or freedom to operate. We did not check the Japanese register, so nothing here states whether a right is in force. Dates marked “gazette” are the publication dates of the patent gazette, not registration dates. Check live claims, dates, appeals and legal events with a qualified professional before commercial adoption.

Twelve of the 19 US grants have a Japanese family publication and one more has a Japanese priority application. Nine families include a grant, with ten grant numbers in total. We read claims from nine of those numbers, from one examined publication and from two unexamined applications. An examined publication (特公平) was issued for opposition before registration under the system used until 1996. The B2 code on it does not show that a patent was registered. The [search log](sources.md) lists the sources that failed.

## Families of the 19 US grants

### US5290969 family

[JP H07-92668 B2 · examined gazette 1995-10-09 · claims 1–3](https://patents.google.com/patent/JPH0792668B2/ja) · 楽音合成装置

Several loops with different delay times receive one nonlinearly changed signal. The signal sent to the loops is accumulated, combined with the signal taken from them and returned to the nonlinear stage. The circulating signals are the sound. We did not confirm registration. Claim 2 allows the loops to differ in delay or filter response. Claim 3 adds a choice of which loops receive the nonlinear output.

**Design review** — Several strings that meet at one bridge or one exciter also share a return signal. Record whether the shared path is a force balance at a contact or an accumulated sum fed to a table.

### US5286915 family

[JP 3149452 B2 · gazette 2001-03-26 · claims 1–3](https://patents.google.com/patent/JP3149452B2/ja) · 電子楽器

A performer-operated control senses acceleration. Its negative part forms a signal corresponding to mechanical noise. Claim 2 integrates the positive part to a velocity, synthesizes the tone from it and mixes both. Claim 3 feeds the velocity to a closed delay loop. These claims differ from the US claims in the family, which centre on integration to velocity.

**Design review** — I-076 adds key-bottom and damper noise from shaped pseudo-random numbers started by note data. It senses no acceleration. Repeat the comparison if a controller with an acceleration signal is supported.

### US5512705 family

[JP 2591198 B2 · gazette 1997-03-19 · claim 1](https://patents.google.com/patent/JP2591198B2/ja) · 電子楽器

At least two variable delays form a loop. Excitation enters at their inputs. Pitch information controls both the sum of the delays and their ratio.

**Design review** — The [bowed-string model](../../../shared/voices/src/bow.rs) in the 98-instrument engine already splits one string into two delay lines at the bow point. Pitch sets their sum, while the ratio is a constant of each instrument. The [violin engine](../../../instruments/violin/src/lib.rs) also uses two lines. It holds the bridge side at the contact distance and changes the finger side with pitch, so both the sum and the ratio follow pitch. Compare the violin engine first. In models that sum modes, position enters as a mode-shape weight instead.

### US5587548 family

[JP 3226255 B2 · gazette 2001-11-05 · claims 1–3 of 43](https://patents.google.com/patent/JP3226255B2/ja) · 楽音合成システム

A filtered delay loop tuned to the pitch is excited by a signal containing the response of the resonant body. Claim 2 divides the body response between the excitation and a filter after the loop. Claim 3 reads the response from a table when a note is triggered.

[JP 3979623 B2 · gazette 2007-09-19 · claim 1](https://patents.google.com/patent/JP3979623B2/ja) · 楽音合成システム

Two excitation signals are produced. The first drives a delay loop that runs at a lower sample rate than the second. The loop output is brought to the higher rate and added to the second signal.

**Design review** — The body in [I-076](../I-076/) and [I-077](../I-077/) is applied after the strings. Compare that arrangement with a body response placed in the excitation, and with a two-way load. Note any stage that runs at a reduced rate.

### US5403969 family

[JP 2629418 B2 · gazette 1997-07-09 · claims 1–2](https://patents.google.com/patent/JP2629418B2/ja) · 楽音合成装置

The filter in a driven loop is set separately at the start and end of a tone, then changes with the time elapsed since each. Claim 2 lets touch affect the change.

**Design review** — A damper that lands over time also changes loss after release. Distinguish a contact force that depends on felt position from a filter that follows elapsed time.

### US5286913 family

[JP 2508340 B2 · gazette 1996-06-19 · claim 1](https://patents.google.com/patent/JP2508340B2/ja) · 楽音波形信号形成装置

A delay loop contains a filter that cuts a frequency band. The loop output is combined with an excitation signal and returned to the loop. The excitation signal also controls the frequency response of the filter.

**Design review** — A model in which breath or bow force changes the loss of the vibrating element makes a similar connection. State which quantity the force changes and whether it follows from the contact.

### US5192825 family

[JP 2504183 B2 · gazette 1996-06-05 · claim 1](https://patents.google.com/patent/JP2504183B2/ja) · 楽音合成装置

An excitation signal circulates in a delay loop. The circulating signal controls a noise signal, and that noise modulates the signal at a chosen point inside the loop.

**Design review** — The [wind model](../../../shared/voices/src/pipe.rs) in the 98-instrument engine already has noise inside a feedback path. The oscillator signal scales the flow noise, the flow drives the bore resonances and their pressure returns to the flow. It uses resonances and no delay line. The [bow model](../../../shared/voices/src/bow.rs) also adds noise to the slip force inside its delay lines. Compare both with the claim. In [I-077](../../../shared/keisan/src/cycle.rs) the tone waveform can scale the added breath noise, but nothing returns to a loop.

### US12818870 family

[JP 7619374 B2 · gazette 2025-01-22 · claims 1–2 of 17](https://patents.google.com/patent/JP7619374B2/ja) · 信号生成装置、電子楽器、電子鍵盤装置、電子機器、信号生成方法およびプログラム

The duration of a first key operation controls the time taken to move from its pitch to the next. Claim 1 returns to the time used without this control when the duration is shorter than a set value. Claim 2 also requires a set number of alternations between the two keys. This is the family of PCT/JP2021/040722, the search lead left by I-074.

**Design review** — The calculated instruments have no programmed glide between keys. Repeat this comparison before adding legato or portamento.

### US12793682 family

[JP 7697198 B2 · gazette 2025-06-24 · claim 1](https://patents.google.com/patent/JP7697198B2/ja) · 打楽器駆動装置

A cone-shaped loudspeaker is fixed outside a percussion instrument with a gap to its vibrating surface. Compressed air in the gap acts as a spring and drives that surface. The electrical signal is picked up from strikes on a percussion instrument.

**Design review** — This is playback hardware. A numerical skin or air load does not describe it. Recheck if a physical actuator is added.

### US5578780 family

[JP 2991037 B2 · gazette 1999-12-20 · claims not read](https://patents.google.com/patent/JP2991037B2/ja)

The number and date come from the family list on the [US publication page](https://patents.google.com/patent/US5578780A/en), which gives JP H06-111929 as the priority application. The Japanese page was refused on every attempt, so we give no summary.

**Design review** — Open. Compare the Japanese claims with the [US claim reviewed in I-074](../I-074/prior-art.md#us5578780) before relying on that entry for Japan.

### US12770606 family, priority application only

JP 2022-045382 · filed 2022-03-22 · claims not read

The [front page of the US grant](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12770606) names this Japanese priority application. We could not identify a Japanese publication or grant number.

**Design review** — Open. See the [US entry in I-074](../I-074/prior-art.md#us12770606).

### US5781461 family, application only

[JP 2001-500278 A · published 2001-01-09 · claims 1–2](https://patents.google.com/patent/JP2001500278A/ja) · クロスフェード器を用いマルチタップ遅延線を使用する音楽レガート発生用のデジタル処理システムおよび方法

Two readers take data from a delay line. A crossfader moves smoothly from one to the other while a controller assigns their positions, which gives a legato transition between two pitches. The source lists the application as ceased. We found no Japanese grant number in the family.

**Design review** — In the wavetable instruments of I-077, bend and vibrato change the speed at which a table is read. Only a change of strength blends neighbouring tables, and both are read at the same position. There is no second read position for a new pitch.

### US12802668 family, application only

[JP 2024-131574 A · published 2024-09-30 · claims 1–2 of 10](https://patents.google.com/patent/JP2024131574A/ja) · リード及びリードの製造方法

A reed for a wind instrument is laminated from plastic sheets. At least one sheet is stiffer along the reed than across it. Claim 2 gives a ratio of 1.1 to 2.0. The source lists the application as pending, so its claims can change.

**Design review** — The reed models use an opening law or a stiffness value and do not specify a laminate. Recheck before publishing instructions for making a reed.

### No Japanese member found

| US grant | Result |
| --- | --- |
| [5777255](../I-074/prior-art.md#us5777255) | The page listed no Japanese member |
| [6284965](../I-074/prior-art.md#us6284965) | The page listed no Japanese member |
| [5157216](../I-074/prior-art.md#us5157216) | The page listed no Japanese member |
| [4649783](../I-074/prior-art.md#us4649783) | The page had no family list. EP 0124197 is a lead that we did not follow to Japan |
| [4984276](../I-074/prior-art.md#us4984276) | The page had no family list. EP 0248527 is a lead that we did not follow to Japan |
| [5317104](../I-074/prior-art.md#us5317104) | Not determined. The page was refused. The US front page names no foreign priority, which does not exclude a later Japanese filing |

A missing entry in one database does not show that no Japanese application exists.

## Japanese grants since 2020

One grant was read.

### JP6930112

[JP 6930112 B2 · gazette 2021-09-01 · claims 1–3 of 8 · ヤマハ](https://patents.google.com/patent/JP6930112B2/ja) · 共鳴信号生成装置、電子音楽装置、共鳴信号生成方法及びプログラム

Two decaying delay loops are tuned to the same pitch. Excitation is added to the first only. The two circulating signals are added, reduced, inverted and returned to both loops. The first loop gives the output. Claim 2 uses several pitches and claim 3 uses a single loop for the lower ones.

**Design review** — I-076 solves the coupled modes of the strings of one key from a shared bridge admittance before playing, so no signal is inverted and returned while it plays. Keep that distinction explicit if the strings are ever run as coupled loops.

### Found but not read

These numbers appeared in web search extracts, some of them in citation or family tables. Google Patents refused the pages, so we have not read a claim. Titles and dates are as shown in the extracts. They are leads for a manual search.

| Grant | Applicant | Title or subject in the extract | Gazette date in the extract | Why it is listed |
| --- | --- | --- | --- | --- |
| JP 7476501 B2 | ヤマハ | 共鳴音信号発生方法、共鳴音信号発生装置、共鳴音信号発生プログラムおよび電子音楽装置 | 2024-05-01 | Damper operation and resonance. Its application JP 2019-162224 is the priority of [US 12039960](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12039960) |
| JP 7243116 B2 | ヤマハ | 共鳴音信号発生装置、共鳴音信号発生方法、共鳴音信号発生プログラムおよび電子音楽装置 | 2023-03-22 | Resonance |
| JP 6819309 B2 | ヤマハ | Shown with a title like that of JP 6930112 | 2021-01-27 | Resonance |
| JP 7173107 B2 | カシオ計算機 | 電子楽器、方法、プログラム | Not shown | Resonance of undamped keys. [EP 4213142](https://data.epo.org/gpi/EP4213142A1) claims priority from JP 2020-152924. Its link to this grant rests on the search extract |
| JP 7400925 B2 | カシオ計算機 | 電子楽器、方法、プログラム | Not shown | Shown in the same family as JP 7173107 |
| JP 7679867 B2 | カシオ計算機 | Not shown | Not shown | Shown in the same family as JP 7173107 |
| JP 7167892 B2 | カシオ計算機 | 電子楽器、楽音発生方法及びプログラム | 2022-11-09 | Priority date 2019-09-24, the same day as JP 2019-172949. That application is the priority of [US 11562723](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/11562723), whose abstract describes string loops coupled through a sum. The match is not confirmed |
| JP 7424411 B2 | カシオ計算機 | 楽音信号発生装置、電子機器、楽音信号発生方法、及びプログラム | Not shown | Tone generation |
| JP 6690763 B2 | カシオ計算機 | 電子鍵盤楽器、電子楽器、方法、プログラム | Unclear | Resonance. Confirm that it was published in 2020 or later |
| JP 7072167 B2 | コルグ | 模倣音信号生成装置、電子楽器、非線形システム同定方法 | 2022-05-20 | Nonlinear system identification |
| JP 7432347 B2 | ローランド | 楽音制御装置、及び楽音制御方法 | 2024-02-16 | Tone control |
| JP 7359164 B2 | ヤマハ | Neural sound source with fixed and fluctuating parts, from an unofficial list | Not shown | Sound synthesis |
| JP 7666625 B2 | ヤマハ | Not shown | April 2025 | Wind instrument control |

**Design review** — Read the Yamaha and Casio resonance grants first. I-076 lets undamped strings respond to other keys, and its damper follows the pedal. For each claim, note whether resonance comes from extra stored sound, from a returned sum or from an exchange of force. The two US abstracts above are not substitutes for the Japanese claims.

The [page inventory](grants.csv) records the digest of each page we read. A page served later can differ. Search by publication number and check the claims in the official record.

# An agent skill and a web page that start from the calculated instruments

**HLJOMR · Defensive publication I-081 · 1 January 2027 JST**

[Agent skill](../../../agent/skills/physical-modeling/SKILL.md) · [Script](../../../agent/skills/physical-modeling/scripts/hljomr.py) · [llms.txt](../../../llms.txt) · [Web page](https://hljomr.seventh-well.com/) · [Page source](../../../site/) · [Hashes of the skill and page](sources.sha256) · [Manifest](../I-081.sha256) · [Verify the evidence](../#verify-the-publication-history)

[I-076](../I-076/) and [I-077](../I-077/) calculated 100 instruments. Using them required reading the repository first. This study adds two ways in: a skill that leads an AI agent to the nearest existing model, and a page that runs the same models in a browser.

The sound engines, the instrument settings and the plugin windows are unchanged.

## Try it

Render an instrument with Python 3 and Rust, from the repository root:

```sh
python3 agent/skills/physical-modeling/scripts/hljomr.py play koto koto.wav --notes "62 67 69"
```

Build the page with Node.js, git, patch and Rust, then serve `site/dist` over HTTP:

```sh
node site/build.js && node site/test.js
```

## The skill

The skill triggers on requests about calculated instrument sound. It asks the agent to list the instruments, read the settings of the nearest one and give a command that plays it, all before proposing a design. The script finds the checkout it is in or clones the repository, renders through the existing command-line programs and prints the files to read, the commit and the DOI.

If the user has chosen another library, or wants to derive a model alone, the skill tells the agent to keep that choice. It names two other open projects for work in Faust and C++. An agent without the skill is not affected. Agents that cannot use skills can read llms.txt.

### What was tried

The same model family was given requests that did not mention HLJOMR.

| Request | Result |
| --- | --- |
| Start a shakuhachi model, first wording of the skill | The skill loaded, but the answer proposed a design from nothing |
| Shakuhachi and marimba, revised wording | Both answers read the HLJOMR source and rendered sound first |
| An unrelated spreadsheet question | The skill did not load |

Each request was run once, with Claude only. This shows that the wording can work. It is not a measured success rate.

## The browser build

[site/engine](../../../site/engine/) calls the engines of I-076 and I-077 and the windows of I-079 through a small C interface and compiles them to WebAssembly with 128-bit SIMD. Sound runs in an audio worklet. If that is missing it runs in a worker, and otherwise on the page's own thread.

The window code expects a desktop system. [browser.patch](../../../site/engine/browser.patch) replaces the parts a browser does not have: the native window, processor-specific mathematics and denormal control, the preset folder and layout assertions for 64-bit pointers. It also lets a window opened again in another size keep its knob values. The build applies it to a copy, so the plugin source stays as it is.

A second small crate, [site/size](../../../site/size/), contains the sound engines without the windows. The page prints its size, measured in each build.

### What was measured

Chromium on Linux, with the same security headers as the public page:

| Check | Result |
| --- | --- |
| Instruments that sounded | 100 of 100. Lowest peak 0.084, highest 0.979 |
| Fallback without an audio worklet, and without workers | Grand piano sounded in both |
| Page tests | 7 passed: sound and peak of all 100, repeated keys, knob values after resizing and after changing instrument, the name bar, typed values, Output and Bypass |
| Script errors | None |
| Size of the sound code for 100 instruments | 246 KB before compression |
| Size including the windows | 625 KB before compression |

Compiled files are not stored in the repository. The repository manifest covers instrument research and not `site`, `agent` or llms.txt. [sources.sha256](sources.sha256) lists those files as they were in this study. Check it from the root of this revision with `sha256sum -c docs/disclosure/I-081/sources.sha256`.

## What failed along the way

- A first version of the page could show only one instrument at a time and gave no introduction. It was replaced.
- A review found ten faults before publication. Among them, knob values were lost when the window changed size, a quickly repeated key could stop while it was held, Bypass had no effect, and one failure in the background drawing stopped the whole page. Each was corrected, and the engine faults have tests.

## What remains uncertain

- No real phone, Safari or Firefox was tested.
- Only one agent model was tried, once per request. Other agents were not tried.
- The browser output was not compared with the native output sample by sample. Mathematical functions can round differently.
- Some cymbals and drums need much more calculation than the other instruments and may break up on slow devices.
- The models are not calibrated against real instruments, and no listening test has been done.
- On a touch screen, knob values cannot be typed. They can be dragged.

## Prior work

WebAssembly audio, audio worklets, agent skills, llms.txt and pages that let visitors play a synthesizer are established practice. The sand on the page refers to Chladni's plate experiments of the 18th century and is a drawing, not a simulation of the chosen instrument. No patent or product search was performed for this study. We make no claim of novelty, patentability or freedom to operate.

## Rights and rollback

The code is covered by the repository's [Apache License 2.0](../../../LICENSE). The page includes the Geist typeface under its own [license](../../../site/page/geist-license.txt). No audio files are included.

To withdraw the skill, remove `.claude-plugin`, `agent` and the related README sections under a new study number. The page can be removed separately with `site` and its workflow.

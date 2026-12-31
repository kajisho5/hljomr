# Nocturne Response and the 100-instrument collection

**HLJOMR · Defensive publication I-067 · 31 December 2026 JST**

[Find an instrument](instruments.md) · [Check the manifest](../I-067.sha256) · [Audit past releases](../) · [Download the released piano](https://github.com/kajisho5/hljomr/releases/tag/nocturne-response-v0.1.0)

## Which version should I cite?

For **Nocturne Response 0.1.0**, cite Shogo Kajiyama, *Nocturne Response 0.1.0*, Zenodo, [10.5281/zenodo.25822864](https://doi.org/10.5281/zenodo.25822864). The [DataCite record](https://api.datacite.org/dois/10.5281/zenodo.25822864) points to the [source tag](https://github.com/kajisho5/hljomr/tree/nocturne-response-v0.1.0). Its parent [10.5281/zenodo.25822863](https://doi.org/10.5281/zenodo.25822863) follows the repository's versions. A version DOI identifies a particular snapshot even when the parent resolves to a newer one.

For **a model in this collection**, cite the version DOI of the release containing this study, or its full Git commit, and add the ID and path from the [citation index](instruments.md). For the piano, include the experiment number and whether you used Response or Grand. The 0.1.0 DOI predates this combined snapshot. The 100 instrument IDs are local locators, not individual DOIs.

A Zenodo GitHub deposit archives source at a release tag. Keep a separate record of any plugin binary and its hash. The release, archive registration, GitHub attestation and Apple notarization each document different events. A DOI lets a reader retrieve a cited version. It does not certify priority or determine patent validity.

## Why the piano sounded different

When the dampers came down on G♯4, the fundamental could dominate the tail. In a short-note test, the fundamental band's share at 400–480 ms fell from 99.9% in Balance to 34.7% in Stage. The processed reference measured 30.6% with effects disabled. The second partial still decayed differently. Stage changes the auxiliary string damping, second-mode loss and hammer contact distribution. Hammer and damper contact excite ten body modes. Player adds early reflections. See the [original measurements and conditions](https://github.com/kajisho5/hljomr/blob/98561fce6238b812768fdaacd36a79024dada2c1/instruments/piano/nocturne-response/DESIGN.md).

The [0.2.0 research source](../../../instruments/piano/nocturne-response/) explores string pairs, polarization and bridge motion. Resonance starts off. A single dip in a partial can result from phase cancellation. The offline [Grand experiment](../../../instruments/piano/grand-experiment/) follows contact force through strings, bridge and soundboard. At a 233 ms repeat interval on G4, the shape of the force pulse changed the third partial by about 6 dB even with impulse and centroid restored. A narrower felt contact improved one high-band error metric but worsened strong strikes. The researchers kept the Full control. These comparisons use measurements of a software reference and do not establish listening preference or calibration against a physical instrument.

## Reading the two histories

The [collection](https://github.com/kajisho5/hljomr/tree/c8b6d765a7a913d367956f51d66ca631ce8e924a) and [piano branch](https://github.com/kajisho5/hljomr/tree/9fa2fea8d4a40b43e07efc536422c7698e81cc4b) independently used I-053 through I-059 and CHG-203 through CHG-209. Use PNO/ for the historical piano entries below. Unqualified references to the earlier signed manifests still refer to the collection. This integration preserves the original commits and measurements. Its signature covers the combined tree at integration time.

| Piano record | EXP-PNO | Experiments and evidence |
| --- | --- | --- |
| PNO/I-053 | 1762–1768 | [Stage, Player, damping and the original release](../../../instruments/piano/nocturne-response/DESIGN.md) |
| PNO/I-054 | 1769–1774 | [Unison strings and radiation](../../../instruments/piano/nocturne-response/RESEARCH-02.md) |
| PNO/I-055 | 1775–1781 | [String polarization and bridge coupling](../../../instruments/piano/nocturne-response/RESEARCH-03.md) |
| PNO/I-056 | 1782–1791 | [Bridge loss, radiation and the B4 correction](../../../instruments/piano/nocturne-response/RESEARCH-04.md) |
| PNO/I-057 | 1792–1803 | [Strike history](../../../instruments/piano/nocturne-response/RESEARCH-05.md) |
| PNO/I-058 | 1804–1814 | [Repeated strikes and two-stage decay](../../../instruments/piano/nocturne-response/RESEARCH-06.md) |
| PNO/I-059 | 1815–1827 | [Independent traveling-wave Grand](../../../instruments/piano/nocturne-response/RESEARCH-07.md) |
| PNO/I-060 | 1828–1841 | [Bridge to listener](../../../instruments/piano/nocturne-response/RESEARCH-08.md) |
| PNO/I-061 | 1842–1852 | [Stored energy and radiated sound](../../../instruments/piano/nocturne-response/RESEARCH-09.md) |
| PNO/I-062 | Mac | [Signing, notarization and rollback](../../../instruments/piano/nocturne-response/MAC-SIGNING.md) |
| PNO/I-063 | 1853–1862 | [Bridge rotation and reproduction tables](../../../instruments/piano/nocturne-response/RESEARCH-10.md) |
| PNO/I-064 | 1863–1870 | [Rebound and subsequent strikes](../../../instruments/piano/nocturne-response/RESEARCH-11.md) |
| PNO/I-065 | 1871–1879 | [Release timing and return](../../../instruments/piano/nocturne-response/RESEARCH-12.md) |
| PNO/I-066 | 1880–1891 | [Replaying contact force and tracing radiation](../../../instruments/piano/nocturne-response/RESEARCH-13.md) |

## What was verified?

The public 0.1.0 universal Mac ZIP has SHA-256 `e8e52d604656a0b91e2281b7da3d7a5c932f3e26ea226997be6b004871159480`. Both architecture slices of VST3, AU and CLAP have the ad hoc flag in their Mach-O code directories. The 0.2.0 research DMG has a separate [Runway build and Apple verification record](../../../instruments/piano/nocturne-response/MAC-SIGNING.md). This study checks the earlier workflow outcomes. It does not repeat notarization or distribute those binaries.

The integration check passed 125 piano physics tests (one ignored), 27 Grand tests and 11 updater tests. The pinned VOLUND CLI built the Linux VST3 and CLAP plugins. Its quick check passed 12 checks and skipped 11. Use `volund forge` to generate the parameter bindings before attempting a direct Cargo build of the plugin.

Run from a full clone using Python 3.12 or later, Cargo and Rust with 2024 edition support. The last two commands check calculations against published tables and the instrument catalog. The [Grand reproduction notes](../../../instruments/piano/grand-experiment/path_tables/) explain the separate steps to rerender. Host tests, full keyboard listening and independent measurement remain open.

```sh
cargo test --release --offline --locked --all-features --manifest-path instruments/piano/physics/Cargo.toml
python3 -m unittest discover -s instruments/piano/nocturne-response/updater
(cd instruments/piano/grand-experiment && python3 path_verify.py)
python3 tools/catalog.py | cmp - docs/disclosure/I-067/instruments.md
```

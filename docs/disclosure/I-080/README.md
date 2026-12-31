# One hundred calculated instruments on Windows and macOS

**HLJOMR · Defensive publication I-080 · 1 January 2027 JST**

[Results for 100 instruments](builds.csv) · [Workflow](../../../.github/workflows/keisan-plugins.yml) · [Check script](../../../.github/check-keisan.py) · [Window check](../../../.github/keisan_window.py) · [Manifest](../I-080.sha256) · [Verify the evidence](../#verify-the-publication-history)

[I-076](../I-076/), [I-077](../I-077/) and [I-079](../I-079/) built and measured their plugins on Linux only and listed Windows and macOS as untested. This study builds all 100 on both systems, plays each one in a separate host and opens four of their windows.

The sound engines and the windows are unchanged. One fault in the project generator was corrected.

## Try it

The workflow runs on GitHub-hosted Windows Server 2025 and macOS 26 machines. In a fork, open **Actions**, choose **Keisan plugins** and select **Run workflow**. A manual run builds everything again. Unpack its ten artifacts into one folder, one subfolder per artifact, and merge the tables:

```sh
python3 docs/disclosure/I-080/collect.py artifacts builds.csv
```

Built plugins are not kept. The artifacts hold only tables and window images.

## What was corrected

[plugins.py](../../../shared/keisan/plugins.py) writes one plugin project per instrument. On Windows it wrote relative paths with backslashes into `Cargo.toml` and Rust source, where a backslash starts an escape. All 99 projects failed with `missing escaped value`. Paths now always use `/`, and files are read and written as UTF-8 whatever the system default is. The projects written on Linux are byte-identical to those from before the change. Keisan Grand has its own project and was not affected.

## What was measured

[builds.csv](builds.csv) has one row per instrument. All values come from [run 53034440792](https://github.com/kajisho5/hljomr/actions/runs/53034440792) on commit `d2998e3`.

| Check | Windows x86-64 | macOS, Intel and Apple silicon |
| --- | --- | --- |
| Built | 100 as CLAP and VST3 | 100 as CLAP, VST3 and AU |
| Size of one plugin | 1,420,800 to 1,518,080 bytes | 2,788,416 to 2,985,872 bytes for both processors |
| VOLUND checks | 10 or 11 passed per instrument, 0 failed, 12 or 13 not run | 10 or 11 passed per instrument, 0 failed, 12 or 13 not run |
| AU check | Not applicable | 1 passed per instrument, 0 failed |
| Largest peak difference from Linux | 0.002 dB | 0.002 dB |
| Identical after reset | 100 | 100 |

The VOLUND checks that were not run need a release record, another format or features these plugins do not have. The separate host is pedalboard 0.9.26. Its peak level is compared with the Linux value published in I-079. A difference above 0.1 dB, or a repeat after reset that is not identical, fails the run.

### Windows of four instruments

The Accordion, Alto Saxophone, Bass Drum and Keisan Grand windows were opened in the same host. Each was photographed at rest and twice while notes played, and its Room knob was dragged with the pointer. On both systems all eight windows opened, the picture changed while notes played, and the drag moved Room from 60% to 197%. The photographs were also inspected by eye and showed no clipped or overlapping parts.

## Running it faster

The first runs took 20 to 26 minutes for 25 instruments. The final run built everything again, 20 instruments per machine, in 7 to 9 minutes on Windows and 20 to 23 minutes on macOS. Windows gained most. The time per instrument on macOS hardly changed. Three changes were made.

- VOLUND keeps compiled code inside each project folder, so the shared engine and window code were compiled again for every instrument. Projects are now copied in turn into one working folder. File dates must not be copied with them: a source older than the last build makes VOLUND discard everything. On macOS the product name is part of the compiler settings, so the shared code is still compiled each time.
- Two instruments are built at once, each in its own working folder.
- An instrument that passed is skipped until a file that can change its result changes. The key covers the shared engine, the parts of Keisan Grand it uses, the VOLUND copy, the instrument settings, the published values, the check script and the workflow. The four instruments with a window check are always built.

## What failed along the way

- pedalboard could not scan a VST3 folder on Windows. The check now passes the file inside the bundle. The plugins were not changed.
- VOLUND's quick check does not sign macOS bundles, so signature verification failed at first. The check now applies an ad hoc signature, which is not a distribution signature.
- The window check first searched for a window with the product name. The host uses its own title, so nothing was found on Windows although the window was visible in the photograph. It now looks for the window of its own process.
- A later run failed for Keisan Grand on one busy Mac. The photograph was taken 1.3 seconds after playing began, before the first note had arrived. The plugin was working: the next photograph shows it moving. The check now takes photographs until the picture moves and fails after 15 seconds without motion.
- The first list of files for skipping left out the Keisan Grand code used by the other 99 instruments. A change there would have been reported as passed without a build. A missing plugin file also stopped the whole job instead of failing one instrument. A review found both, and each was reproduced before it was corrected.

## What remains uncertain

- No digital audio workstation was tested. pedalboard is a Python host built on JUCE.
- Only four of the 100 windows were opened on each system, at normal display scaling.
- The Intel half of the macOS files was built and its presence verified, but it was not run. The machines use Apple silicon.
- Windows on Arm was not built.
- The macOS files are not notarized, and the Windows files are not signed. No plugins are distributed with this study.
- The sound was compared by level only. No listening test has been done.

## Prior work

Building and testing audio plugins on hosted machines, universal macOS binaries and skipping unchanged work are established practice. No patent or product search was performed for this study. We make no claim of novelty, patentability or freedom to operate.

## Rights and rollback

The code is covered by the repository's [Apache License 2.0](../../../LICENSE). Plugins, audio and window images are not included.

To stop these checks, remove the workflow and its two scripts under a new study number. The path correction in `plugins.py` is independent and should stay.

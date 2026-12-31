# French horn · Stopping the bell and moving the hand

**HRN · I-075 · Proposed implementation 52/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "HRN"`, call `start(48000, 55, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.116681, centroid 321.858793 Hz and PCM SHA-256 `8cb7d3fe1ec4a9fa5d185da861ea62ca802ba2db71a7ee9aca44cd5436becf92`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_hrn.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Represent the pocket ahead of the hand as a compliance and the remaining slit as a lossy outlet. Return pocket pressure into the bore instead of shading only the radiated treble.

**State and update order.** Maintain pocket compression and slit flow. Ramp from full opening to target over 100 ms at 300 ms and withdraw at 700 ms. Integrate hand work when volume changes. The control applies a matched filter to the fixed-load output only.

**Limiting-case test.** The filter branch cannot change lip phase or upstream pressure. At constant hand position actuator work is zero. Preserve pocket compression during reopening.

## Run the comparisons

At 100, 60 and 20% opening compare a moving hand with a static filter matched at 1 kHz. Preserve lip and pocket pressure during withdrawal.

| Case | `opening_pct` | `load` |
| --- | --- | --- |
| HRN-01 | 100 | pocket |
| HRN-02 | 100 | filter |
| HRN-03 | 60 | pocket |
| HRN-04 | 60 | filter |
| HRN-05 | 20 | pocket |
| HRN-06 | 20 | filter |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`pocket_Pa`, `hand_J`, `lip_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure reflected phase, played frequency and radiated power. Reject a hand-stopping interpretation if the inlet shows no change beyond numerical noise.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument HRN
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hrn
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hrn -- HRN-01 48000 128 1
```

Keep HRN on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

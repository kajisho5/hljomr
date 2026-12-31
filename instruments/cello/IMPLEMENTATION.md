# Cello · Wolf beating under a continuous stop

**VCL · I-075 · Proposed implementation 15/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the bow path](../../shared/voices/src/bow.rs) at `StringPair::tick`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "VCL"`, call `start(48000, 43, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.338895, centroid 425.076899 Hz and PCM SHA-256 `949178d685c2eadbfad62ee7a19d95b9d3b2a13169e4282e8c8904490d5ec26e`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_vcl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Keep one G-string state and a 175 Hz bridge-body mode. Feed the mode velocity back at the bridge. Pair the forward sweep with a reversed sweep from its terminal state.

**State and update order.** Keep string waves, moving stop position and one wolf-mode q,v. Use σ=πf/Q and the same shape for force input and velocity output. Update stop geometry from the triangular frequency trajectory and track bridge work and slow envelope maxima separately on each leg.

**Limiting-case test.** Zero shape leaves the wolf mode at rest. A synthetic 2 Hz doublet must return a 0.5 s beat period. Require multiple maxima before reporting locking.

## Run the comparisons

Traverse 165–185–165 Hz in 4 s. Compare zero, nominal and double coupling with the same radiation filter and a fixed detuned doublet.

For the initial 175 Hz proxy set Q = 25 and an effective modal mass of 0.08 kg. Use a dimensionless port shape of 0.05 as nominal and apply the same coefficient on force and return velocity. Use a 0.25 m/s bow at 0.6 N. Move the stop to target the test frequency using L = c/(2f). For the doublet control sum two independent tones separated by 2 Hz. Track the displacement envelope of the active string as well as the microphone dip. Repeat with Q = 15 and 40 as a sensitivity check.

| Case | `shape` | `body_Q` |
| --- | --- | --- |
| VCL-01 | 0 | 15 |
| VCL-02 | 0 | 25 |
| VCL-03 | 0 | 40 |
| VCL-04 | 0.05 | 15 |
| VCL-05 | 0.05 | 25 |
| VCL-06 | 0.05 | 40 |
| VCL-07 | 0.10 | 15 |
| VCL-08 | 0.10 | 25 |
| VCL-09 | 0.10 | 40 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`stop_mm`, `body_J`, `beat_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Track modulation depth, beat rate and signed work near the dip. Reject a wolf attribution if the dip is unchanged after disconnecting mechanical return.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument VCL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_vcl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_vcl -- VCL-01 48000 128 1
```

Keep VCL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

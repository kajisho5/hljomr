# Glockenspiel · Supports around a bending node

**GLK · I-075 · Proposed implementation 72/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the metal path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "GLK"`, call `start(48000, 84, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.268430, centroid 2144.519174 Hz and PCM SHA-256 `5ec4994641d49e9f06ba32ff29b4477c0a203505cb2727337cc38e5a7d7608e9`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_glk.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use two point dashpots at symmetric fractions of the bar. Average contact force across mallet width and integrate support losses at local velocities.

**State and update order.** Cache bar mode values at both supports. Project 3 and 0.5 ms half-sine force pulses respectively, normalizing their discrete integrals. Add two rank-one damping matrices cφφᵀ using local support velocities.

**Limiting-case test.** A pure mode loses no energy at its exact nodes. Swapping left and right for a centred strike exchanges their heat totals. Check matched impulses before comparing decay.

## Run the comparisons

Place supports at 20, 22.4 and 25% from each end. Cross hard and soft mallets with matched impulse.

| Case | `support_pct` | `mallet` |
| --- | --- | --- |
| GLK-01 | 20 | soft |
| GLK-02 | 20 | hard |
| GLK-03 | 22.4 | soft |
| GLK-04 | 22.4 | hard |
| GLK-05 | 25 | soft |
| GLK-06 | 25 | hard |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`impulse_Ns`, `left_J`, `right_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure first and third decay slopes. Reject first-mode support loss at an exact ideal node or identical modal losses unrelated to support position.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument GLK
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_glk
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_glk -- GLK-01 48000 128 1
```

Keep GLK on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

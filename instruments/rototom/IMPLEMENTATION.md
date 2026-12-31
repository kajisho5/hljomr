# Rototom · Tuning an already vibrating head

**RTM · I-075 · Proposed implementation 83/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "RTM"`, call `start(48000, 55, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.434560, centroid 373.853576 Hz and PCM SHA-256 `bffd3976a16aabd2878c04cbe08ee9ba6adbfa8de32221065ae26531147ce78d`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_rtm.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Map thread pitch and rim rotation to axial travel and uniform tension. Retain modal positions and momenta, adding the work due to changing stiffness.

**State and update order.** Keep angular position and modal momenta. Convert turn angle to axial travel pitch·θ/(2π). Traverse stiffness ratios 1 to 1.2 or the reverse from 100 to 300 ms, then retrace. Static holds the initial value. Reset clears modes at 100 ms only as a control.

**Limiting-case test.** A stationary hoop does no work. A full turn gives one thread pitch. In ramp mode momentum has no discontinuity at either endpoint. Report energy discarded by reset.

## Run the comparisons

At 100 ms increase tension to 1.2 times its initial value over 200 ms and reverse. Compare a static tune and an abrupt state reset.

| Case | `law` | `direction` |
| --- | --- | --- |
| RTM-01 | ramp | raise |
| RTM-02 | ramp | lower |
| RTM-03 | static | raise |
| RTM-04 | static | lower |
| RTM-05 | reset | raise |
| RTM-06 | reset | lower |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`travel_mm`, `rim_J`, `lost_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Track the departure from f/f0=sqrt(T/T0) and boundary clicks. Reject work-free growth or disappearing momentum at the tuning event.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument RTM
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_rtm
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_rtm -- RTM-01 48000 128 1
```

Keep RTM on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

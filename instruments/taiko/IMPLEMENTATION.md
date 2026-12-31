# Taiko · Shell breathing between two tacked heads

**TAI · I-075 · Proposed implementation 100/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TAI"`, call `start(48000, 38, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.347435, centroid 155.710825 Hz and PCM SHA-256 `dc172607132e95e1aead06905e058f34d98f0c96f2e3f0dba06bdb25940bad77`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tai.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Connect head edges to the shell at discrete tack locations. Use one radial shell coordinate and a distinct enclosed-air state. Return forces at each head independently.

**State and update order.** Keep separate head modes, a radial shell mode and air compression. Project edge motion at 12 equally spaced tacks onto relative springs with fixed total stiffness, then use 24. Air mode clamps shell motion, shell mode vents pressure. Sum both head reactions once.

**Limiting-case test.** Clamped shell velocity and vented pressure vanish in their controls. Disconnecting both paths leaves the rear quiet. Uniform relative displacement produces the same total force at either tack count.

## Run the comparisons

Strike at 0, 0.5 and 0.8 radius. Compare free and fixed shell motion with enclosed air connected, then suppress the air path alone.

| Case | `radius_ratio` | `paths` |
| --- | --- | --- |
| TAI-01 | 0 | both |
| TAI-02 | 0 | air |
| TAI-03 | 0 | shell |
| TAI-04 | 0.5 | both |
| TAI-05 | 0.5 | air |
| TAI-06 | 0.5 | shell |
| TAI-07 | 0.8 | both |
| TAI-08 | 0.8 | air |
| TAI-09 | 0.8 | shell |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`shell_J`, `air_J`, `back_mps`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure rear-head velocity and shell radiation share. Reject attribution to shell motion if the transfer survives removal of both coupling paths.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TAI
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tai
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tai -- TAI-01 48000 128 1
```

Keep TAI on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

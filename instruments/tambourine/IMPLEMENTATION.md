# Tambourine · Jingles with memory of the previous collision

**TMB · I-075 · Proposed implementation 88/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TMB"`, call `start(48000, 61, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.464806, centroid 1435.027208 Hz and PCM SHA-256 `441f5fa0624313feb09bdb8e4b9adcf95856ec230f0bfc972960d07e9c9c19d7`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tmb.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Track two disks per slot in frame coordinates. Apply impulses at slot limits and between disks with restitution no greater than one. Keep free-flight velocities between shakes.

**State and update order.** Store two disk positions and velocities per slot. Apply negative frame acceleration in slot coordinates, find the earliest wall or pair impact, integrate to it and resolve impulse with trial restitution 0.5. Cap subevents and record overflow.

**Limiting-case test.** Immobilized disks yield no free impacts. A two-disk impact conserves momentum and removes 75% of relative kinetic energy at restitution 0.5. Never discard a pending collision silently.

## Run the comparisons

Match peak frame acceleration for one tap and 5 Hz shaking. Repeat with slot travel halved and all disks immobilized.

| Case | `drive` | `travel_ratio` |
| --- | --- | --- |
| TMB-01 | tap | 1 |
| TMB-02 | tap | 0.5 |
| TMB-03 | shake | 1 |
| TMB-04 | shake | 0.5 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`wall_count`, `pair_count`, `impact_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure first-second intercollision distribution and accumulated impact work. Reject impacts in immobilized slots and collision energy gain.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TMB
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tmb
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tmb -- TMB-01 48000 128 1
```

Keep TMB on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

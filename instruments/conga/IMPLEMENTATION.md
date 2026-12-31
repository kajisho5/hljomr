# Conga · Palm damping during a fingertip slap

**CNG · I-075 · Proposed implementation 84/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "CNG"`, call `start(48000, 55, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.421871, centroid 346.303150 Hz and PCM SHA-256 `e0b17d8439678a774943486d58d777e4454d4d157b83bc15a2fda2db43139028`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_cng.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Project a stationary palm patch and a moving fingertip onto separate membrane coordinates. Apply velocity loss only inside the palm area.

**State and update order.** Precompute fingertip and palm shape weights separately. Integrate dashpot force across a disk of radius sqrt(area/π) at equal total preload. Use an empty list for zero area. Read local velocity before applying both loads.

**Limiting-case test.** Both placements agree at zero area. A point mute on an exact node of the excited mode is inactive. A finite patch may still dissipate energy around that node.

## Run the comparisons

Keep the finger location fixed and vary palm area over 0, 20 and 40 cm². Compare palm placement at a node and an antinode with matching total force.

| Case | `area_cm2` | `centre` |
| --- | --- | --- |
| CNG-01 | 0 | node |
| CNG-02 | 0 | antinode |
| CNG-03 | 20 | node |
| CNG-04 | 20 | antinode |
| CNG-05 | 40 | node |
| CNG-06 | 40 | antinode |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`palm_J`, `finger_J`, `tail_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure first 50 ms treble share and work at the palm. Reject identical modal suppression for disjoint nodal and antinodal patches.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument CNG
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cng
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cng -- CNG-01 48000 128 1
```

Keep CNG on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

# Wood block · Splitting the tongues of a slotted block

**WBL · I-075 · Proposed implementation 96/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the wood path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "WBL"`, call `start(48000, 74, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.416766, centroid 859.280032 Hz and PCM SHA-256 `8b10e25934b91773ae2ac3f243be0f870f527c543113d4ceae36bfcff4d4c665`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_wbl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Use two wooden beams of unequal thickness. Drive a common air compliance by their relative velocity and connect a slot inertance to the exterior.

**State and update order.** Keep two unequal cantilever coordinates, pressure and outlet flow. Set slot area to width times fixed slot length and inertance to ρℓeff/area. Drive pressure from signed tongue area velocities minus outlet flow and return the opposite loads.

**Limiting-case test.** With effective length and opening fixed, halving isolated volume raises Helmholtz frequency by sqrt(2). Pressure release removes air forces without changing beam matrices.

## Run the comparisons

Cross slit widths 1, 3 and 5 mm with full and half cavity volume. Compare a pressure-release cavity at unchanged beam dimensions.

| Case | `slit_mm` | `volume_ratio` |
| --- | --- | --- |
| WBL-01 | 1 | 0.5 |
| WBL-02 | 1 | 1 |
| WBL-03 | 3 | 0.5 |
| WBL-04 | 3 | 1 |
| WBL-05 | 5 | 0.5 |
| WBL-06 | 5 | 1 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`slot_m3s`, `box_Hz`, `split_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure the two lowest peaks and their relative mode phases. Reject a cavity-dependent shift that remains when the air load is disconnected.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument WBL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_wbl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_wbl -- WBL-01 48000 128 1
```

Keep WBL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

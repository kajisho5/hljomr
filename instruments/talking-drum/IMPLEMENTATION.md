# Talking drum · Pressure on cords and delayed tension recovery

**TKD · I-075 · Proposed implementation 89/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TKD"`, call `start(48000, 53, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.443543, centroid 313.238470 Hz and PCM SHA-256 `941b0724dfc8726ad11609914c68eccaa6d759c2572e81ddeeff5f970dd052ec`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tkd.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Convert lateral cord deflection x into added path 2sqrt((L/2)²+x²)−L. Transfer tension to both heads through a lossy cord state and retain enclosure pressure.

**State and update order.** Keep cord elongation z and two head states. For commanded excess path d use z←d+(z−d)exp(−dt/τ), using z=d at zero τ. Convert z to both tension changes, tally work on the deflected heads and retain pressure during release.

**Limiting-case test.** At zero squeeze the rest length is unchanged. After one time constant of a held step the relaxed extension reaches 1−exp(−1) of its target. Rigid mode has no lag.

## Run the comparisons

At 100 ms squeeze by 0, 10 or 20 mm, hold 150 ms and release. Compare a rigid transfer and one with a 25 ms relaxation time.

| Case | `squeeze_mm` | `relax_ms` |
| --- | --- | --- |
| TKD-01 | 0 | 0 |
| TKD-02 | 0 | 25 |
| TKD-03 | 10 | 0 |
| TKD-04 | 10 | 25 |
| TKD-05 | 20 | 0 |
| TKD-06 | 20 | 25 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`cord_mm`, `recovery_ms`, `rear_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure pitch excursion, recovery time and opposite-head response. Reject nonzero tension change at zero squeeze or unaccounted energy from the control.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TKD
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tkd
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tkd -- TKD-01 48000 128 1
```

Keep TKD on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

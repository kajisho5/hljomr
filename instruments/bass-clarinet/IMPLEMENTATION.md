# Bass clarinet · Leaking low key versus slow tonguing

**BCL · I-075 · Proposed implementation 40/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the cylindrical-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BCL"`, call `start(48000, 48, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.146723, centroid 145.578906 Hz and PCM SHA-256 `f087adbb40143daaa35d66ab5880103433077f47ac7a45b756f5b5f42d26345e`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_bcl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Add a residual side-branch area at the lowest pad. Apply the tongue restriction at the reed and keep the two flow histories separate.

**State and update order.** Keep independent tongue ramp and low-pad flow. Place the leak at its physical junction using signed pressure drop and aperture in m². Sweep tongue timing on the sealed control to match the leaky onset, without modifying the pad trace.

**Limiting-case test.** Sealed trace is exactly zero. At fixed pressure the two nonzero apertures have flow ratio five. Mark a missing onset match inconclusive.

## Run the comparisons

Use 0, 0.1 and 0.5 mm² leakage during a 5 ms tongue release. Repeat with a sealed pad and slower tongue adjusted for equal onset time.

| Case | `leak_mm2` | `release_ms` |
| --- | --- | --- |
| BCL-01 | 0 | 5 |
| BCL-02 | 0 | 20 |
| BCL-03 | 0.1 | 5 |
| BCL-04 | 0.1 | 20 |
| BCL-05 | 0.5 | 5 |
| BCL-06 | 0.5 | 20 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`leak_m3s`, `tongue_m3s`, `rise_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure pressure decay before release and the first five cycles. Reject a leakage effect when a sealed branch still carries volume flow.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BCL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bcl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bcl -- BCL-01 48000 128 1
```

Keep BCL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

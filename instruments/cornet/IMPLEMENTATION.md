# Cornet · How early does the taper begin?

**COR · I-075 · Proposed implementation 50/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "COR"`, call `start(48000, 65, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.105101, centroid 549.206576 Hz and PCM SHA-256 `9df0fb2545bc5d6f60a929ffde1d4becdfecca435d653d595dc96da173a3c0d3`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_cor.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Move the cylindrical-to-conical junction while conserving acoustic length and bore endpoints. Use a matched adapter to remove local reflection as a control.

**State and update order.** Keep total length L, start widening at L(1−taper/100), then interpolate radius to the bell using eight frusta. Keep both end radii fixed. Replace the transition by a matched power port in the control at identical delay.

**Limiting-case test.** The cylinder and taper lengths always sum to L. Equal radii reduce all three cases to the same uniform tube. A matched join has zero local echo.

## Run the comparisons

Use taper fractions 30, 50 and 70%. Keep the same lip input and repeat against a trumpet tuned to the same first peak.

| Case | `taper_pct` | `join` |
| --- | --- | --- |
| COR-01 | 30 | physical |
| COR-02 | 30 | matched |
| COR-03 | 50 | physical |
| COR-04 | 50 | matched |
| COR-05 | 70 | physical |
| COR-06 | 70 | matched |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`join_mm`, `echo_Pa`, `peak_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Compare spectral centroid over 0–80 and 300–600 ms and the first reflection. Reject a taper inference if only level changes.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument COR
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cor
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_cor -- COR-01 48000 128 1
```

Keep COR on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

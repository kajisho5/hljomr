# Electric piano · Mechanical tine beating versus pickup curvature

**EPN · I-075 · Proposed implementation 65/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the tine path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "EPN"`, call `start(48000, 60, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.280529, centroid 358.239999 Hz and PCM SHA-256 `76b56a69c5219bb7a54a4cf274b75cd7d0ea4d99041494678fd34f196c0128aa`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_epn.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Connect tine and tone bar by a spring at the common support. Evaluate a nonlinear flux curve at the tine tip and take its time derivative only for the electrical output.

**State and update order.** Maintain tine and bar coordinates plus previous flux. Use a common support spring, tune the uncoupled bar by the requested offset and evaluate normalized flux g₀/(g−x) only for positive clearance. Differentiate consecutive flux values after initializing from rest.

**Limiting-case test.** A stationary offset gives zero induced voltage. Pickup changes cannot alter mechanical beating. Fail on nonpositive clearance instead of clamping the denominator.

## Run the comparisons

Use tuning offsets 0, 5 and 15 Hz. Compare two pickup gaps against a linear observer and a detached tone bar.

| Case | `detune_Hz` | `gap_mm` |
| --- | --- | --- |
| EPN-01 | 0 | 1 |
| EPN-02 | 0 | 2 |
| EPN-03 | 5 | 1 |
| EPN-04 | 5 | 2 |
| EPN-05 | 15 | 1 |
| EPN-06 | 15 | 2 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`bar_J`, `min_gap_mm`, `flux_rate_rel`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure second partial ratio at 50 and 500 ms and energy in the bar. Reject changes to the mechanical beat rate when only observer gap changes.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument EPN
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_epn
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_epn -- EPN-01 48000 128 1
```

Keep EPN on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

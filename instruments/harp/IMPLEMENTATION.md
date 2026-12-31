# Concert harp · Pedal motion while neighbouring strings ring

**HRP · I-075 · Proposed implementation 9/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "HRP"`, call `start(48000, 60, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.212695, centroid 322.714328 Hz and PCM SHA-256 `a169838e109d6b70df8a960bc9eb674c081392729f08a3ed91aeba8f0b47df7f`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_hrp.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Constrain a harp string at a rotating disc. Project displacement and momentum onto the new speaking span and keep a second state for the shortened length. Track work at the moving endpoint.

**State and update order.** Carry modal coordinates for both sides of the moving disc and one neighbour. Move the boundary by interpolating log length. At each geometry change solve the projected displacement and velocity separately using the new mass matrix. Accumulate projection error before applying the bridge reaction.

**Limiting-case test.** With the disc stationary the projection is identity. A full shift gives length ratio 2^(−1/12). Detaching the neighbouring course before a strike leaves it silent.

## Run the comparisons

Raise by one semitone either before a pluck or 200 ms later using 10 and 40 ms ramps. Compare an instantaneous retune and a muted neighbour.

For a 0.80 m string and constant wave speed, the first estimate of the new speaking length is 0.80 × 2^(−1/12) m. Project the old field over both new subdomains using mass-weighted least squares. Include the work of changing the end constraint and report lost projection energy separately. Retain the first 16 modes per span, then 32. Switch the neighbouring bridge port off before attributing an isolated spike to a neighbour.

| Case | `start_ms` | `ramp_ms` |
| --- | --- | --- |
| HRP-01 | -60 | 10 |
| HRP-02 | -60 | 40 |
| HRP-03 | 200 | 10 |
| HRP-04 | 200 | 40 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`span_mm`, `projection_J`, `neighbour_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure switch peak, energy left in the short span and neighbour power after 300 ms. Reject new energy beyond disc work.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument HRP
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hrp
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hrp -- HRP-01 48000 128 1
```

Keep HRP on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

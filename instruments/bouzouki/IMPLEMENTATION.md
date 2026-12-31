# Bouzouki · Downstroke versus upstroke across octave courses

**BZK · I-075 · Proposed implementation 28/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BZK"`, call `start(48000, 50, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.289211, centroid 499.844726 Hz and PCM SHA-256 `db7c79c5ae868831d125fdd0737ccb244ef08215619b885a09a9317e8d38bc9c`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_bzk.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Keep physical string positions fixed. Swap encounter order on each stroke and carry both residual phases through the next release.

**State and update order.** Keep course phases and a direction bit. Schedule encounters from 1.5 mm spacing at 1 m/s. Alternate order using the original clock epoch and integer stroke index, preserving residual motion at each crossing.

**Limiting-case test.** Direction changes the sign of relative encounter time. Simultaneous symmetric excitation from identical snapshots is invariant under course exchange.

## Run the comparisons

Compare unison and octave pairs at 6, 10 and 14 strokes/s. Repeat with zero spacing and identical impedances.

| Case | `strokes_Hz` | `interval_st` |
| --- | --- | --- |
| BZK-01 | 6 | 0 |
| BZK-02 | 6 | 12 |
| BZK-03 | 10 | 0 |
| BZK-04 | 10 | 12 |
| BZK-05 | 14 | 0 |
| BZK-06 | 14 | 12 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`delay_ms`, `odd_peak_rel`, `even_share`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure alternating peak contrast and even-harmonic share. Reject alternating loudness in the perfectly symmetric zero-spacing control after accounting for residual phase.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BZK
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bzk
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bzk -- BZK-01 48000 128 1
```

Keep BZK on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

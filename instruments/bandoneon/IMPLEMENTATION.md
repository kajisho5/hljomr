# Bandoneon · One button, two different pitches

**BDN · I-075 · Proposed implementation 69/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the free-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BDN"`, call `start(48000, 62, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.188905, centroid 439.846341 Hz and PCM SHA-256 `bb8073a6bd748ab46a264d5cfa3e172178ab6c08a8c498e6f97e893ce5e8763c`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_bdn.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Associate separate valve and reed states with each side of a bisonoric button. Let pressure direction choose the upstream side without copying oscillator phase.

**State and update order.** Keep two independently tuned oscillators and directional valve states. Push first, draw at 300 ms and push again after the interval. Close only the inactive air port. The single-state control changes stiffness and records its work.

**Limiting-case test.** Each isolated tongue retains its own free frequency through valve closure. On short return use the original push phase advanced through the gap. No phase copy between reeds.

## Run the comparisons

Use 220 Hz on push and 247 Hz on draw. Reverse at 300 ms, then reverse again after 25 or 100 ms. Compare a single retuned reed.

| Case | `return_ms` | `tongues` |
| --- | --- | --- |
| BDN-01 | 25 | pair |
| BDN-02 | 25 | retuned |
| BDN-03 | 100 | pair |
| BDN-04 | 100 | retuned |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`push_phase_rad`, `draw_J`, `return_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure old-pitch tail, new-pitch onset and gap. Reject a swept intermediate pitch when only two fixed reeds are connected.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BDN
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bdn
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bdn -- BDN-01 48000 128 1
```

Keep BDN on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

# Tenor trombone · Losing resonance on a moving slide

**TBN · I-075 · Proposed implementation 53/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the lip path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "TBN"`, call `start(48000, 53, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.077777, centroid 262.192870 Hz and PCM SHA-256 `b40f6f3c62c2f401ccf25d9e53bd007a97125a064bf440f383da03062007c21c`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_tbn.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** For slide motion x use acoustic length L+2x. Transport stored waves through the moving boundary and track lip phase independently of the moving resonance.

**State and update order.** Store incident waves and endpoint phase. Advance x from 0 to 0.15 m and back, evaluate travel at L+2x and update the moving boundary once per substep. Charge any change in stored energy to the slide or interpolation loss.

**Limiting-case test.** At full extension the added path is 0.30 m. Returning to rest recovers the original static resonance. A stationary slide does no work.

## Run the comparisons

Move 150 mm in 100, 300 and 900 ms, then reverse. Compare a static series of lengths and a two-reader crossfade with the same endpoint pitches.

| Case | `travel_ms` | `reader` |
| --- | --- | --- |
| TBN-01 | 100 | moving |
| TBN-02 | 100 | crossfade |
| TBN-03 | 300 | moving |
| TBN-04 | 300 | crossfade |
| TBN-05 | 900 | moving |
| TBN-06 | 900 | crossfade |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`length_m`, `phase_rad`, `slide_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure loss-of-lock duration and discontinuity in pressure. Reject clicks at integer tap crossings or a history change caused by block size.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument TBN
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tbn
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_tbn -- TBN-01 48000 128 1
```

Keep TBN on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

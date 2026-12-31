# Bass flute · A folded head joint at constant travel time

**BFL · I-075 · Proposed implementation 33/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the jet path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BFL"`, call `start(48000, 55, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.201094, centroid 235.860584 Hz and PCM SHA-256 `ad61c800e7a26af6d92048b6c0922b6a59c050e696cc461325a70a128de62a9f`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_bfl.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Represent straight and curved sections as separate passive two-port elements. Assign any added loss only to the bend and compensate total acoustic length.

**State and update order.** Store incoming and outgoing pressure per section. Apply sqrt(roundtrip) each way across the bend. Use the same factor on a matched straight section. In long mode add 30 mm without compensation and log the extra transit.

**Limiting-case test.** An isolated matched pulse crossing twice returns with the requested amplitude ratio. Removing bend loss at equal delay recovers the straight control.

## Run the comparisons

At C3 use round-trip bend gains 1, 0.98 and 0.95. Compare a straight tube with matched attenuation and an uncorrected longer tube.

| Case | `roundtrip` | `route` |
| --- | --- | --- |
| BFL-01 | 1 | fold |
| BFL-02 | 1 | straight |
| BFL-03 | 1 | long |
| BFL-04 | 0.98 | fold |
| BFL-05 | 0.98 | straight |
| BFL-06 | 0.98 | long |
| BFL-07 | 0.95 | fold |
| BFL-08 | 0.95 | straight |
| BFL-09 | 0.95 | long |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`return_ms`, `return_ratio`, `loss_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure half-power width of the first resonance and minimum sustaining jet speed. Reject a bend-specific inference if a scalar attenuator explains the entire effect.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BFL
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bfl
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bfl -- BFL-01 48000 128 1
```

Keep BFL on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

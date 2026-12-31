# Viola da gamba · A tied fret and a lossy finger

**VDG · I-075 · Proposed implementation 18/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the bow path](../../shared/voices/src/bow.rs) at `StringPair::tick`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "VDG"`, call `start(48000, 50, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.316731, centroid 475.412262 Hz and PCM SHA-256 `4e4b129d7a73acbffe249ada49bce9754cc766041cc15b72012879370c905aa6`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_vdg.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Represent a fret as a one-sided support and the finger behind it as a separate dashpot. Include the short segment in the boundary work.

**State and update order.** Keep short-span velocity, finger heat and fret compression. Apply nonnegative fret force, then a finger reaction −cv over the patch behind it. Integrate c v² over time and stop bow work at 600 ms.

**Limiting-case test.** An open fret has no reaction. A blocked short span produces no finger heat. Count a sustained closure as one contact.

## Run the comparisons

Set finger distance behind the fret to 3, 6 and 9 mm. Lift the bow at 600 ms and repeat with a rigid single support.

| Case | `behind_mm` | `support` |
| --- | --- | --- |
| VDG-01 | 3 | split |
| VDG-02 | 3 | rigid |
| VDG-03 | 6 | split |
| VDG-04 | 6 | rigid |
| VDG-05 | 9 | split |
| VDG-06 | 9 | rigid |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`contacts_count`, `finger_J`, `residual_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure fret contacts and 300 ms residual sympathetic power. Reject a result unchanged when the short segment is completely blocked but credited to that segment.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument VDG
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_vdg
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_vdg -- VDG-01 48000 128 1
```

Keep VDG on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

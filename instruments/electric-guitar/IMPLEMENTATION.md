# Electric guitar · Pickup position in physical coordinates

**EGT · I-075 · Proposed implementation 21/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "EGT"`, call `start(48000, 55, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.287418, centroid 473.415954 Hz and PCM SHA-256 `4ecf4ac891ba2123afc75933ce162d5259dfc279b56e65ff28ae4d5d3398cbc2`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_egt.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Integrate string velocity over two 6 mm windows centred 0.08 and 0.24 open lengths from the bridge. Keep these distances fixed in millimetres after fretting.

**State and update order.** Carry 16 string modes. Compute active length L0·2^(−fret/12). Integrate each velocity mode over the two windows analytically. In scaled mode move centres with active length, in inverted mode negate only the second fixed coil output.

**Limiting-case test.** Scaled and fixed centres agree for the open string. All mechanical traces agree across pickup variants. Identical co-located opposed windows sum to zero.

## Run the comparisons

Pluck A2 open and at fret 12. Compare fixed windows, normalized windows and reversed electrical polarity on one coil.

| Case | `fret` | `coil` |
| --- | --- | --- |
| EGT-01 | 0 | fixed |
| EGT-02 | 0 | scaled |
| EGT-03 | 0 | inverted |
| EGT-04 | 12 | fixed |
| EGT-05 | 12 | scaled |
| EGT-06 | 12 | inverted |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`coil1_Vrel`, `coil2_Vrel`, `null_Hz`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Compare partials 1–16 and the first cancellation frequency. Reject any change of mechanical string decay when only the observation polarity changes.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument EGT
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_egt
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_egt -- EGT-01 48000 128 1
```

Keep EGT on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

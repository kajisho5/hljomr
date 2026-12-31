# Steel-string acoustic guitar · Pick width versus the air resonance

**AGT · I-075 · Proposed implementation 20/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "AGT"`, call `start(48000, 52, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.238821, centroid 265.412191 Hz and PCM SHA-256 `065dc0dd768e18b3b2e7a68c65420415b6c32d6058350972bc84bd92aeee8589`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_agt.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Average the transverse mode over a finite pick width. Send the resulting bridge force to separate top and air modes linked by displaced volume.

**State and update order.** Use n=1…18 and project the pick by sin(nπ/d) sinc(nπw/(2L)), with sinc(x)=sin(x)/x. Drive top velocity into cavity flow with signed area and reflect its pressure before microphone summation.

**Limiting-case test.** The d-th input coefficient vanishes at every tested width. Changing the air pole leaves this coefficient unchanged. The zero-width limit recovers point sampling.

## Run the comparisons

Pluck open E2 at L/5, L/7 and L/9 with widths 1 and 5 mm. Shift the air resonance by 10% without moving the pick.

| Case | `denominator` | `width_mm` |
| --- | --- | --- |
| AGT-01 | 5 | 1 |
| AGT-02 | 5 | 5 |
| AGT-03 | 7 | 1 |
| AGT-04 | 7 | 5 |
| AGT-05 | 9 | 1 |
| AGT-06 | 9 | 5 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`node_index`, `source_dB`, `air_Pa`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Track the fifth, seventh and ninth partial notches at the string and microphone. Reject an air-induced notch reported as a string node.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument AGT
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_agt
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_agt -- AGT-01 48000 128 1
```

Keep AGT on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

# Pipe organ · A held pipe during chord entry

**ORG · I-075 · Proposed implementation 63/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the jet path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "ORG"`, call `start(48000, 60, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.161729, centroid 280.186024 Hz and PCM SHA-256 `4efc6c5937ebdcd4fd7a0de5f2d02ec567f33e89e3e6bd447360596a582aae9c`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_org.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Feed three flue pipes from a finite wind chest with valve-dependent inlet flows. Integrate supply minus total consumption and preserve each jet delay.

**State and update order.** Keep three jet histories, valve areas and chest pressure. Use the first key at zero and two additions at 400 ms and 400+stagger. Integrate net supply flow against chest compliance after evaluating all valves at the same trial pressure.

**Limiting-case test.** With regulated pressure the first pipe follows its solo trace. Exchange simultaneous identical additions without changing chest pressure. Sealed valves consume no air.

## Run the comparisons

Hold one pipe for 400 ms, then open the other two together or 25 ms apart. Compare regulated and finite supplies at equal initial pressure.

| Case | `stagger_ms` | `supply` |
| --- | --- | --- |
| ORG-01 | 0 | regulated |
| ORG-02 | 0 | chest |
| ORG-03 | 25 | regulated |
| ORG-04 | 25 | chest |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`chest_Pa`, `first_Hz`, `dip_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure the held pipe’s minimum level, chest pressure and new-pipe starting order. Reject a pressure dip with an ideal prescribed source.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument ORG
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_org
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_org -- ORG-01 48000 128 1
```

Keep ORG on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

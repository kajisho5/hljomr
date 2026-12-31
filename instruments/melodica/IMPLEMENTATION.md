# Melodica · Breath sharing during clustered key entry

**MLD · I-075 · Proposed implementation 70/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the free-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "MLD"`, call `start(48000, 64, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.163271, centroid 443.251700 Hz and PCM SHA-256 `90330012598089f53c5f3ffb6550e9a6f6262f63e8ec06fea134e309eca7d679`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_mld.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Put one inlet resistance before the melodica chamber. Integrate valve-specific flow and return the common pressure to the active reeds.

**State and update order.** Keep five reed states and one chamber pressure. Compute inlet flow (Ps−P)/R, open extra valves in a common event at 250 ms and update pressure from net flow. Preserve the first key state and compare to a clamped chamber.

**Limiting-case test.** With no additions there is no event discontinuity. Under fixed pressure the first reed trace is independent of key count. Equal pressure drop and doubled R halve inlet flow.

## Run the comparisons

Hold one key and open 0, 2 or 4 others together at 250 ms. Vary inlet resistance by a factor of two. Repeat with fixed chamber pressure.

| Case | `added_count` | `inlet_ratio` |
| --- | --- | --- |
| MLD-01 | 0 | 1 |
| MLD-02 | 0 | 2 |
| MLD-03 | 2 | 1 |
| MLD-04 | 2 | 2 |
| MLD-05 | 4 | 1 |
| MLD-06 | 4 | 2 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`inlet_m3s`, `dip_Pa`, `first_cent`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure first-key flow fraction and drop in level. Reject a change in the first valve’s flow under a fixed pressure difference and identical valve state.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument MLD
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_mld
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_mld -- MLD-01 48000 128 1
```

Keep MLD on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

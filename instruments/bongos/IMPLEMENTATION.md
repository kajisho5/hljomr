# Bongos · Coupling through the bongo block

**BNG · I-075 · Proposed implementation 85/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BNG"`, call `start(48000, 62, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.377331, centroid 522.655210 Hz and PCM SHA-256 `5c2e15a10044664b519c40fabd314ad776872e8c546302a5080dd0453e9e48f7`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_bng.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Connect the two rims by a spring and dashpot acting on relative motion. Keep enclosed air paths separate and suppress acoustic crosstalk for the first test.

**State and update order.** Retain two independent cavity pressures and rim states. Apply opposite forces proportional to kΔx+cΔv at the block. Remove both terms for zero coupling. Keep receiver and striker observations collocated for the reversed small impulse.

**Limiting-case test.** Disconnected partner stays silent. Common-mode motion gives zero link force. For the linearized network swap impulse and velocity ports and check reciprocity.

## Run the comparisons

Strike only the small drum. Test 0, 1 and 2 times coupling stiffness, removing the dashpot as well in the disconnected case. Reverse the hit as a small-signal check.

| Case | `link_ratio` | `hit` |
| --- | --- | --- |
| BNG-01 | 0 | small |
| BNG-02 | 0 | large |
| BNG-03 | 1 | small |
| BNG-04 | 1 | large |
| BNG-05 | 2 | small |
| BNG-06 | 2 | large |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`block_J`, `heat_J`, `other_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure latency and peak velocity of the unplayed head. Reject any response with the connector and air paths disabled.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BNG
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bng
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bng -- BNG-01 48000 128 1
```

Keep BNG on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

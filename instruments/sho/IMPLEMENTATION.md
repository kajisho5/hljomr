# Shō · A held pipe as a pressure probe

**SHO · I-075 · Proposed implementation 2/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the free-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "SHO"`, call `start(48000, 72, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.262593, centroid 629.822344 Hz and PCM SHA-256 `df11e15a030cf26c85f15fac58c1341bba4c58fbc421341e1652f82de6cf3a10`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_sho.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Represent each reed by a signed opening and its own pipe pressure. Subtract all branch flows from one chamber supply. Keep pipe states alive when the player changes breath direction.

**State and update order.** Keep five pipe states and a chamber pressure P. Integrate C dP/dt=(Ps−P)/Rs−ΣUi with all gates evaluated at one pressure iterate. Open 1,3,5 branches, remove pairs at 900 and 1150 ms. Centre the optional supply reversal at 780 ms. Separate mode duplicates the calibrated single-pipe source.

**Limiting-case test.** A sealed new branch leaves the first pipe unchanged. Permute the branch indices including initial states and recover the same total flow. An independent first branch cannot react to the added gates.

## Run the comparisons

Hold one pipe for 400 ms, add two then four, then release the additions in reverse order. Repeat with independent pressure sources adjusted to the same solo level.

Use five test pipes at 440, 494, 554, 659 and 740 Hz and a 120 mL common volume. These are bench resonances. Start with a 600 Pa supply through 2 × 10⁶ Pa·s/m³ resistance. Set branch areas to 1 mm² for the first trial. Add branches in pairs at 400 and 650 ms. Keep the pressure port before any signal multiplier. Reverse supply polarity over 80 ms in a second run and compare branch order after restoring the initial pressure. Change the opening order without changing total area as a symmetry check.

| Case | `supply` | `breath` |
| --- | --- | --- |
| SHO-01 | plenum | hold |
| SHO-02 | plenum | reverse |
| SHO-03 | separate | hold |
| SHO-04 | separate | reverse |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`held_Pa`, `held_m3s`, `dip_Pa`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure the first pipe’s pressure dip and cents shift before the new pipes reach steady state. Reject a shared gain effect that changes no branch flow.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument SHO
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_sho
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_sho -- SHO-01 48000 128 1
```

Keep SHO on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

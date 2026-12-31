# Snare drum · Wire chatter tied to the bottom skin

**SNR · I-075 · Proposed implementation 7/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the membrane path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "SNR"`, call `start(48000, 56, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.439167, centroid 1499.659154 Hz and PCM SHA-256 `a9268734cb04665918c7b339133733bc5f3254e190259f6c227ad657835d4672`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_snr.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Project the lower skin onto eight locations along each of four tensioned wires. Apply equal and opposite unilateral reactions. Feed the lower skin from the upper one through cavity pressure.

**State and update order.** Keep four wire modal banks, bottom and top skin states and a previous-contact bit per station. Read bottom minus wire displacement minus gap. Scatter each impulse through its two shapes and advance bits after convergence. Cluster rising edges by elapsed time from the first edge.

**Limiting-case test.** A sustained compression counts once per station. Detached wires from rest have zero energy. Repeat identical penetrations on the finer grid and compare total force.

## Run the comparisons

Strike at 1 and 3 m/s with 0, 0.2 and 0.5 mm gaps. Compare detached wires and a noise burst matched to the first 20 ms.

Use four 0.28 m wires with fundamental frequencies of 160, 165, 170 and 175 Hz. Place contact points at fractions j/9 for j = 1…8, then use j/17 for j = 1…16. Normalize distributed stiffness by contact length. Start the heads at 190 and 260 Hz for the first two-mode check. Count one event per transition into compression per location. Merge consecutive simultaneous events into clusters within 0.25 ms before comparing resolutions. Full wire and membrane contact is established work, including [Bilbao et al., section 8](https://arxiv.org/abs/1405.2589).

| Case | `impact_mps` | `gap_mm` |
| --- | --- | --- |
| SNR-01 | 1 | 0 |
| SNR-02 | 1 | 0.2 |
| SNR-03 | 1 | 0.5 |
| SNR-04 | 3 | 0 |
| SNR-05 | 3 | 0.2 |
| SNR-06 | 3 | 0.5 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`events_count`, `wire_J`, `bottom_mps`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure last impact time and 2–10 kHz energy after 100 ms. Reject impacts at strictly positive separation or a wire contribution with the wires removed.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument SNR
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_snr
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_snr -- SNR-01 48000 128 1
```

Keep SNR on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

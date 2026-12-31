# Baritone saxophone · Bell and low tone holes as separate sources

**BSX · I-075 · Proposed implementation 47/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the single-reed path](../../shared/voices/src/pipe.rs) at `Voice::pipe`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "BSX"`, call `start(48000, 46, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.168585, centroid 139.351230 Hz and PCM SHA-256 `e0c492a4237c6b83d5200ce16b26c6550050739b7c9afe329167b19b11ab6546`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_bsx.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Compute branch flow at each open hole and sum radiation at a receiver after applying individual distances. Return the local hole loads to the bore.

**State and update order.** Order fingerings from lowest upward. Store a radiation-flow history per open hole and bell. Compute distance delays and inverse-distance weights from each source to the 1 m receiver. Sum delayed taps after solving all local loads.

**Limiting-case test.** Changing receiver or muting observation taps must preserve all upstream states. A closed hole radiates zero through-flow. Coincident test sources share one delay.

## Run the comparisons

Use the lowest three fingerings. Move a virtual receiver from the bell axis to the key side at 1 m, then mute only the hole radiation taps.

| Case | `fingering_index` | `listener` |
| --- | --- | --- |
| BSX-01 | 0 | axis |
| BSX-02 | 0 | side |
| BSX-03 | 1 | axis |
| BSX-04 | 1 | side |
| BSX-05 | 2 | axis |
| BSX-06 | 2 | side |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`bell_Pa`, `holes_Pa`, `arrival_ms`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure bell-to-hole power and arrival lag. Reject changes to inlet impedance caused solely by moving the receiver.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument BSX
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bsx
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_bsx -- BSX-01 48000 128 1
```

Keep BSX on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

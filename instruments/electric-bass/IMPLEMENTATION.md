# Electric bass · A moving sequence of fret collisions

**EBS · I-075 · Proposed implementation 22/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "EBS"`, call `start(48000, 33, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.260797, centroid 110.788941 Hz and PCM SHA-256 `329ea4108058ddf83d6753392e364a064287d3780348ca968d91ac12dd8de290`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_ebs.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** For each fret use its measured or assumed clearance from the rest string and the modal displacement at that coordinate. Store the ordered list of first touches.

**State and update order.** Cache the first 20 positions L(1−2^(−j/12)) from the nut. Set linear clearance through the specified action at L/2. Advance the active set jointly and store only rising edges, sorted by fractional event time then fret number. Single mode keeps fret 12.

**Limiting-case test.** At fret 12 recover the requested gap. No events with barriers off. A localized static penetration test loads only stations above clearance.

## Run the comparisons

Release the E1 string from 3 mm displacement with fret-12 actions of 1, 2 and 3 mm. Compare a single equivalent stop and a contact-free run.

| Case | `action_mm` | `barrier` |
| --- | --- | --- |
| EBS-01 | 1 | frets |
| EBS-02 | 1 | single |
| EBS-03 | 1 | none |
| EBS-04 | 2 | frets |
| EBS-05 | 2 | single |
| EBS-06 | 2 | none |
| EBS-07 | 3 | frets |
| EBS-08 | 3 | single |
| EBS-09 | 3 | none |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`first_fret`, `impulse_Ns`, `buzz_dB`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Compare collision count by fret and high-band energy over 80 ms. Reject buzz caused by simultaneous artificial contact at every fret.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument EBS
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ebs
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_ebs -- EBS-01 48000 128 1
```

Keep EBS on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

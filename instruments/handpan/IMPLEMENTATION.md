# Handpan · Ding, tone fields and the gu opening

**HDP · I-075 · Proposed implementation 78/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the metal path](../../shared/voices/src/struck.rs) at `Voice::strike`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "HDP"`, call `start(48000, 50, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.231628, centroid 223.995657 Hz and PCM SHA-256 `eb6245533090ad6308940a75cebd67b5a327696019457e4e8da45796765dbe59`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_hdp.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Project centre and outer fields onto a common cavity using signed area participation. Include neck inertance at the underside opening and one direct shell path.

**State and update order.** Track central and outer coordinates, cavity compression and underside neck flow. Integrate signed area flux minus neck flow, and separately compute shell reaction from relative motion. Remove each path at both ends in its control.

**Limiting-case test.** No-air clamps pressure and removes neck storage. The isolated neck-compliance frequency follows sqrt(open area) at fixed effective length. Equal shell motion cannot stretch the link.

## Run the comparisons

Strike the centre with the opening at 100, 75 and 50% area. Repeat with the shell link removed, then with the cavity pressure clamped.

| Case | `opening_pct` | `path` |
| --- | --- | --- |
| HDP-01 | 100 | both |
| HDP-02 | 100 | no_shell |
| HDP-03 | 100 | no_air |
| HDP-04 | 75 | both |
| HDP-05 | 75 | no_shell |
| HDP-06 | 75 | no_air |
| HDP-07 | 50 | both |
| HDP-08 | 50 | no_shell |
| HDP-09 | 50 | no_air |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`neck_m3s`, `shell_J`, `outer_J`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Measure outer-field velocity and cavity frequency. Reject a cavity-mediated transfer that survives pressure clamping with the shell path removed.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument HDP
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hdp
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_hdp -- HDP-01 48000 128 1
```

Keep HDP on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

# Koto · Slip memory at a movable bridge

**KTO · I-075 · Proposed implementation 1/100** · [All assignments](../../docs/disclosure/I-075/) · [Execution contract](../../docs/disclosure/I-075/contract.md) · [Prior work](DESIGN.en.md#prior-work-to-compare)

## Start with the control

Start in [the instrument setup](voice.rs) and [the pluck path](../../shared/voices/src/struck.rs) at `Voice::pluck`. Follow [Voice::raw_sample](../../shared/voices/src/lib.rs) through to the output. In the control, select `BANK` by `code() == "KTO"`, call `start(48000, 57, 0.72)`, render one second, then `release()` and render another second. Use the probe path without the preview fade. The public API exposes audio. Keep proposed internal state in the offline solver.

The [I-059 row](../../docs/disclosure/I-059/results.csv) at that input has peak 0.295069, centroid 589.032414 Hz and PCM SHA-256 `3ab2ff1348393a685bbe7e9c81adba6401cc3c160dcd9ba34e1c9f93c7b4b76e`. This identifies the archived control. Apply the separate gesture below only in the experiment.

[Original plan](DESIGN.md) · [Mechanism and experimental limits](DESIGN.en.md) · [Shared equations](../../docs/disclosure/I-074/protocol.md)

## Build a separate Rust experiment

Create `shared/voices/examples/i075_kto.rs` in the experiment branch. Use an example-local `State` for the following quantities. Start from rest unless the trial specifies a preparation. First write the limiting-case test below. Then implement the state transition and only then the observer.

**Mechanism.** Split the string at the ji. For each span of length L, add sqrt(L²+h²)−L to its extension. Transfer rest length between spans only while the tension ratio exceeds exp(μθ), conserving total rest length.

**State and update order.** Store two unstretched lengths and accumulated slip. Set L0=L/(1+50/10000). Replace the short path by 2 hypot(0.125,h), evaluate T=EA(path/L0−1), then bisect transferred length with the receiving span gaining exactly what the other loses. Bracket by equal tension, skip slack states. Derive f=sqrt(T/μ)/(2L) on the speaking side.

**Limiting-case test.** Zero press keeps 50 N and zero slip. With zero friction both tensions agree at each static point. Recover the initial pitch after unloading in that limit.

## Run the comparisons

At 200 ms press the short span 0, 5 or 10 mm and return in 120 ms. Compare μθ = 0 and 0.12 at matched peak pitch.

Use a 0.75 m speaking span and a 0.25 m span behind the bridge, initially 50 N each, EA = 10 kN. Choose line density to match the target pitch on the speaking span. Press the midpoint of the short span, using two half-length segments for the extra length. At every step compute the two trial tensions and compare the larger with the smaller. If their ratio exceeds exp(μθ), shift unstretched length toward the high-tension side until equality, using bisection. Track sliding distance and frictional work. Run the displacement test first, then adjust the maximum displacement for a matched-pitch comparison. Use a separate 1 mm/s sweep with a static equilibrium solve for the reversible limit.

| Case | `press_mm` | `mu_theta` |
| --- | --- | --- |
| KTO-01 | 0 | 0 |
| KTO-02 | 0 | 0.12 |
| KTO-03 | 5 | 0 |
| KTO-04 | 5 | 0.12 |
| KTO-05 | 10 | 0 |
| KTO-06 | 10 | 0.12 |

The table specifies primary inputs. For each applicable row also run the paired controls and refinements above. Log **`slide_mm`, `sound_N`, `loop_cent_mm`** along with the common energy ledger. Preserve per-port traces before mixing. Record units, event windows and undefined values using the [report format](../../docs/disclosure/I-075/contract.md#results).

**Interpretation.** Plot sounding-side cents against left displacement on both branches. Reject a persistent loop with friction and all other losses removed in the quasistatic limit.

## Review and rollback

Run this now to retrieve the inputs and check the plan from the repository root.

```sh
python3 docs/disclosure/I-075/verify.py --instrument KTO
```

After implementing the proposed example, test it and reproduce the first case.

```sh
cargo test --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_kto
cargo run --release --locked --offline --manifest-path shared/voices/Cargo.toml --example i075_kto -- KTO-01 48000 128 1
```

Keep KTO on the original path while evaluating the candidate. Submit the comparison, worst failure and missing calibration with the experiment. If the checks fail, keep the negative result and drop the example from the candidate build. Revert any later integration separately. Preserve the original probe, its data and the published record.

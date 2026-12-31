# From a proposed mechanism to a reproducible comparison

[Assignments](README.md) · [Primary inputs](cases.csv) · [Physics equations and test protocol](../I-074/protocol.md)

## Boundaries

The I-075 plans describe offline experiments. Every new dimension, coefficient, tolerance and timing is a **trial assumption** unless a separate measurement is cited. No new mechanism has been rendered, calibrated or selected for release here. Existing outputs, patents and listening evidence answer different questions. Compare each proposed signal path with the linked publications before implementation and record remaining gaps. A licence or published design cannot establish freedom to operate.

Use one branch and a small reviewable change for a mechanism. Keep the working instrument available as the control. The new example belongs to the crate named in the assignment. Keep experiment-only types there, in a submodule if necessary. Private members in library modules are unavailable to examples. Use a local reduced model or a narrowly scoped diagnostic in a separate test build. Avoid making internals public just to collect counters. Do not enable a second copy of a resonance already produced by the control.

## Reproduce the control

Use a full checkout, Cargo with the committed lockfiles, sccache when installed and Python with NumPy. Run the relevant block below from the repository root in Bash. The pipelines consume binary data directly. Keep local output in a new temporary directory. The checks compare archived probe rows, so investigate compiler, target, numerical and formatting differences before interpreting a mismatch. Do not regenerate the reference in place.

```bash
set -eo pipefail
if command -v sccache >/dev/null; then export RUSTC_WRAPPER=sccache; fi
out=$(mktemp -d)
ref=docs/disclosure/I-059

# 98 instruments
(cd shared/voices && cargo run --release --offline --locked -- probe | python3 measure.py) > "$out/results.csv"
cmp "$out/results.csv" "$ref/results.csv"

# VLN
(cd instruments/violin && cargo run --release --offline --locked --example probe | python3 measure.py) > "$out/violin.csv"
cmp "$out/violin.csv" "$ref/violin.csv"

# PNO
(cd instruments/piano/physics && cargo run --release --offline --locked --example felt | python3 examples/felt.py) > "$out/felt.csv"
cmp "$out/felt.csv" "$ref/felt.csv"
```

For 98 voices the reference includes an unscaled mono PCM digest. The other two probes compare numerical summaries. Neither check validates a new mechanism. The prescribed pitch, model gain, optional protection, radiation filter and any empirical residuals belong in the control inventory. For a coupled prototype log the unprotected internal signal and the final output separately. Run the existing [Research checks](../../../.github/workflows/research.yml) when affected.

## Interface to implement

An example accepts four positional arguments, for example `KTO-04 48000 128 1`. The first selects a row from cases.csv. The remaining arguments are sample rate in Hz, frames per block and seed. Validate the case prefix, both axes and all numeric bounds before allocating state. Reject mismatched instruments, unknown labels, zero sizes and nonfinite values. Read static parameters once. Use f64 for the reference. Convert ms, mm, mm², cm², mL, kPa, degrees and percent to SI at the boundary. A ratio of 1 retains the nominal value. Record that value and its source. If a missing constant prevents evaluation, report it as unresolved or vary a clearly labelled assumption. Never fill it from the desired outcome.

Use the I-074 setup unless the instrument page overrides it. A primary row specifies a gesture. It does not enumerate the additional controls, event forks, refinements or repetitions. A control that changes only the observer should reuse one mechanical trajectory. A changed load requires a new solve. Use a common initial state and drive for each pair. If matching a quantity requires adjusting a second control, save its value, bracket, error and stop criterion. Default to 1% relative mismatch for nonzero matching targets and report unsuccessful matches.

Suggested ownership and order for the experiment are shown below. All capacities come from a validated configuration. Extend pre-roll to cover the earliest negative event and translate all event times by the same amount. Keep the physical zero in logged timestamps.

```text
prepare(config, case, rate, block, seed)
    derive geometry, port matrices, loss terms, event queue and scratch capacity
    construct rest state and independent observer, check units and positive masses
    run preparation, save complete snapshot including queues, histories and RNG
for each condition from the assignment
    restore snapshot, configure the selected intervention
    for each block, including a short last block
        for each sample at absolute frame n
            consume events in timestamp order, group simultaneous contacts
            read incoming waves and positions without mutating the old state
            solve coupled midpoint loads and reactions in scratch
            check convergence, flow balance, finite values and capacity
            commit outgoing waves and modes once, integrate work and heat
            sample port traces before summation, update the output observer
    reduce traces, serialize one result per condition, retain failures
```

Use integer frame indices for the external clock. Round event times to the nearest frame, with half frames rounded up. Resolve collisions inside a step when the onset matters. Subdivide around discontinuities and count all solver failures. A fixed maximum of 12 midpoint iterations and normalized residual 1e−8 are initial settings for smooth reference steps. For scalar equilibrium use a separate bracketed solve, up to 64 bisections and relative force residual 1e−10. Test endpoint and zero-load solutions first. If a solve fails, retain the first failing state and stop the affected case. Do not hide it with an output limiter. Keep allocation, locking, file access and formatting outside audio processing. Check capacity explicitly.

## Results

Use JSON Lines on stdout for proposed experiments and diagnostics on stderr. One line represents one condition. Record these fields in every line.

| Field | Meaning |
| --- | --- |
| case, condition, revision | Primary ID, unique variant such as primary or no_return, full tested source revision |
| rate_hz, block_frames, seed, resolution | Actual configuration including grid or retained modes |
| inputs, assumptions | Named axis values, event sequence, geometry, constants and origin of each assumption |
| observed, windows | The three case-specific names from cases.csv, any other required observables, window bounds in seconds and reduction method |
| energy | Initial and final stores, signed external work, positive input, heat, radiation, projection loss and imbalance in joules or explicitly normalized units |
| diagnostics | Iteration and event maxima, overflow count, first failed frame, peak, nonfinite count and missing-data reasons |
| status, reason | measured, failed, inconclusive or unrun, with a specific explanation |

Use UTF-8 and finite JSON numbers. Use null with a reason for a missing event, censored decay or unresolved frequency. A count of zero is a measurement. A missing measurement cannot be a zero. Each tuple of case, condition, revision, rate, block, seed and resolution must be unique. Record the three named outputs and keep additional traces required by the assignment. Suffixes denote units. `rel` means a normalized value, `ratio` and `share` are dimensionless, `pct` is 100 times a fraction, `cent` is 1200 log₂(f/fref), `m3s` is m³/s, `mps` is m/s and `Paps` is Pa/s. State the reference for dB, voltage, pitch, normalized impedance and phase. Keep raw observations local under the repository publication rules.

## Decision sequence

1. Verify geometry, rest, known limits and units first. Run the instrument's limiting tests, isolated return path and competing explanation. For algebraic identities start with absolute error ≤ 1e−12 times max(1, reference magnitude) in normalized f64 coordinates. Use event discretization or convergence bounds for measured quantities. Do not apply the algebraic tolerance to acoustic measurements.
2. Integrate the [energy ledger](../I-074/protocol.md#coupling-and-energy). Include projection loss exactly once. Reject unexplained growth, unresolved contacts and nonfinite states. For a passive zero-input test from rest require zero response. Report the worst residual and where it occurred.
3. Repeat at 48 and 96 kHz with 64, 128 and 257 frame blocks. Use seeds 1–4 for stochastic paths and one seed for deterministic paths. Hold the random sequence fixed across block sizes at each rate. Double the relevant mesh or modal resolution. At fixed rate, seed and resolution a scalar sample loop should give identical output across blocks. Report the first difference. Compare physical observables across rates on aligned time windows.
4. Estimate uncertainty by the largest change in the paired effect under refinement and seed changes. A sign reversal or effect no larger than this variation is inconclusive. Check the stated falsifier even when the sound is appealing. Separate an expected physical null from a failed numerical test. Keep altered and original sounds available for level-matched, randomized listening on unused gestures with fixed microphones. Record actual human feedback separately.
5. Report status per case and unresolved controls. If integrating later, use a separate change with the original path selectable, compare actual rendered output and rerun unaffected baselines. Remove the experimental routing to roll back. Do not overwrite published references. Record rejected hypotheses alongside supported ones under a new study ID.

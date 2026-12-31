// EXP-VCL-001 · initial research parameters, not measured constants.
Setup {
    code: "VCL",
    midi: 43,
    gain: 0.349932,
    model: Model::Bow {
        open: &[36, 43, 50, 57],
        contact: 0.091,
        friction: 2.36,
        body: 175.0,
        air: 102.0,
    },
}

// EXP-VLA-001 · initial research parameters, not measured constants.
Setup {
    code: "VLA",
    midi: 55,
    gain: 0.29565,
    model: Model::Bow {
        open: &[48, 55, 62, 69],
        contact: 0.115,
        friction: 2.36,
        body: 385.0,
        air: 240.0,
    },
}

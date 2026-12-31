// EXP-ERH-001 · initial research parameters, not measured constants.
Setup {
    code: "ERH",
    midi: 62,
    gain: 0.415,
    model: Model::Bow {
        open: &[62, 69],
        contact: 0.133,
        friction: 1.695,
        body: 785.0,
        air: 435.0,
    },
}

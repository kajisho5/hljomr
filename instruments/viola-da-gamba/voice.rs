// EXP-VDG-001 · initial research parameters, not measured constants.
Setup {
    code: "VDG",
    midi: 50,
    gain: 0.249,
    model: Model::Bow {
        open: &[38, 43, 48, 52, 57, 62],
        contact: 0.138,
        friction: 2.265,
        body: 257.0,
        air: 155.0,
    },
}

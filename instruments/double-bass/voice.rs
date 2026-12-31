// EXP-DBS-002 · revised research parameters, not measured constants.
Setup {
    code: "DBS",
    midi: 33,
    gain: 0.224193,
    model: Model::Bow {
        open: &[28, 33, 38, 43],
        contact: 0.157,
        friction: 3.12,
        body: 108.0,
        air: 64.0,
    },
}

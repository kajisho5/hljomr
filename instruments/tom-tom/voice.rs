// EXP-TOM-001 · initial research parameters, not measured constants.
Setup {
    code: "TOM",
    midi: 50,
    gain: 0.164186,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.46,
        contact_ms: 0.69,
        sweep: 0.27,
        rattle: 0.083,
        ratios: &[1.0, 1.39, 1.61, 2.04, 2.66, 3.71, 5.3],
    },
}

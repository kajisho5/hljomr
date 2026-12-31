// EXP-CNG-001 · initial research parameters, not measured constants.
Setup {
    code: "CNG",
    midi: 55,
    gain: 0.191467,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.35,
        contact_ms: 0.91,
        sweep: 0.26,
        rattle: 0.2,
        ratios: &[1.0, 1.61, 2.13, 2.76, 3.48, 4.96],
    },
}

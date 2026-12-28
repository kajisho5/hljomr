//! EXP-PNO-20. Piecewise constant air conditions, evaluated before playback.
//! All sensitivities and time constants are hypotheses for this instrument.
use super::{PAIRED, Piano};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climate {
    wire: f64,
    plate: f64,
    board: f64,
    moisture: f64,
}

/// Equilibrium moisture, percent dry mass. Hailwood-Horrobin equation
/// with the Celsius coefficients from the USDA Wood Handbook, ch. 4.
fn equilibrium(t: f64, rh: f64) -> f64 {
    let w = 349. + 1.29 * t + 0.0135 * t * t;
    let k = 0.805 + 0.000736 * t - 0.00000273 * t * t;
    let k1 = 6.27 - 0.00938 * t - 0.000303 * t * t;
    let k2 = 1.91 + 0.0407 * t - 0.000293 * t * t;
    let x = k * rh / 100.;
    let a = k1 * x;
    let b = a * k2 * x;
    1800. / w * (x / (1. - x) + (a + 2. * b) / (1. + a + b))
}

impl Default for Climate {
    fn default() -> Self {
        Self {
            wire: 20.,
            plate: 20.,
            board: 20.,
            moisture: equilibrium(20., 50.),
        }
    }
}

impl Climate {
    /// Advance an exposure in hours. Restricted to the study's indoor range.
    pub fn advance(&mut self, air: f64, rh: f64, hours: f64) -> Result<(), &'static str> {
        if !(10. ..=35.).contains(&air)
            || !(25. ..=80.).contains(&rh)
            || !hours.is_finite()
            || hours < 0.
        {
            return Err("expected 10–35 C, 25–80 percent RH, finite nonnegative hours");
        }
        let approach = |x: f64, target: f64, tau: f64| x + (target - x) * -(-hours / tau).exp_m1();
        self.wire = approach(self.wire, air, 0.25);
        self.plate = approach(self.plate, air, 4.);
        self.board = approach(self.board, air, 1.5);
        self.moisture = approach(self.moisture, equilibrium(air, rh), 48.);
        Ok(())
    }

    /// Temperatures of wire, cast plate and soundboard in degrees Celsius.
    pub fn temperatures(&self) -> [f64; 3] {
        [self.wire, self.plate, self.board]
    }
    pub fn moisture_percent(&self) -> f64 {
        self.moisture
    }

    pub fn keyboard(
        &self,
        rate: u32,
        cents: f64,
        coupling: f64,
        overrides: &[(u8, [f64; PAIRED])],
    ) -> Result<Piano, &'static str> {
        Piano::prepare_keyboard(rate, cents, coupling, overrides, self.scales())
    }

    /// Diagnostic only. Freeze the soundboard modes at a different exposure
    /// while retaining this state's string tension and bridge displacement.
    #[cfg(feature = "motion-probe")]
    pub fn probe_with_panel(
        &self,
        rate: u32,
        panel: &Self,
        overrides: &[(u8, [f64; PAIRED])],
    ) -> Result<Piano, &'static str> {
        self.probe_factors(rate, panel, PanelFactors::ALL, overrides)
    }

    /// EXP-PNO-21. Only the selected panel coefficients come from the
    /// alternate exposure. String and bridge parameters always come from self.
    #[cfg(feature = "motion-probe")]
    pub fn probe_factors(
        &self,
        rate: u32,
        panel: &Self,
        factors: PanelFactors,
        overrides: &[(u8, [f64; PAIRED])],
    ) -> Result<Piano, &'static str> {
        let mut base = self.material();
        let other = panel.material();
        if factors.mass {
            base.mass = other.mass;
        }
        if factors.stiffness {
            base.stiffness = other.stiffness;
        }
        if factors.loss {
            base.loss = other.loss;
        }
        Piano::prepare_keyboard(rate, 2., 1., overrides, self.with_material(base))
    }

    /// EXP-PNO-21 follow-up. Hold damping ratio and the other modal
    /// coordinate fixed, compensating stiffness as needed.
    #[cfg(feature = "motion-probe")]
    pub fn probe_coordinate(
        &self,
        rate: u32,
        panel: &Self,
        coordinate: PanelCoordinate,
        overrides: &[(u8, [f64; PAIRED])],
    ) -> Result<Piano, &'static str> {
        let mut base = self.scales();
        let other = panel.scales();
        match coordinate {
            PanelCoordinate::Frequency => base.panel_frequency = other.panel_frequency,
            PanelCoordinate::Mass => base.panel_mass = other.panel_mass,
        }
        Piano::prepare_keyboard(rate, 2., 1., overrides, base)
    }

    /// Frequencies before exposure. Selection is by index in this array.
    #[cfg(feature = "motion-probe")]
    pub const PANEL_HZ: [f64; super::J] = super::PANEL;

    /// EXP-PNO-22. Keep every mode coupled. Only the selected frequencies
    /// follow the target, with the same damping ratio as the source.
    #[cfg(feature = "motion-probe")]
    pub fn probe_modes(
        &self,
        rate: u32,
        panel: &Self,
        selected: [bool; super::J],
        overrides: &[(u8, [f64; PAIRED])],
    ) -> Result<Piano, &'static str> {
        let mut piano = self.keyboard(rate, 2., 1., overrides)?;
        let target = self.probe_coordinate(rate, panel, PanelCoordinate::Frequency, overrides)?;
        for ((mode, other), enabled) in piano.panel.iter_mut().zip(target.panel).zip(selected) {
            if enabled {
                *mode = other;
            }
        }
        Ok(piano)
    }

    /// EXP-PNO-26. Shift the entire string scale, leaving the panel alone.
    #[cfg(feature = "motion-probe")]
    pub fn probe_pitch(
        &self,
        rate: u32,
        panel: &Self,
        a4: u16,
        overrides: &[(u8, [f64; PAIRED])],
    ) -> Result<Piano, &'static str> {
        if !matches!(a4, 440 | 442) {
            return Err("expected A4 at 440 or 442 Hz");
        }
        let mut base = self.scales();
        base.panel_frequency = panel.panel_frequency_ratio();
        base.tuning = f64::from(a4) / 440.;
        Piano::prepare_keyboard(rate, 2., 1., overrides, base)
    }

    fn material(&self) -> Material {
        let baseline = equilibrium(20., 50.);
        let dm = self.moisture - baseline;
        let dt = self.board - 20.;
        Material {
            mass: (100. + self.moisture) / (100. + baseline),
            stiffness: 1. - 0.012 * dm - 0.0015 * dt,
            loss: 1. + 0.035 * dm,
        }
    }

    pub(super) fn scales(&self) -> Scales {
        self.with_material(self.material())
    }

    fn with_material(&self, panel: Material) -> Scales {
        let dm = self.moisture - equilibrium(20., 50.);
        Scales {
            #[cfg(any(feature = "motion-probe", feature = "live"))]
            tuning: 1.,
            support: 10.5e-6 * (self.plate - 20.),
            free: 11.5e-6 * (self.wire - 20.),
            bridge: 16e-6 * dm,
            panel_mass: panel.mass,
            panel_frequency: (panel.stiffness / panel.mass).sqrt(),
            panel_loss: panel.loss,
        }
    }

    /// Uncoupled center shift, before string/bridge interaction.
    pub fn cents(&self, midi: u8) -> Option<f64> {
        if !(21..=108).contains(&midi) {
            return None;
        }
        let (_, _, ratio) = self.scales().string(midi);
        Some(1200. * ratio.log2())
    }
    pub fn panel_frequency_ratio(&self) -> f64 {
        self.scales().panel_frequency
    }
}

struct Material {
    mass: f64,
    stiffness: f64,
    loss: f64,
}

#[cfg(feature = "motion-probe")]
#[derive(Clone, Copy)]
pub enum PanelCoordinate {
    Frequency,
    Mass,
}

/// Independent selectors for modal mass, stiffness and damping ratio.
#[cfg(feature = "motion-probe")]
#[derive(Clone, Copy, Default)]
pub struct PanelFactors {
    pub mass: bool,
    pub stiffness: bool,
    pub loss: bool,
}

#[cfg(feature = "motion-probe")]
impl PanelFactors {
    pub const ALL: Self = Self {
        mass: true,
        stiffness: true,
        loss: true,
    };
}

#[derive(Clone, Copy)]
pub(super) struct Scales {
    #[cfg(any(feature = "motion-probe", feature = "live"))]
    pub(super) tuning: f64,
    support: f64,
    free: f64,
    bridge: f64,
    pub panel_mass: f64,
    pub panel_frequency: f64,
    pub panel_loss: f64,
}

impl Scales {
    pub const REFERENCE: Self = Self {
        #[cfg(any(feature = "motion-probe", feature = "live"))]
        tuning: 1.,
        support: 0.,
        free: 0.,
        bridge: 0.,
        panel_mass: 1.,
        panel_frequency: 1.,
        panel_loss: 1.,
    };

    // Smooth proxy for the crown's influence on effective axial strain:
    // maximum at the middle of the bridge, smaller near its supported ends.
    pub fn string(self, midi: u8) -> (f64, f64, f64) {
        let z = (f64::from(midi) - 64.) / 44.;
        let strain = self.support + self.bridge * (1. - 0.75 * z * z);
        let length = 1. + strain;
        let tension = 1. + (strain - self.free) / 0.005;
        #[cfg(any(feature = "motion-probe", feature = "live"))]
        let tension = tension * self.tuning.powi(2);
        (length, tension, (tension / length).sqrt())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_exposures_and_zero_time_preserve_state() {
        let mut c = Climate::default();
        for (t, rh, h) in [
            (9., 50., 1.),
            (36., 50., 1.),
            (20., 24., 1.),
            (20., 81., 1.),
            (20., 50., -1.),
            (f64::NAN, 50., 1.),
            (20., f64::NAN, 1.),
            (20., 50., f64::INFINITY),
        ] {
            assert!(c.advance(t, rh, h).is_err());
        }
        c.advance(35., 80., 0.).unwrap();
        assert_eq!(c, Climate::default());
        assert_eq!(c.cents(109), None);
        assert_eq!(c.cents(20), None);
    }

    #[test]
    fn thermal_lag_and_recovery_follow_elapsed_time() {
        let mut a = Climate::default();
        let mut b = a;
        a.advance(28., 70., 0.5).unwrap();
        let [wire, plate, board] = a.temperatures();
        assert!(wire > board && board > plate && plate > 20.);
        assert!(a.cents(69).unwrap() < -10.);
        a.advance(28., 70., 23.5).unwrap();
        b.advance(28., 70., 24.).unwrap();
        assert!((a.cents(69).unwrap() - b.cents(69).unwrap()).abs() < 1e-10);
        assert!((a.panel_frequency_ratio() - b.panel_frequency_ratio()).abs() < 1e-12);
        a.advance(20., 50., 2.).unwrap();
        assert!(a.wire < 20.01 && a.plate > 24. && a.board > 22. && a.moisture > 10.);
        a.advance(20., 50., 2000.).unwrap();
        assert!(a.cents(69).unwrap().abs() < 1e-10);
        assert!((a.panel_frequency_ratio() - 1.).abs() < 1e-12);
    }

    #[test]
    fn moisture_moves_bridge_and_panel() {
        for (rh, sign) in [(30., -1.), (70., 1.)] {
            let mut c = Climate::default();
            c.advance(20., rh, 96.).unwrap();
            assert!(sign * c.cents(64).unwrap() > sign * c.cents(21).unwrap());
            assert!(sign * c.cents(21).unwrap() > 0.);
            assert!(sign * (1. - c.panel_frequency_ratio()) > 0.);
            let p = c.keyboard(48000, 2., 1., &[]).unwrap();
            let q = Piano::keyboard(48000).unwrap();
            assert_ne!(p.keys[48].string.w2, q.keys[48].string.w2);
            assert_ne!(p.panel[6].w, q.panel[6].w);
            assert_ne!(p.panel[6].d, q.panel[6].d);
            assert_ne!(p.panel[6].m, q.panel[6].m);
        }
    }

    #[test]
    fn neutral_matches_standard_and_voicing_survives() {
        let mut c = Climate::default();
        let mut p = c.keyboard(48000, 2., 1., &[]).unwrap();
        let mut q = Piano::keyboard(48000).unwrap();
        let strike = |p: &mut Piano| {
            p.note_on(69, 0.75);
            let mut x = vec![[0.; 8]; 2400];
            p.process(&mut x);
            x
        };
        let reference = strike(&mut q);
        assert_eq!(strike(&mut p), reference);
        c.advance(28., 50., 0.5).unwrap();
        let mut adjusted = c.keyboard(48000, 2., 1., &[]).unwrap();
        assert_ne!(strike(&mut adjusted), reference);
        for piano in [&p, &adjusted] {
            let s = &piano.keys[48].string;
            let spread = 600. * ((s.w2[0] + s.split[0]) / (s.w2[0] - s.split[0])).log2();
            assert!((spread - 2.).abs() < 1e-9);
        }
    }

    #[cfg(feature = "motion-probe")]
    #[test]
    fn selecting_material_preserves_string_bank_and_independent_ratios() {
        let mut source = Climate::default();
        source.advance(28., 70., 24.).unwrap();
        let mut target = Climate::default();
        target.advance(20., 30., 96.).unwrap();
        let reference = source.keyboard(48000, 2., 1., &[]).unwrap();
        let changed = target.keyboard(48000, 2., 1., &[]).unwrap();
        for mask in 0..8 {
            let f = PanelFactors {
                mass: mask & 1 != 0,
                stiffness: mask & 2 != 0,
                loss: mask & 4 != 0,
            };
            let mixed = source.probe_factors(48000, &target, f, &[]).unwrap();
            for (a, b) in mixed.keys.iter().zip(&reference.keys) {
                assert_eq!(a.string.w2, b.string.w2);
                assert_eq!(a.string.split, b.string.split);
                assert_eq!(a.string.bridge, b.string.bridge);
            }
            for (j, m) in mixed.panel.iter().enumerate() {
                let pick = |on: bool| {
                    if on {
                        &changed.panel[j]
                    } else {
                        &reference.panel[j]
                    }
                };
                assert_eq!(m.m, pick(f.mass).m);
                let k = pick(f.stiffness);
                let z = pick(f.loss);
                assert!((m.m * m.w.powi(2) / (k.m * k.w.powi(2)) - 1.).abs() < 1e-12);
                assert!((m.d / m.w - z.d / z.w).abs() < 1e-12);
            }
        }
    }

    #[cfg(feature = "motion-probe")]
    #[test]
    fn compensated_panel_moves_only_the_selected_coordinate() {
        let r = Climate::default();
        let mut c = r;
        c.advance(20., 70., 96.).unwrap();
        let base = r.keyboard(48000, 2., 1., &[]).unwrap();
        let all = c.keyboard(48000, 2., 1., &[]).unwrap();
        let mass = r
            .probe_coordinate(48000, &c, PanelCoordinate::Mass, &[])
            .unwrap();
        let frequency = r
            .probe_coordinate(48000, &c, PanelCoordinate::Frequency, &[])
            .unwrap();
        for i in 0..base.panel.len() {
            assert_eq!(mass.panel[i].w, base.panel[i].w);
            assert_eq!(mass.panel[i].m, all.panel[i].m);
            assert_eq!(mass.panel[i].d, base.panel[i].d);
            assert_eq!(frequency.panel[i].w, all.panel[i].w);
            assert_eq!(frequency.panel[i].m, base.panel[i].m);
            assert!((frequency.panel[i].d / frequency.panel[i].w - 0.068).abs() < 1e-12);
        }
    }

    #[cfg(feature = "motion-probe")]
    #[test]
    fn panel_endpoints_match_climate_and_standard() {
        let mut c = Climate::default();
        c.advance(20., 70., 96.).unwrap();
        let mut full = c.keyboard(48000, 2., 1., &[]).unwrap();
        let mut mixed = c.probe_with_panel(48000, &c, &[]).unwrap();
        let mut neutral = Climate::default()
            .probe_factors(48000, &c, PanelFactors::default(), &[])
            .unwrap();
        let mut standard = Piano::keyboard(48000).unwrap();
        let strike = |p: &mut Piano| {
            p.note_on(72, 0.);
            p.note_on(60, 0.9);
            let mut x = vec![[0.; 8]; 2400];
            p.process(&mut x);
            x
        };
        assert_eq!(strike(&mut full), strike(&mut mixed));
        assert_eq!(strike(&mut neutral), strike(&mut standard));
    }

    #[cfg(feature = "motion-probe")]
    #[test]
    fn each_mode_is_selectable_without_moving_the_strings() {
        let c = Climate::default();
        let mut wet = c;
        wet.advance(20., 70., 96.).unwrap();
        let r = c.keyboard(48000, 2., 1., &[]).unwrap();
        let full = c
            .probe_coordinate(48000, &wet, PanelCoordinate::Frequency, &[])
            .unwrap();
        for i in 0..super::super::J {
            for keep in [false, true] {
                let mask = std::array::from_fn(|j| (i == j) != keep);
                let p = c.probe_modes(48000, &wet, mask, &[]).unwrap();
                for (j, m) in p.panel.iter().enumerate() {
                    let expected = if mask[j] { &full.panel[j] } else { &r.panel[j] };
                    assert_eq!((m.w, m.d), (expected.w, expected.d));
                    assert_eq!(m.m, r.panel[j].m);
                    assert_eq!(m.w != r.panel[j].w, mask[j]);
                }
                for (a, b) in p.keys.iter().zip(&r.keys) {
                    assert_eq!(a.string.w2, b.string.w2);
                    assert_eq!(a.string.bridge, b.string.bridge);
                }
            }
        }
    }

    #[cfg(feature = "motion-probe")]
    #[test]
    fn concert_pitch_preserves_all_nine_panel_frequencies() {
        let c = Climate::default();
        let p = c.probe_pitch(48000, &c, 442, &[]).unwrap();
        let q = c.probe_pitch(48000, &c, 440, &[]).unwrap();
        assert!(c.probe_pitch(48000, &c, 481, &[]).is_err());
        for (a, b) in p.panel.iter().zip(q.panel.iter()) {
            assert_eq!(a.w, b.w);
        }
        // w2 is the arithmetic mean of the two squared frequencies.
        // The treble beat cap acts on the split, so recover their geometric centre.
        let center = |key: &super::super::Key| {
            let mean = key.string.w2[0];
            let diff = key.string.split[0];
            ((mean + diff) * (mean - diff)).sqrt().sqrt() / std::f64::consts::TAU
        };
        for (a, b) in p.keys.iter().zip(&q.keys) {
            assert!((center(a) / center(b) - 442. / 440.).abs() < 1e-12);
        }
        assert!((center(&p.keys[48]) - 442.).abs() < 1e-10);
        assert!((center(&q.keys[48]) - 440.).abs() < 1e-10);
    }

    #[test]
    fn extremes_are_finite_at_all_rates() {
        for (t, rh) in [(10., 25.), (35., 25.), (10., 80.), (35., 80.)] {
            let mut c = Climate::default();
            c.advance(t, rh, 2000.).unwrap();
            for rate in [44100, 48000, 88200, 96000, 176400, 192000] {
                let mut p = c.keyboard(rate, 3., 1., &[]).unwrap();
                for key in [21, 69, 108] {
                    assert!(p.note_on(key, 1.));
                }
                let mut x = vec![[0.; 8]; (rate / 40) as usize];
                p.process(&mut x);
                assert!(x.iter().flatten().all(|v| v.is_finite()));
                assert!(x.iter().any(|v| v[0] != 0.));
            }
        }
    }
}

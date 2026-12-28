//! Read-only diagnostics for the paired fundamental after an output frame.
use super::{J, Piano};

pub struct Motion {
    /// Fundamental modal velocities of the two half-mass strings are mean ± half_diff.
    pub mean: f64,
    pub half_diff: f64,
    /// Velocity of the soundboard projected onto the key's bridge contact.
    pub contact: f64,
    pub panel: [f64; J],
}

impl Piano {
    pub fn motion(&self, midi: u8) -> Option<Motion> {
        if self.scheduled || !(31..=108).contains(&midi) {
            return None;
        }
        let key = &self.keys[usize::from(midi - 21)];
        let panel = self.panel.map(|mode| mode.v);
        Some(Motion {
            mean: key.string.v[0],
            half_diff: key.string.dv[0],
            contact: key.contact.iter().zip(panel).map(|(c, v)| c * v).sum(),
            panel,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observed_frames_match_ordinary_blocks() {
        let mut observed = Piano::keyboard(48000).unwrap();
        let mut normal = Piano::keyboard(48000).unwrap();
        for p in [&mut normal, &mut observed] {
            p.note_on(72, 0.);
            p.note_on(60, f64::from(112f32 / 127.));
        }
        let mut frame = [[0.; 8]; 1];
        let mut block = [[0.; 8]; 97];
        let mut moved = false;
        for _ in 0..56 {
            normal.process(&mut block);
            for reference in block {
                observed.process(&mut frame);
                let sample = observed.motion(72).unwrap();
                moved |= sample.half_diff != 0. && sample.contact != 0.;
                assert_eq!(frame[0].map(f64::to_bits), reference.map(f64::to_bits));
            }
        }
        assert!(moved);
        observed.reset();
        let cleared = observed.motion(72).unwrap();
        assert_eq!(cleared.panel, [0.; J]);
        assert_eq!([cleared.mean, cleared.half_diff, cleared.contact], [0.; 3]);
    }

    #[test]
    fn probe_reads_selected_pair_and_signed_contact() {
        let mut p = Piano::keyboard(48000).unwrap();
        for key in [0, 21, 30, 109, 255] {
            assert!(p.motion(key).is_none());
        }
        p.keys[72 - 21].string.v[0] = 3.;
        p.keys[72 - 21].string.dv[0] = -1.;
        p.panel[2].v = 0.5;
        let m = p.motion(72).unwrap();
        assert_eq!([m.mean + m.half_diff, m.mean - m.half_diff], [2., 4.]);
        assert_eq!(m.contact, p.keys[72 - 21].contact[2] / 2.);
        assert_eq!(p.motion(73).unwrap().mean, 0.);
        assert_eq!(p.motion(108).unwrap().panel[2], 0.5);
    }
}

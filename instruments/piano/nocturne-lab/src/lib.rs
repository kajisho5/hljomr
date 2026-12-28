//! Offline research instrument. All keys share the same mechanical state.
#![forbid(unsafe_code)]
use nocturne_physics::Piano;
use volund::prelude::*;
volund::params!();

struct Nocturne {
    piano: Option<Piano>,
    held: [u16; 88],
    // Last strike survives Note Off. A shared string may pass to remaining fingers.
    owners: [u16; 88],
    started: bool,
}
impl Default for Nocturne {
    fn default() -> Self {
        Self {
            piano: None,
            held: [0; 88],
            owners: [0; 88],
            started: false,
        }
    }
}
impl Nocturne {
    fn key(&mut self, channel: u8, key: u8, on: bool, force: f32) {
        if channel >= 16 || !(21..=108).contains(&key) {
            return;
        }
        let Some(piano) = self.piano.as_mut() else {
            return;
        };
        let index = usize::from(key - 21);
        let held = &mut self.held[index];
        let bit = 1u16 << channel;
        if on {
            if piano.note_on(key, f64::from(force)) {
                *held |= bit;
                self.owners[index] = bit;
                self.started = true;
            }
        } else if *held & bit != 0 {
            *held &= !bit;
            if *held == 0 {
                piano.note_off(key);
            }
        }
    }
}
impl Effect for Nocturne {
    type Params = Params;
    const PHYSICAL_PEDAL: bool = true;
    fn cut(&mut self, channel: Option<u8>, key: Option<u8>) {
        let mask = match channel {
            Some(ch @ 0..=15) => 1u16 << ch,
            Some(_) => return,
            None => u16::MAX,
        };
        let Some(piano) = self.piano.as_mut() else {
            return;
        };
        for (index, owners) in self.owners.iter_mut().enumerate() {
            let midi = index as u8 + 21;
            if *owners & mask == 0 || key.is_some_and(|k| k != midi) {
                continue;
            }
            // Finger releases precede this event. A different holder keeps
            // the string moving even if the latest hammer is cancelled.
            *owners &= !mask;
            if *owners == 0 {
                *owners = self.held[index];
                piano.cut(midi);
            }
        }
    }
    fn damper(&mut self, depth: u8) {
        if let Some(piano) = self.piano.as_mut() {
            piano.damper(f64::from(depth) / 127.0);
            self.started |= depth != 0;
        }
    }
    fn prepare(&mut self, _: &Params, s: &Setup) {
        // VOLUND catches preparation failures before activating the stream.
        assert!(
            s.rate.fract() == 0.0,
            "A whole-number sample rate is required"
        );
        self.piano = Some(
            Piano::keyboard(s.rate as u32)
                .expect("Nocturne Lab supports 44.1/48/88.2/96/176.4/192 kHz"),
        );
    }
    fn reset(&mut self) {
        self.held.fill(0);
        self.owners.fill(0);
        self.started = false;
        if let Some(p) = &mut self.piano {
            p.reset();
        }
    }
    fn note(&mut self, _: &Params, _: &Context, n: &Note) {
        // Finger lift and CC64 are independent in this build.
        self.key(n.channel, n.key, n.on, n.force);
    }
    fn process(&mut self, _: &Params, b: &mut Block) {
        let mut work = [[0.; 8]; 32];
        let frames = &mut work[..b.frames()];
        if self.started {
            if let Some(p) = &mut self.piano {
                p.process(frames);
            }
        }
        for (i, f) in frames.iter().enumerate() {
            let y = (4. * f[0]).clamp(-0.95, 0.95) as f32;
            b.put(i, [y, y]);
        }
    }
    fn latency(&self, _: &Params) -> usize {
        self.piano.as_ref().map_or(0, Piano::hammer_latency)
    }
    fn tail(&self, _: &Params) -> f64 {
        15.0
    }
}
volund::plugin!(Nocturne);

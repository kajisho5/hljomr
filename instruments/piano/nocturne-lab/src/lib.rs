//! Offline research instrument. All keys share the same mechanical state.
#![forbid(unsafe_code)]
use nocturne_physics::Piano;
use volund::prelude::*;
volund::params!();

const TAIL_SECONDS: u64 = 15;

struct Nocturne {
    piano: Option<Piano>,
    held: [u16; 88],
    // Last strike survives Note Off. A shared string may pass to remaining fingers.
    owners: [u16; 88],
    // A previous strike still contributes to the panel after another
    // channel takes the same key. Never use held fingers alone for CC120.
    // Released sound only. Held keys, including pending strikes, are tracked separately.
    sources: u16,
    released: [u64; 16],
    pedal: bool,
    fade_frames: usize,
    remaining: usize,
    started: bool,
}
impl Default for Nocturne {
    fn default() -> Self {
        Self {
            piano: None,
            held: [0; 88],
            owners: [0; 88],
            sources: 0,
            released: [0; 16],
            pedal: false,
            fade_frames: 0,
            remaining: 0,
            started: false,
        }
    }
}
impl Nocturne {
    // Only inspect history at a cut or pedal edge, never per output sample.
    fn expire_releases(&mut self) {
        let Some(p) = &self.piano else { return };
        let tail = TAIL_SECONDS * u64::from(p.rate());
        if self.pedal || p.frame() < tail {
            return;
        }
        let held = self.held.iter().fold(0, |bits, &key| bits | key);
        for (ch, last) in self.released.iter().enumerate() {
            if held & (1 << ch) == 0 && p.frame() - last >= tail {
                self.sources &= !(1 << ch);
            }
        }
    }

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
            // A real strike can be replaced before the finger is lifted.
            let replaced = *held & bit != 0 && !piano.strike_pending(key);
            if piano.note_on(key, f64::from(force)) {
                *held |= bit;
                self.owners[index] = bit;
                if replaced {
                    self.sources |= bit;
                    self.released[usize::from(channel)] = piano.frame();
                }
                // A strike at exactly the cut time takes precedence.
                if self.remaining == self.fade_frames {
                    self.remaining = 0;
                }
                self.started = true;
            }
        } else if *held & bit != 0 {
            *held &= !bit;
            // Do not create or refresh a tail when this release cancels
            // an unstarted hammer. Earlier releases keep their timestamps.
            if *held != 0 || self.owners[index] != bit || !piano.strike_pending(key) {
                self.sources |= bit;
                self.released[usize::from(channel)] = piano.frame();
            }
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
        if key.is_none() {
            self.expire_releases();
            let active = self.held.iter().fold(self.sources, |bits, &key| bits | key);
            self.sources &= !mask;
            if active & mask != 0 && active & !mask == 0 {
                self.remaining = self.fade_frames;
            }
        }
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
        let lifting = f64::from(depth) / 127. > Piano::DAMPER_START;
        if !self.pedal && lifting {
            self.expire_releases();
        }
        if self.pedal
            && !lifting
            && let Some(p) = &self.piano
        {
            // A sustained release starts its tail at pedal lift.
            self.released.fill(p.frame());
        }
        self.pedal = lifting;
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
        self.fade_frames = (0.003 * s.rate).round() as usize;
        self.piano = Some(
            Piano::keyboard(s.rate as u32)
                .expect("Nocturne Lab supports 44.1/48/88.2/96/176.4/192 kHz"),
        );
    }
    fn reset(&mut self) {
        self.held.fill(0);
        self.owners.fill(0);
        self.sources = 0;
        self.released.fill(0);
        self.remaining = 0;
        self.pedal = false;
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
                let n = self.remaining.min(frames.len());
                if n == 0 {
                    p.process(frames);
                } else {
                    let (fade, after) = frames.split_at_mut(n);
                    p.process(fade);
                    for f in fade {
                        self.remaining -= 1;
                        let t = self.remaining as f64 / self.fade_frames as f64;
                        f[0] *= t * t * (3. - 2. * t);
                    }
                    if self.remaining == 0 {
                        p.silence_resonance();
                        p.process(after);
                    }
                }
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
        TAIL_SECONDS as f64
    }
}
volund::plugin!(Nocturne);

#[cfg(test)]
mod tests {
    use super::*;

    fn instrument() -> Nocturne {
        Nocturne {
            piano: Some(Piano::keyboard(48000).unwrap()),
            fade_frames: 144,
            ..Nocturne::default()
        }
    }

    fn play(p: &mut Nocturne, frames: usize) {
        let mut buf = [[0.; 8]; 512];
        let piano = p.piano.as_mut().unwrap();
        for _ in 0..frames / 512 {
            piano.process(&mut buf);
        }
        piano.process(&mut buf[..frames % 512]);
    }

    #[test]
    fn cancelled_other_hammer_cannot_block_last_cut() {
        let mut p = instrument();
        p.key(0, 60, true, 0.7);
        play(&mut p, 1600);
        p.key(0, 60, false, 0.);
        p.key(1, 72, true, 0.7);
        play(&mut p, 575);
        p.key(1, 72, false, 0.);
        p.cut(Some(0), None);
        assert_eq!(p.remaining, p.fade_frames);
    }

    #[test]
    fn cancelled_restrike_cannot_erase_earlier_tail() {
        let mut p = instrument();
        p.key(1, 72, true, 0.7);
        play(&mut p, 1600);
        p.key(1, 72, false, 0.);
        p.key(0, 60, true, 0.7);
        play(&mut p, 1600);
        p.key(0, 60, false, 0.);
        p.key(1, 72, true, 0.7);
        play(&mut p, 575);
        p.key(1, 72, false, 0.);
        p.cut(Some(0), None);
        assert_eq!(p.remaining, 0);
        p.cut(Some(1), None);
        assert_eq!(p.remaining, p.fade_frames);
    }

    #[test]
    fn sub_threshold_pedal_does_not_renew_release_history() {
        let mut p = instrument();
        p.key(0, 60, true, 0.7);
        play(&mut p, 1600);
        p.key(0, 60, false, 0.);
        p.damper(15);
        play(&mut p, 3000);
        p.damper(0);
        assert_eq!(p.released[0], 1600);
    }

    #[test]
    fn release_history_expires_at_fifteen_seconds_after_repedal() {
        let mut p = instrument();
        p.key(1, 60, true, 0.7);
        play(&mut p, 1600);
        p.key(1, 60, false, 0.);
        p.damper(127);
        play(&mut p, 3000);
        p.damper(0);
        play(&mut p, 3000);
        p.damper(64);
        play(&mut p, 3000);
        p.damper(0);
        play(&mut p, 15 * 48000 - 1);
        p.expire_releases();
        assert_eq!(p.sources, 2);
        play(&mut p, 1);
        p.expire_releases();
        assert_eq!(p.sources, 0);
    }
}

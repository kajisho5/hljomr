use hljomr_violin::{Bow, Course, Error, Violin};

fn violin() -> Violin {
    Violin::new(48000, Course::A, 0, 440., 35.).unwrap()
}
fn power(x: &[f32]) -> f64 {
    x.iter().map(|&v| f64::from(v).powi(2)).sum::<f64>() / x.len() as f64
}

#[test]
fn constructor_guards_delay_lengths() {
    for (rate, stop, a4, mm, error) in [
        (0, 0, 440., 35., Error::Rate),
        (96001, 0, 440., 35., Error::Rate),
        (48000, 13, 440., 35., Error::Pitch),
        (48000, 0, f64::NAN, 35., Error::Pitch),
        (48000, 0, 440., f64::INFINITY, Error::Contact),
        (48000, 0, 440., 11., Error::Contact),
    ] {
        assert_eq!(
            Violin::new(rate, Course::G, stop, a4, mm).err(),
            Some(error)
        );
    }
}

#[test]
fn invalid_or_lifted_bow_does_not_start_a_note() {
    let mut v = violin();
    for b in [
        Bow::UP,
        Bow {
            force: 0.,
            ..Bow::NORMAL
        },
        Bow {
            speed: f64::NAN,
            ..Bow::NORMAL
        },
        Bow {
            cents: f64::INFINITY,
            ..Bow::NORMAL
        },
        Bow {
            force: f64::NAN,
            ..Bow::NORMAL
        },
    ] {
        let mut out = [1.; 2048];
        v.render(b, &mut out);
        assert_eq!(out, [0.; 2048]);
    }
}

#[test]
fn reset_reproduces_samples_across_block_sizes() {
    let mut v = violin();
    let mut x = vec![0.; 24000];
    v.render(Bow::NORMAL, &mut x);
    assert!(power(&x) > 1e-5);
    v.reset();
    let mut y = vec![0.; x.len()];
    for block in y.chunks_mut(127) {
        v.render(Bow::NORMAL, block);
    }
    assert!(x == y);
    v.reset();
    v.render(
        Bow {
            speed: -Bow::NORMAL.speed,
            ..Bow::NORMAL
        },
        &mut y,
    );
    assert!(x.iter().zip(y).all(|(&a, b)| a == -b));
}

#[test]
fn bow_lift_rings_longer_than_stopped_bow() {
    let tail = |target| {
        let mut v = violin();
        let mut x = vec![0.; 48000];
        v.render(Bow::NORMAL, &mut x);
        let sustain = power(&x[24000..]);
        v.render(target, &mut x);
        let early = power(&x[2400..9600]);
        let end = power(&x[43200..]);
        assert!(end < sustain * 0.001);
        early
    };
    let released = tail(Bow::UP);
    let stopped = tail(Bow {
        speed: 0.,
        ..Bow::NORMAL
    });
    assert!(
        released > 1e-5 && released > stopped,
        "{released}, {stopped}"
    );
}

#[test]
fn extremes_and_bow_changes_stay_finite() {
    for rate in [44100, 48001, 64000, 64001, 96000] {
        for (course, stop, a4, mm) in [(Course::G, 0, 430., 12.), (Course::E, 12, 450., 60.)] {
            let mut v = Violin::new(rate, course, stop, a4, mm).unwrap();
            for sign in [1., -1., 1.] {
                let mut x = [0.; 4096];
                v.render(
                    Bow {
                        speed: 4. * sign,
                        force: 3.,
                        cents: 90. * sign,
                    },
                    &mut x,
                );
                assert!(x.iter().all(|v| v.is_finite()));
            }
        }
    }
}

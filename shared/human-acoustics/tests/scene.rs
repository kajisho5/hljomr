use human_acoustics::*;

fn p(x: f64, z: f64, h: f64) -> Point {
    Point { x, z, h }
}
fn trace(person: Person) -> Trace {
    person
        .prepare()
        .unwrap()
        .trace(p(0., 1.5, 1.), p(0.4, 1.4, 1.2))
        .unwrap()
}
#[test]
fn seated_and_standing_do_not_block_close_mics() {
    let a = trace(Person::default());
    let b = trace(Person {
        posture: Posture::Standing,
        ..Person::default()
    });
    assert_eq!(a.transmission, [1.; 3]);
    assert_eq!(b.transmission, [1.; 3]);
    assert!(a.scatter[1].centre.h < b.scatter[1].centre.h);
    assert!(a.scatter[1].metres < b.scatter[1].metres);
}
#[test]
fn shadow_requires_a_finite_segment_and_is_reciprocal() {
    let b = Person::default().prepare().unwrap();
    let a = p(0., -1., 0.8);
    let c = p(0., 1., 0.8);
    let t = b.transmission(a, c).unwrap();
    assert!(t[2] < t[1] && t[1] < t[0] && t[0] < 1.);
    assert_eq!(t, b.transmission(c, a).unwrap());
    assert_eq!(b.transmission(a, p(0., -0.5, 0.8)).unwrap(), [1.; 3]);
    assert_eq!(b.transmission(a, a).unwrap(), [1.; 3]);
}
#[test]
fn travel_is_causal_and_symmetric() {
    let a = p(-0.72, 1.1, 1.1);
    for lean_deg in [-20., 0., 40.] {
        let b = Person {
            lean_deg,
            ..Default::default()
        }
        .prepare()
        .unwrap();
        for x in [-0.85, 0., 1., 4.] {
            let c = p(x, -1., 1.32);
            let paths = b.trace(a, c).unwrap().scatter;
            for (ray, rev) in paths.into_iter().zip(b.trace(c, a).unwrap().scatter) {
                assert!(ray.metres + 1e-12 >= a.distance(c));
                assert_eq!(ray.metres, rev.metres);
                assert_eq!(ray.gain, rev.gain);
            }
        }
    }
}
#[test]
fn clothes_change_energy_without_moving_the_head() {
    let light = Person {
        clothing: Clothing::Light,
        ..Default::default()
    };
    let heavy = Person {
        clothing: Clothing::Heavy,
        ..light
    };
    let a = trace(light);
    let b = trace(heavy);
    assert_eq!(a.scatter[1].gain, b.scatter[1].gain);
    assert_eq!(a.scatter[0].metres, b.scatter[0].metres);
    for i in 0..3 {
        assert!(
            light.prepare().unwrap().absorption()[i] < heavy.prepare().unwrap().absorption()[i]
        );
        assert!(a.scatter[0].gain[i] > b.scatter[0].gain[i]);
    }
}
#[test]
fn yaw_and_translation() {
    let base = Person {
        lean_deg: 15.,
        ..Default::default()
    };
    let other = Person {
        floor: p(2., 3., 1.),
        yaw_deg: 450.,
        ..base
    };
    let a = trace(base);
    let b = other
        .prepare()
        .unwrap()
        .trace(p(3.5, 3., 2.), p(3.4, 2.6, 2.2))
        .unwrap();
    for (a, b) in a.scatter.into_iter().zip(b.scatter) {
        assert!((a.metres - b.metres).abs() < 1e-12);
        for i in 0..3 {
            assert!((a.gain[i] - b.gain[i]).abs() < 1e-12);
        }
    }
}
#[test]
fn malformed_geometry_is_rejected() {
    let q = Person::default();
    for body in [
        Person {
            shoulders: -1.,
            ..q
        },
        Person { lean_deg: 90., ..q },
        Person {
            yaw_deg: f64::NAN,
            ..q
        },
        Person { height: 0., ..q },
        Person {
            floor: p(f64::INFINITY, 0., 0.),
            ..q
        },
    ] {
        assert!(body.prepare().is_err());
    }
    assert!(q
        .prepare()
        .unwrap()
        .trace(p(0., 0., 0.), p(f64::NAN, 0., 0.))
        .is_err());
}
#[test]
fn near_contact_bounds_and_silhouette() {
    let b = Person::default().prepare().unwrap();
    let centre = trace(Person::default()).scatter[0].centre;
    for ray in b.trace(centre, centre).unwrap().scatter {
        assert!(ray
            .gain
            .iter()
            .all(|v| v.is_finite() && (0.0..=4.0).contains(v)));
    }
    let wide = Person {
        shoulders: 0.56,
        ..Default::default()
    }
    .prepare()
    .unwrap();
    let a = p(0.25, -1., 0.8);
    let c = p(0.25, 1., 0.8);
    assert!(wide.transmission(a, c).unwrap()[2] < b.transmission(a, c).unwrap()[2]);
}

//! A speaker-free SMIDJA-style stage. Track locations and listener points
//! are host data. There is no assumption about the number of tracks or mics.
use human_acoustics::{Person, Point, Posture};
fn at(x: f64, z: f64, h: f64) -> Point {
    Point { x, z, h }
}
fn main() {
    let tracks = [
        ("violin", at(-1.8, 1.5, 1.4)),
        ("cello", at(1.6, 1.7, 0.75)),
        ("piano", at(0., 3., 1.)),
    ];
    let people = [
        Person {
            floor: at(-1.8, 1.9, 0.),
            yaw_deg: 180.,
            posture: Posture::Standing,
            ..Default::default()
        },
        Person {
            floor: at(1.6, 2.1, 0.),
            yaw_deg: 180.,
            ..Default::default()
        },
        Person {
            floor: at(0., 0., 0.),
            posture: Posture::Listening,
            ..Default::default()
        },
    ]
    .map(|p| p.prepare().unwrap());
    let area: f64 = people.iter().map(|p| p.absorption()[1]).sum();
    println!("room absorption increment {area:.3} m²");
    for (name, source) in tracks {
        for listener in [at(0., -4., 1.2), at(-3., -9., 1.2)] {
            let mut direct = [1.; 3];
            let mut first = f64::INFINITY;
            for body in &people {
                let paths = body.trace(source, listener).unwrap();
                for (gain, t) in direct.iter_mut().zip(paths.transmission) {
                    *gain *= t;
                }
                for ray in paths.scatter {
                    first = first.min(ray.metres / 343.);
                    // Send a delayed copy of this track with ray.gain and
                    // ray.cutoff_hz to the listener's renderer here.
                }
            }
            println!(
                "{name} z={} m  direct {direct:.3?}  first scatter {:.2} ms",
                listener.z,
                1000. * first
            );
        }
    }
}

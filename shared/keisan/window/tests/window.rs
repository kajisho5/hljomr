//! 窓を、実際の音と操作で動かして確かめる
mod common;
use common::{Seat, names};
use volund::view::Point;
use volund::view::piece::{Phase, Touch};

fn press(seat: &mut Seat, at: Point, from: Point, phase: Phase) {
    seat.window.touch(&Touch {
        phase,
        at,
        from,
        turn: Point::default(),
        taps: 1,
        fine: false,
    });
}
fn picture(seat: &mut Seat) -> Vec<u32> {
    seat.window.paint().0.to_vec()
}
fn run(seat: &mut Seat, frames: usize) {
    (0..frames).for_each(|_| drop(seat.frame(800)));
}
/// 図の中で、違う画素の数。上の製品名の行とつまみの行は除く
fn differs(seat: &Seat, a: &[u32], b: &[u32]) -> usize {
    let wide = seat.window.size().0;
    a.iter()
        .zip(b)
        .skip(wide * 60)
        .take(wide * 260)
        .filter(|(a, b)| a != b)
        .count()
}
/// つまみの、最小値と最大値の場所
fn spot(name: &str, id: &str) -> (Point, Point) {
    let svg = std::fs::read_to_string(format!(
        "{}/pictures/{name}.svg",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let words = svg
        .split(&format!("data-k=\"{id} "))
        .nth(1)
        .unwrap()
        .split(' ');
    let mut places = words
        .take(2)
        .map(|w| w[1..].split_once(',').unwrap())
        .map(|(x, y)| Point {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        });
    (places.next().unwrap(), places.next().unwrap())
}

#[test]
fn every_picture_moves_while_it_sounds_and_then_rests() {
    assert_eq!(names().len(), 100);
    std::thread::scope(|scope| {
        for part in names().chunks(25).map(<[_]>::to_vec) {
            scope.spawn(move || {
                for name in part {
                    let mut seat = Seat::new(name, false, 1.0);
                    run(&mut seat, 60);
                    let still = picture(&mut seat);
                    run(&mut seat, 5);
                    assert_eq!(
                        seat.window.paint().1,
                        0,
                        "{name}：弾いていないのに描き直している"
                    );
                    seat.on(seat.keys.0.midpoint(seat.keys.1), 0.8);
                    run(&mut seat, 12);
                    let (a, _) = (picture(&mut seat), run(&mut seat, 1));
                    let b = picture(&mut seat);
                    assert!(
                        differs(&seat, &still, &a) > 300,
                        "{name}：弾いても図が変わらない（{} 画素）",
                        differs(&seat, &still, &a)
                    );
                    assert!(
                        differs(&seat, &a, &b) > 60,
                        "{name}：鳴っている間に動かない（{} 画素）",
                        differs(&seat, &a, &b)
                    );
                }
            });
        }
    });
}

#[test]
fn it_stops_painting_after_the_sound_is_gone() {
    for name in ["violin", "snare-drum", "clarinet", "marimba", "harp"] {
        let mut seat = Seat::new(name, false, 1.0);
        let key = seat.keys.0 + 7;
        seat.on(key, 0.8);
        run(&mut seat, 30);
        seat.off(key);
        run(&mut seat, 420);
        picture(&mut seat);
        run(&mut seat, 5);
        assert_eq!(
            seat.window.paint().1,
            0,
            "{name}：音が消えても描き直している"
        );
    }
}

#[test]
fn every_knob_on_the_picture_can_be_dragged_from_end_to_end() {
    for name in names() {
        let mut seat = Seat::new(name, false, 1.0);
        let extra = common::extra(name).0;
        for id in ["touch", extra, "room", "volund.output"] {
            let (from, to) = spot(name, id);
            let start = Point {
                x: from.x.midpoint(to.x),
                y: from.y.midpoint(to.y),
            };
            for (end, wanted) in [(from, 0.0), (to, 1.0)] {
                // つかんでから端まで引き、行きすぎても端で止まる
                press(&mut seat, start, start, Phase::Down);
                let over = Point {
                    x: end.x + (end.x - start.x) * 0.5,
                    y: end.y + (end.y - start.y) * 0.5,
                };
                press(&mut seat, over, start, Phase::Move);
                press(&mut seat, over, start, Phase::Up);
                run(&mut seat, 1);
                let value = seat.window.value(id).unwrap();
                assert!(
                    (value - wanted).abs() < 1.0e-6,
                    "{name} の {id}：{value} になった（{wanted} のはず）"
                );
            }
        }
    }
}

#[test]
fn touching_the_picture_never_turns_a_knob() {
    let mut seat = Seat::new("violin", false, 1.0);
    let before: Vec<_> = ["touch", "vibrato", "room", "volund.output"]
        .map(|id| seat.window.value(id))
        .into();
    let body = Point { x: 470.0, y: 265.0 };
    run(&mut seat, 60);
    let still = picture(&mut seat);
    press(&mut seat, body, body, Phase::Down);
    run(&mut seat, 3);
    let poked = picture(&mut seat);
    assert!(
        differs(&seat, &still, &poked) > 300,
        "つついても図が動かない"
    );
    let after: Vec<_> = ["touch", "vibrato", "room", "volund.output"]
        .map(|id| seat.window.value(id))
        .into();
    assert_eq!(before, after);
}

#[test]
fn only_the_struck_bar_stays_grey() {
    // 低い板のあとに高い板を打つと、低い板の灰色は消える
    let mut seat = Seat::new("marimba", false, 1.0);
    let (low, high) = seat.keys;
    let near = |seat: &mut Seat| {
        let wide = seat.window.size().0;
        let pixels = picture(seat);
        (198..207)
            .flat_map(|y| (117..131).map(move |x| y * wide + x))
            .filter(|&i| (0x90..0xf0).contains(&(pixels[i] & 0xff)))
            .count()
    };
    run(&mut seat, 60);
    let still = near(&mut seat);
    seat.on(low, 0.9);
    run(&mut seat, 8);
    assert!(near(&mut seat) > still + 80, "打った板が濃くならない");
    seat.on(high, 0.9);
    run(&mut seat, 40);
    assert!(
        near(&mut seat) < still + 15,
        "前に打った板が濃いまま残っている"
    );
}

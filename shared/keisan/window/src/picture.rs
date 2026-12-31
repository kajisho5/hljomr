//! 図（pictures/*.svg）を読む。draw.js が書いた、直線の点だけの SVG に限る

use crate::{GROUND, HINT, INK, Shade, Sheet, Spring};
use volund::view::sheet::{FAINT, Side};
use volund::view::stage::Spot;
use volund::view::{Point, at};

pub enum Node {
    Shape(Shape),
    /// 管の中心線と、そこでの半径
    Air(Vec<(Point, f32)>),
    Group {
        way: Way,
        own: Spring,
        nodes: Vec<Node>,
    },
}

#[derive(Clone, Copy, PartialEq)]
enum Fill {
    None,
    Ground,
    Ink,
    Shade,
}

pub struct Shape {
    lines: Vec<(Vec<Point>, bool)>, // 点と、閉じているか
    fill: Fill,
    thick: f32,
    grey: bool,
}

/// 動き方。角度はラジアン
pub enum Way {
    /// 揺れる弦。stop は、押さえる所が動く半音の数と、押さえた印を描くか
    Line {
        a: Point,
        b: Point,
        high: f32,
        stop: Option<(u8, bool)>,
        only: Option<(usize, usize)>,
    },
    Skin {
        mid: Point,
        r: f32,
        high: f32,
        tall: bool,
    },
    /// 鳴ると濃くなる
    Shade,
    /// n 個のうち、弾いた 1 つだけが濃くなる
    One {
        i: usize,
        n: usize,
    },
    /// 弾くと触れ、すぐ離れる
    Hit {
        by: Point,
    },
    /// 同じことを、握りを中心に回してする
    Swing {
        mid: Point,
        side: f32,
    },
    /// 鳴らしている間、触れている
    Bow {
        by: Point,
    },
    Finger {
        from: Point,
        a: Point,
        b: Point,
    },
    /// つるした物、台にのった板
    Rock {
        mid: Point,
    },
    Wobble {
        mid: Point,
        by: f32,
    },
    Bell {
        i: usize,
        n: usize,
        mid: Point,
    },
    /// 音に合わせて細かくふるえる
    Tongue {
        mid: Point,
        by: f32,
    },
    Jitter {
        by: f32,
    },
    /// 鍵を押さえている間、動いたままになる
    Press {
        mid: Point,
        by: f32,
    },
    Raise {
        by: Point,
    },
    Strike {
        mid: Point,
        by: f32,
    },
    /// ふさぐ穴とキー
    Pad {
        i: usize,
        n: usize,
        by: f32,
    },
    Lit {
        i: usize,
        n: usize,
        down: bool,
    },
    Valve {
        i: usize,
        by: f32,
    },
    /// 弾いた所へ動く
    Follow {
        from: f32,
        step: f32,
        n: usize,
    },
    Bar {
        i: usize,
        n: usize,
    },
    Board {
        a: Point,
        b: Point,
        n: usize,
        tall: bool,
    },
    Fan {
        mid: Point,
    },
    Slide {
        from: f32,
        to: f32,
    },
    Squeeze {
        from: f32,
        to: f32,
    },
    SqueezeDown {
        from: f32,
        to: f32,
    },
}

impl Way {
    fn read(text: &str) -> Way {
        let mut words = text.split(' ');
        let name = words.next().unwrap_or_default();
        let words: Vec<&str> = words.collect();
        let number = |i: usize| {
            words[i]
                .parse::<f32>()
                .unwrap_or_else(|_| panic!("数でない：{text}"))
        };
        let count = |i: usize| number(i) as usize;
        let place = |i: usize| place(words[i]);
        let turn = |i: usize| number(i).to_radians();
        let after = |name: &str| words.iter().position(|word| *word == name);
        match name {
            "string" => Way::Line {
                a: place(0),
                b: place(1),
                high: number(2),
                stop: after("stop").map(|i| (count(i + 1) as u8, after("dot").is_some())),
                only: after("only").map(|i| (count(i + 1), count(i + 2))),
            },
            "skin" => Way::Skin {
                mid: place(0),
                r: number(1),
                high: number(2),
                tall: after("v").is_some(),
            },
            "shade" => Way::Shade,
            "one" => Way::One {
                i: count(0),
                n: count(1),
            },
            "hit" => Way::Hit {
                by: at(number(0), number(1)),
            },
            "swing" => Way::Swing {
                mid: place(0),
                side: number(1),
            },
            "bow" => Way::Bow {
                by: at(number(0), number(1)),
            },
            "finger" => Way::Finger {
                from: place(0),
                a: place(1),
                b: place(2),
            },
            "rock" => Way::Rock { mid: place(0) },
            "wobble" => Way::Wobble {
                mid: place(0),
                by: turn(1),
            },
            "bell" => Way::Bell {
                i: count(0),
                n: count(1),
                mid: place(2),
            },
            "tongue" => Way::Tongue {
                mid: place(0),
                by: turn(1),
            },
            "jitter" => Way::Jitter { by: number(0) },
            "press" => Way::Press {
                mid: place(0),
                by: turn(1),
            },
            "raise" => Way::Raise {
                by: at(number(0), number(1)),
            },
            "strike" => Way::Strike {
                mid: place(0),
                by: turn(1),
            },
            "pad" => Way::Pad {
                i: count(0),
                n: count(1),
                by: number(2),
            },
            "lit" => Way::Lit {
                i: count(0),
                n: count(1),
                down: after("down").is_some(),
            },
            "valve" => Way::Valve {
                i: count(0),
                by: number(1),
            },
            "follow" => Way::Follow {
                from: number(0),
                step: number(1),
                n: count(2),
            },
            "bar" => Way::Bar {
                i: count(0),
                n: count(1),
            },
            "board" => Way::Board {
                a: place(0),
                b: place(1),
                n: count(2),
                tall: words[3] == "v",
            },
            "fan" => Way::Fan { mid: place(0) },
            // 管のまっすぐな所で、止まっている側から動く側へつなぐ
            "tele" => Way::Slide {
                from: place(1).x + 60.0,
                to: place(1).x + 72.0,
            },
            "squeeze" => Way::Squeeze {
                from: place(0).x,
                to: place(1).x,
            },
            "squeezey" => Way::SqueezeDown {
                from: place(0).y,
                to: place(1).y,
            },
            _ => panic!("知らない動き方：{text}"),
        }
    }
}

fn place(word: &str) -> Point {
    let (x, y) = word
        .strip_prefix('@')
        .and_then(|word| word.split_once(','))
        .unwrap_or_else(|| panic!("場所でない：{word}"));
    at(
        x.parse().unwrap_or_else(|_| panic!("数でない：{x}")),
        y.parse().unwrap_or_else(|_| panic!("数でない：{y}")),
    )
}

/// 1 行に 1 つの要素から、属性の値を取り出す
fn value<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let from = line.find(&format!(" {name}=\""))? + name.len() + 3;
    line[from..].split('"').next()
}

fn lines(d: &str) -> Vec<(Vec<Point>, bool)> {
    let one = |part: &str| {
        let numbers: Vec<f32> = part
            .split(['L', ' ', 'Z'])
            .filter(|x| !x.is_empty())
            .map(|x| x.parse().unwrap_or_else(|_| panic!("数でない：{x}")))
            .collect();
        (
            numbers.chunks_exact(2).map(|p| at(p[0], p[1])).collect(),
            part.ends_with('Z'),
        )
    };
    d.split('M')
        .filter(|part| !part.is_empty())
        .map(one)
        .collect()
}

/// 図は自分のソースにあるので、読めない所があれば止める。全部の図が読めることは、試験で確かめている
pub fn read(svg: &'static str) -> (Vec<Node>, Vec<Spot>) {
    let mut spots = Vec::new();
    let mut open: Vec<(Option<Way>, Vec<Node>)> = vec![(None, Vec::new())];
    for line in svg
        .lines()
        .filter(|line| !line.starts_with("<svg") && *line != "</svg>")
    {
        if line == "</g>" {
            let (way, nodes) = open.pop().expect("開いていない </g>");
            if let (Some(way), Some(last)) = (way, open.last_mut()) {
                last.1.push(Node::Group {
                    way,
                    own: Spring::new(0.0),
                    nodes,
                });
            }
        } else if let Some(text) = value(line, "data-k") {
            let words: Vec<&'static str> = text.split(' ').collect();
            let side = match words[4] {
                "middle" => Side::Middle,
                _ => Side::Left,
            };
            spots.push(Spot {
                id: words[0],
                from: place(words[1]),
                to: place(words[2]),
                label: place(words[3]),
                side,
                waves: words[5] == "1",
            });
            open.push((None, Vec::new()));
        } else if line.starts_with("<g") {
            open.push((
                Some(Way::read(value(line, "data-m").expect("動き方のない <g>"))),
                Vec::new(),
            ));
        } else {
            let lines = lines(value(line, "d").expect("点のない <path>"));
            let node =
                if let Some(radii) = value(line, "data-m").and_then(|m| m.strip_prefix("air ")) {
                    let radii = radii
                        .split(' ')
                        .map(|r| r.parse().unwrap_or_else(|_| panic!("数でない：{r}")));
                    Node::Air(lines[0].0.iter().copied().zip(radii).collect())
                } else {
                    let fill = match value(line, "fill") {
                        Some("#fff") => Fill::Ground,
                        Some("#111") => Fill::Ink,
                        Some("#ccc") => Fill::Shade,
                        _ => Fill::None,
                    };
                    let thick = value(line, "stroke-width").map_or(0.0, |x| {
                        x.parse().unwrap_or_else(|_| panic!("数でない：{x}"))
                    });
                    Node::Shape(Shape {
                        lines,
                        fill,
                        thick,
                        grey: value(line, "stroke") == Some("#888"),
                    })
                };
            open.last_mut().expect("閉じすぎた </g>").1.push(node);
        }
    }
    assert_eq!(open.len(), 1, "閉じていない <g>");
    (open.remove(0).1, spots)
}

/// 図の一部を動かしたあとの場所と、濃さ
#[derive(Clone)]
pub struct Moves {
    turn: [f32; 4], // 2×2 の行列
    off: Point,
    stretch: Option<(f32, f32, f32, bool)>, // 止まった所、動く所、動く量、縦か
    pub shade: f32,
    pub ink: f32,
}

impl Default for Moves {
    fn default() -> Self {
        Moves {
            turn: [1.0, 0.0, 0.0, 1.0],
            off: at(0.0, 0.0),
            stretch: None,
            shade: 1.0,
            ink: 0.0,
        }
    }
}

impl Moves {
    pub fn at(&self, p: Point) -> Point {
        let mut p = p;
        if let Some((from, to, by, tall)) = self.stretch {
            let v = if tall { &mut p.y } else { &mut p.x };
            *v += by * ((*v - from) / (to - from)).clamp(0.0, 1.0);
        }
        let [a, b, c, d] = self.turn;
        at(
            a * p.x + b * p.y + self.off.x,
            c * p.x + d * p.y + self.off.y,
        )
    }
    fn then(&mut self, [a, b, c, d]: [f32; 4], off: Point) {
        let [p, q, r, s] = self.turn;
        self.off = at(
            p * off.x + q * off.y + self.off.x,
            r * off.x + s * off.y + self.off.y,
        );
        self.turn = [p * a + q * c, p * b + q * d, r * a + s * c, r * b + s * d];
    }
    pub fn shift(&mut self, x: f32, y: f32) {
        self.then([1.0, 0.0, 0.0, 1.0], at(x, y));
    }
    pub fn turn(&mut self, mid: Point, by: f32) {
        let (sin, cos) = by.sin_cos();
        self.then(
            [cos, -sin, sin, cos],
            at(
                mid.x - cos * mid.x + sin * mid.y,
                mid.y - sin * mid.x - cos * mid.y,
            ),
        );
    }
    /// 横に縮める
    pub fn squash(&mut self, mid: Point, by: f32) {
        self.then([by, 0.0, 0.0, 1.0], at(mid.x * (1.0 - by), 0.0));
    }
    pub fn stretch(&mut self, from: f32, to: f32, by: f32, tall: bool) {
        self.stretch = Some((from, to, by, tall));
    }
}

/// 塗る向きにそろえる。逆向きの形は、VOLUND では切り抜きになる
pub fn clockwise(mut points: Vec<Point>) -> Vec<Point> {
    let next = |i: usize| (i + 1) % points.len();
    let area: f32 = (0..points.len())
        .map(|i| (points[i], points[next(i)]))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum();
    if area < 0.0 {
        points.reverse();
    }
    points
}

impl Shape {
    pub fn draw(&self, moves: &Moves, to: &mut Sheet) {
        for (points, closed) in &self.lines {
            let mut points: Vec<Point> = points.iter().map(|&p| moves.at(p)).collect();
            let fills: [(Shade, bool); 2] = [
                match self.fill {
                    Fill::Ground => (GROUND, true),
                    Fill::Ink => (INK, true),
                    Fill::Shade => (HINT.times(moves.shade), true),
                    Fill::None => (GROUND, false),
                },
                (
                    INK.times(moves.ink),
                    self.fill == Fill::Ground && moves.ink > 0.01,
                ),
            ];
            for (shade, _) in fills.into_iter().filter(|fill| fill.1) {
                to.fill(clockwise(points.clone()), shade);
            }
            if self.thick > 0.0 {
                if *closed {
                    points.extend([points[0], points[1]]); // 角のすき間が残らないように、1 辺を重ねる
                }
                to.path(points, self.thick, if self.grey { FAINT } else { INK });
            }
        }
    }
}

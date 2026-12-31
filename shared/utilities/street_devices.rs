//! Street furniture and signals adapted from the game’s city/devices.rs.
//! Recipes supply the surveyed positions, including the endpoints of overhead lines.
#[path = "street_signs.rs"]
mod signs;

use super::{
    world::shapes::{
        Ink::{self, C, M},
        *,
    },
    *,
};

/// One line of the file: its kind, its one or two places, and the rest by name.
struct Device {
    kind: &'static str,
    /// Survey position.
    at: Vec2,
    /// The far end of a wire or an arm.
    to: Vec2,
    rest: HashMap<&'static str, &'static str>,
}

/// Whether a lamp of the map stands where the photos show none. It reads the file itself, as the map is not ready yet
/// when it asks.
pub fn unlit(p: Vec2) -> bool {
    static NONE: LazyLock<Vec<Vec2>> = LazyLock::new(|| {
        let lines = include_str!("../../tools/exteriors/rust/data/street-devices.txt")
            .lines()
            .filter_map(|line| line.strip_prefix("unlit "));
        lines
            .map(|line| {
                let mut n = line.split_whitespace().map_while(|w| w.parse().ok());
                Vec2::new(n.next().unwrap(), n.next().unwrap())
            })
            .collect()
    });
    NONE.iter().any(|q| q.distance(p) < 0.5)
}

/// The poles whose places were measured, as they are in the file. The map asks before it is ready, as for `unlit`.
pub fn measured_poles() -> Vec<Vec2> {
    let lines = include_str!("../../tools/exteriors/rust/data/street-devices.txt")
        .lines()
        .filter(|line| line.contains(" known=measured"));
    lines
        .filter_map(|line| line.strip_prefix("pole "))
        .map(|line| {
            let mut n = line.split_whitespace().map_while(|w| w.parse().ok());
            Vec2::new(n.next().unwrap(), n.next().unwrap())
        })
        .collect()
}

impl Device {
    fn number(&self, name: &str) -> f32 {
        self.rest
            .get(name)
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| panic!("a {} at {} has no {name}", self.kind, self.at))
    }

    fn numbers(&self, name: &str) -> Vec<f32> {
        self.rest
            .get(name)
            .map_or(Vec::new(), |v| v.split(',').map(|n| n.parse().unwrap()).collect())
    }

    fn is(&self, name: &str, value: &str) -> bool {
        self.rest.get(name) == Some(&value)
    }

    /// The direction that it faces on the map.
    fn face(&self) -> Vec3 {
        let way = Vec2::from_angle(self.number("face").to_radians());
        Vec3::new(way.x, 0.0, way.y)
    }
}

fn parse(line: &'static str) -> Device {
    let mut words = line.split_whitespace();
    let kind = words.next().unwrap();
    let (places, rest): (Vec<_>, Vec<_>) = words.partition(|w| !w.contains('='));
    let p: Vec<f32> = places
        .iter()
        .map(|w| w.parse().unwrap_or_else(|_| panic!("a bad place in {line}")))
        .collect();
    let at = Vec2::new(p[0], p[1]);
    let to = if p.len() > 3 { Vec2::new(p[2], p[3]) } else { at };

    Device {
        kind,
        at,
        to,
        rest: rest.into_iter().filter_map(|word| word.split_once('=')).collect(),
    }
}

/// These fixtures are mounted on the divider and belong to the underpass.
pub(crate) fn wall_lights() -> impl Iterator<Item = (Vec2, f32, Vec3)> {
    include_str!("../../tools/exteriors/rust/data/street-devices.txt")
        .lines()
        .filter(|line| line.starts_with("wall-light "))
        .map(parse)
        .map(|d| (d.at, d.number("tall"), d.face()))
}

const WOOD: Ink = C(0x5d5044);
const STEEL: Ink = C(0x8f9496);
const BLACK: Ink = C(0x17181a);
const GREEN: Ink = C(0x0d6b4a);
const WHITE: Ink = C(0xdfe0dc);

impl Scene {
    pub(super) fn device(&mut self, line: &'static str) {
        let d = &parse(line);
        match d.kind {
            "pole" => self.place("pole", "utilities/poles/overhead", |s| pole(s, d)),
            "wire" => wires(self, d),
            "mast" => self.place("signal-mast", "transport/signals/mast", |s| mast(s, d)),
            "arm" => arm(self, d),
            "sign" => self.place("sign", "transport/signs/roadside", |s| sign(s, d)),
            "walk" => self.place("walk-signal", "transport/signals/pedestrian", |s| walk(s, d)),
            "beacon" => beacon(self, d),
            "guy" => wires(self, d),
            "span" => span(self, d),
            "lanes" => lanes(self, d),
            "light" => self.place("street-light", "lighting/posts/surveyed", |s| light(s, d)),
            "cover" => self.place("cover", "utilities/covers/street", |s| cover(s, d)),
            "cabinet" => self.place("cabinet", "utilities/boxes/cabinet", |s| cabinet(s, d)),
            "unlit" => {}
            other => panic!("no such device as {other}"),
        }
    }
}

fn pole(s: &mut Scene, d: &Device) {
    let (base, tall) = (on_ground(d.at.into()), d.number("tall"));
    let paint = if d.is("make", "steel") { STEEL } else { WOOD };
    drum(
        s,
        paint,
        d.at.into(),
        (base.y - 0.4, 0.17),
        (base.y + tall, 0.11),
        10,
        0.0,
    );
    if d.rest.contains_key("arms") {
        let way = Vec2::from_angle(d.number("arms").to_radians());
        let along = Vec3::new(way.x, 0.0, way.y);
        let y = tall - 0.5;
        block(s, paint, base + Vec3::Y * y, along, Vec3::new(2.4, 0.12, 0.1));
        for u in [-1.1, -0.55, 0.55, 1.1] {
            let p = base + along * u;
            drum(
                s,
                C(0x6f6258),
                [p.x, p.z],
                (base.y + y + 0.06, 0.05),
                (base.y + y + 0.24, 0.03),
                6,
                0.0,
            );
        }
    }
    // The bands and the box where the lines of telephone and cable meet it.
    let road = map::toward_road(d.at);
    let out = Vec3::new(road.x, 0.0, road.y);
    for y in [tall * 0.62, tall * 0.7] {
        drum(
            s,
            STEEL,
            d.at.into(),
            (base.y + y, 0.155),
            (base.y + y + 0.06, 0.155),
            10,
            0.0,
        );
    }
    if d.is("gear", "transformer") {
        let p = base + out * 0.42;
        drum(
            s,
            STEEL,
            [p.x, p.z],
            (base.y + tall - 2.2, 0.26),
            (base.y + tall - 1.25, 0.26),
            12,
            0.0,
        );
        drum(
            s,
            STEEL,
            [p.x, p.z],
            (base.y + tall - 1.25, 0.28),
            (base.y + tall - 1.18, 0.1),
            12,
            0.0,
        );
        for y in [tall - 2.0, tall - 1.5] {
            block(
                s,
                STEEL,
                base + out * 0.17 + Vec3::Y * y,
                out,
                Vec3::new(0.3, 0.06, 0.1),
            );
        }
    }
}

/// A street light on a tall steel post, whose arm rises a little over the road to a flat head.
fn light(s: &mut Scene, d: &Device) {
    let (base, tall) = (on_ground(d.at.into()), d.number("tall"));
    light_post(s, STEEL, base, tall, 0.12);
    light_arm(
        s,
        STEEL,
        Mat::LampWhite,
        base + Vec3::Y * tall,
        d.number("arm"),
        d.number("reach"),
    );
}

/// The post of a road light, which is `tall` with its arm, and so thick at the foot.
pub(super) fn light_post(s: &mut Scene, paint: Ink, base: Vec3, tall: f32, thick: f32) {
    drum(
        s,
        paint,
        [base.x, base.z],
        (base.y - 0.3, thick),
        (base.y + tall - 0.3, thick * 0.6),
        10,
        0.0,
    );
    drum(
        s,
        paint,
        [base.x, base.z],
        (base.y - 0.3, thick * 1.6),
        (base.y + 0.12, thick * 1.4),
        10,
        0.0,
    );
}

/// The arm of a road light with its flat head. `top` is over the post, as high as the head.
pub(super) fn light_arm(s: &mut Scene, paint: Ink, glow: Mat, top: Vec3, angle: f32, reach: f32) {
    let way = Vec2::from_angle(angle.to_radians());
    let along = Vec3::new(way.x, 0.0, way.y);
    let (a, b) = (top - Vec3::Y * 0.4, top + along * reach);
    let out = (b - a).normalize();
    ink(s, paint, |batch| {
        batch.tilted_block(
            (a + b) / 2.0,
            out,
            out.cross(Vec3::Y).cross(out).normalize(),
            Vec3::new(a.distance(b), 0.07, 0.07),
        )
    });
    block(s, paint, b + along * 0.3, along, Vec3::new(0.72, 0.13, 0.3));
    block(
        s,
        M(glow),
        b + along * 0.34 - Vec3::Y * 0.075,
        along,
        Vec3::new(0.44, 0.03, 0.22),
    );
}

/// What closes a hole in the road or the pavement. It is paint on the ground, a centimetre or two over what is drawn there,
/// so that nobody stumbles over it and no van stops for it.
fn cover(s: &mut Scene, d: &Device) {
    // Traced street paving is drawn up to layer 5.
    let layer = d.rest.get("over").map_or(6, |_| d.number("over") as i32 + 1);
    // On a pavement that is a slab over the ground, it lies on that.
    let slab = world::pavements::height(d.at).map_or(0, |y| ((y - map::ground(d.at)) * 100.0).ceil() as i32);
    let layer = layer.max(slab + 1);
    let size = d.numbers("size");
    let (wide, long) = (size[0], size.get(1).copied().unwrap_or(size[0]));
    let turn = if d.rest.contains_key("turn") {
        d.number("turn")
    } else {
        0.0
    };
    let (u, v) = (
        Vec2::from_angle(turn.to_radians()),
        Vec2::from_angle(turn.to_radians()).perp(),
    );
    let mut lay = |mat: Mat, [a, b]: [f32; 2], [w, l]: [f32; 2], up: i32| {
        let corners: [[f32; 2]; 4] = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
            .map(|[i, j]: [f32; 2]| (d.at + u * (a + i * w) + v * (b + j * l)).into());
        s.paint(mat, &corners, layer + up);
    };
    match *d.rest.get("form").unwrap_or(&"") {
        "round" => {
            if d.rest.contains_key("collar") {
                let c = d.number("collar");
                lay(Mat::Concrete, [0.0; 2], [c; 2], 0);
            }
            for (mat, r, up) in [(Mat::Steel, 0.5, 1), (Mat::Charcoal, 0.42, 2)] {
                let ring: Vec<[f32; 2]> = (0..16)
                    .map(|i| (d.at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0) * wide * r).into())
                    .collect();
                s.paint(mat, &ring, layer + up);
            }
        }
        // A box for cables or a valve: a lid in its frame.
        "box" => {
            let (frame, lid) = if d.is("make", "concrete") {
                (Mat::Concrete, Mat::Stone)
            } else {
                (Mat::Steel, Mat::Charcoal)
            };
            lay(frame, [0.0; 2], [wide, long], 0);
            lay(lid, [0.0; 2], [wide - 0.1, long - 0.1], 1);
        }
        // Two steel doors over a room under the pavement.
        "vault" => {
            lay(Mat::Steel, [0.0; 2], [wide, long], 0);
            for side in [-1.0, 1.0] {
                lay(
                    Mat::Charcoal,
                    [side * wide / 4.0, 0.0],
                    [wide / 2.0 - 0.1, long - 0.12],
                    1,
                );
            }
        }
        // The grate of a drain by the kerb.
        "grate" => {
            lay(Mat::Charcoal, [0.0; 2], [wide, long], 0);
            let bars = (wide / 0.16).round().max(2.0);
            for i in 0..bars as usize {
                lay(
                    Mat::Steel,
                    [((i as f32 + 0.5) / bars - 0.5) * wide, 0.0],
                    [0.06, long - 0.08],
                    1,
                );
            }
        }
        other => panic!("no such cover as {other}"),
    }
}

/// The cabinet that runs the signals of a crossing, on a low foot, with a door to the side that it faces.
fn cabinet(s: &mut Scene, d: &Device) {
    let (base, tall) = (on_ground(d.at.into()), d.number("tall"));
    let out = d.face();
    let grey = C(0xb9bcbb);
    block(s, M(Mat::Concrete), base, out, Vec3::new(0.76, 0.3, 0.86));
    block(
        s,
        grey,
        base + Vec3::Y * (0.15 + (tall - 0.15) / 2.0),
        out,
        Vec3::new(0.6, tall - 0.15, 0.7),
    );
    let f = Face::new(base + out * 0.3, out);
    slab(s, C(0xa6aaa9), f, [-0.3, 0.3], [0.25, tall - 0.12], [0.0, 0.015]);
    slab(
        s,
        C(0x5b5f60),
        f,
        [0.2, 0.24],
        [tall * 0.5, tall * 0.5 + 0.16],
        [0.015, 0.04],
    );
}

/// Lines that hang a little between two poles, one above the other.
fn wires(s: &mut Scene, d: &Device) {
    const PARTS: usize = 10;
    let count = if d.rest.contains_key("count") {
        d.number("count") as usize
    } else {
        1
    };
    let (a, b) = (on_ground(d.at.into()), on_ground(d.to.into()));
    let sag = d.at.distance(d.to) * 0.018;
    for i in 0..count {
        let high = d.number("high") - 0.55 * i as f32;
        let at = |j: usize| {
            let t = j as f32 / PARTS as f32;
            a.lerp(b, t) + Vec3::Y * (high - sag * 4.0 * t * (1.0 - t))
        };
        for j in 0..PARTS {
            let (p, q) = (at(j), at(j + 1));
            let along = (q - p).normalize();
            let side = along.cross(Vec3::Y).normalize();
            ink(s, BLACK, |batch| {
                batch.tilted_block(
                    (p + q) / 2.0,
                    along,
                    side.cross(along),
                    Vec3::new(p.distance(q), 0.025, 0.025),
                )
            });
        }
    }
}

/// A light on a wire over a crossing, in a yellow case with a lens to each side: yellow to one street, red to the other.
fn beacon(s: &mut Scene, d: &Device) {
    wires(s, d);
    let (a, b) = (on_ground(d.at.into()), on_ground(d.to.into()));
    let long = d.at.distance(d.to);
    let t = d.number("along") / long;
    let middle = a.lerp(b, t) + Vec3::Y * (d.number("high") - long * 0.018 * 4.0 * t * (1.0 - t));
    let case = C(0xc79a2a);
    let p = middle - Vec3::Y * 0.5;
    drum(
        s,
        BLACK,
        [middle.x, middle.z],
        (p.y + 0.17, 0.03),
        (middle.y + 0.04, 0.03),
        8,
        0.0,
    );
    block(s, case, p, d.face(), Vec3::new(0.38, 0.36, 0.38));
    for i in 0..4 {
        let out = Quat::from_rotation_y(i as f32 * std::f32::consts::FRAC_PI_2) * d.face();
        let f = Face::new(p + out * 0.19, out);
        disc(
            s,
            M(if i % 2 == 0 { Mat::LitGlass } else { Mat::RedLight }),
            f,
            [0.0, 0.0],
            0.14,
            0.02,
        );
        let rim = |r: f32| circle(0.0, 0.0, r, -0.2, std::f32::consts::PI + 0.2, 10);
        band(s, BLACK, f, &rim(0.145), &rim(0.165), [0.0, 0.24]);
    }
}

/// A wire over a road that signals and signs hang from, with a second one that keeps them from swinging.
fn span(s: &mut Scene, d: &Device) {
    let high = d.number("high");
    let (a, b) = (
        on_ground(d.at.into()) + Vec3::Y * high,
        on_ground(d.to.into()) + Vec3::Y * high,
    );
    let along = (b - a).normalize();
    let out = d.face();
    let line = |s: &mut Scene, down: f32| {
        ink(s, BLACK, |batch| {
            batch.tilted_block(
                (a + b) / 2.0 - Vec3::Y * down,
                along,
                out.cross(along).normalize(),
                Vec3::new(a.distance(b), 0.025, 0.025),
            )
        });
    };
    line(s, 0.0);
    let hang = |s: &mut Scene, m: f32, long: f32| {
        let p = a + along * m;
        drum(s, BLACK, [p.x, p.z], (p.y - long, 0.025), (p.y + 0.03, 0.025), 6, 0.0);
        p
    };
    let heads = d.numbers("heads");
    if !heads.is_empty() {
        line(s, 1.62);
    }
    for m in heads {
        let p = hang(s, m, 1.62);
        head(s, Face::new(p - Vec3::Y * 0.85 + out * 0.03, out), d.is("lit", "red"));
    }
    for m in d.numbers("signs") {
        let p = hang(s, m, 0.5);
        for (side, paint) in [(1.0, GREEN), (-1.0, STEEL)] {
            let f = Face::new(p - Vec3::Y * 0.7 + out * side * 0.03, out * side);
            slab(
                s,
                if side > 0.0 { WHITE } else { STEEL },
                f,
                [-0.92, 0.92],
                [-0.36, 0.36],
                [0.0, 0.02],
            );
            slab(s, paint, f, [-0.89, 0.89], [-0.33, 0.33], [0.02, 0.026]);
        }
    }
}

/// Signals over the lanes of a road whose middle ones change their direction with the time of day: on one straight arm, two
/// boxes back to back over each lane. The side that `face` names shows a green arrow over the lanes of `go` and a red cross
/// over those of `stop`, and the other side the opposite.
fn lanes(s: &mut Scene, d: &Device) {
    let (y, tall) = (on_ground(d.at.into()).y, d.number("tall"));
    drum(s, BLACK, d.at.into(), (y - 0.3, 0.17), (y + tall, 0.13), 12, 0.0);
    drum(s, BLACK, d.at.into(), (y - 0.3, 0.26), (y + 0.3, 0.24), 12, 0.0);
    let high = y + d.number("high");
    let (a, b) = (Vec3::new(d.at.x, high, d.at.y), Vec3::new(d.to.x, high + 0.12, d.to.y));
    let along = (b - a).normalize();
    ink(s, BLACK, |batch| {
        batch.tilted_block(
            (a + b) / 2.0,
            along,
            along.cross(Vec3::Y).cross(along).normalize(),
            Vec3::new(a.distance(b), 0.16, 0.16),
        )
    });
    // The cabinet on the post, away from the road, and the small box over it.
    let back = -along.with_y(0.0).normalize();
    block(
        s,
        C(0xa9adac),
        Vec3::new(d.at.x, y + 1.35, d.at.y) + back * 0.36,
        back,
        Vec3::new(0.4, 0.95, 0.6),
    );
    block(
        s,
        C(0xa9adac),
        Vec3::new(d.at.x, y + 2.35, d.at.y) + back * 0.25,
        back,
        Vec3::new(0.2, 0.55, 0.3),
    );
    for (name, green) in [("go", true), ("stop", false)] {
        for m in d.numbers(name) {
            let hang = a + along * m;
            ink(s, BLACK, |batch| {
                batch.block(hang - Vec3::Y * 0.1, along, Vec3::new(0.7, 0.05, 0.62))
            });
            for side in [1.0f32, -1.0] {
                let out = d.face() * side;
                let f = Face::new(hang - Vec3::Y * 0.42 + out * 0.08, out);
                slab(s, BLACK, f, [-0.31, 0.31], [-0.3, 0.3], [0.0, 0.3]);
                slab(s, C(0x101113), f, [-0.27, 0.27], [-0.26, 0.26], [0.3, 0.304]);
                // A hood over the lens and at its sides.
                slab(s, BLACK, f, [-0.33, 0.33], [0.3, 0.32], [0.0, 0.52]);
                for u in [-0.33, 0.31] {
                    slab(s, BLACK, f, [u, u + 0.02], [-0.1, 0.3], [0.0, 0.44]);
                }
                let lines: &[[[f32; 2]; 2]] = if green == (side > 0.0) {
                    &[
                        [[0.0, 0.2], [0.0, -0.2]],
                        [[-0.14, -0.05], [0.0, -0.2]],
                        [[0.14, -0.05], [0.0, -0.2]],
                    ]
                } else {
                    &[[[-0.17, -0.19], [0.17, 0.19]], [[-0.17, 0.19], [0.17, -0.19]]]
                };
                let lit = M(if lines.len() == 3 {
                    Mat::GreenLight
                } else {
                    Mat::RedLight
                });
                for (i, &[p, q]) in lines.iter().enumerate() {
                    bar(s, lit, f, p, q, 0.055, [0.304, 0.308 + 0.002 * i as f32]);
                }
            }
        }
    }
}

fn mast(s: &mut Scene, d: &Device) {
    let (y, tall) = (on_ground(d.at.into()).y, d.number("tall"));
    lathe(
        s,
        BLACK,
        d.at.into(),
        &[
            (y - 0.3, 0.3),
            (y + 0.25, 0.28),
            (y + 0.4, 0.16),
            (y + tall, 0.12),
            (y + tall + 0.12, 0.04),
        ],
        12,
        0.0,
    );
    // The button for people on foot, on the side of the road.
    let road = map::toward_road(d.at);
    let out = Vec3::new(road.x, 0.0, road.y);
    block(
        s,
        C(0xb99a2c),
        Vec3::new(d.at.x, y + 1.05, d.at.y) + out * 0.17,
        out,
        Vec3::new(0.08, 0.3, 0.2),
    );
}

/// The arm over the road. It springs from the mast in a curve, and carries the heads and the green name signs.
fn arm(s: &mut Scene, d: &Device) {
    let high = on_ground(d.at.into()).y + d.number("high");
    let (a, b) = (Vec3::new(d.at.x, high, d.at.y), Vec3::new(d.to.x, high, d.to.y));
    let along = (b - a).normalize();
    let point = |m: f32| a + along * m - Vec3::Y * 0.9 * (1.0 - (m / 2.6).min(1.0)).powi(2);
    let long = a.distance(b);
    let stops: Vec<f32> = (0..=6).map(|i| 2.6 * i as f32 / 6.0).chain([long]).collect();
    for w in stops.windows(2) {
        let (p, q) = (point(w[0]), point(w[1]));
        let way = (q - p).normalize();
        let thick = 0.17 - 0.07 * w[0] / long;
        ink(s, BLACK, |batch| {
            batch.tilted_block(
                (p + q) / 2.0,
                way,
                way.cross(Vec3::Y).cross(way).normalize(),
                Vec3::new(p.distance(q) + 0.02, thick, thick),
            )
        });
    }
    let out = d.face();
    for m in d.numbers("heads") {
        head(s, Face::new(point(m) + out * 0.12, out), d.is("lit", "red"));
    }
    for m in d.numbers("signs") {
        let f = Face::new(point(m) + out * 0.1, out);
        slab(s, WHITE, f, [-0.92, 0.92], [-0.36, 0.36], [0.0, 0.03]);
        slab(s, GREEN, f, [-0.89, 0.89], [-0.33, 0.33], [0.03, 0.036]);
    }
}

/// A signal of three lights in a black case, each under a visor. The middle of the case is at the face's own middle.
fn head(s: &mut Scene, f: Face, red: bool) {
    slab(s, BLACK, f, [-0.3, 0.3], [-0.68, 0.68], [0.0, 0.03]);
    slab(s, BLACK, f, [-0.18, 0.18], [-0.54, 0.54], [0.03, 0.22]);
    let lenses = [
        (0.35, C(0x4a1412), red.then_some(M(Mat::RedLight))),
        (0.0, C(0x4a3a10), None),
        (-0.35, C(0x123c28), (!red).then_some(M(Mat::GreenLight))),
    ];
    for (y, dark, lit) in lenses {
        disc(s, lit.unwrap_or(dark), f, [0.0, y], 0.14, 0.225);
        let rim = |r: f32| circle(0.0, y, r, 0.2, std::f32::consts::PI - 0.2, 8);
        band(s, BLACK, f, &rim(0.145), &rim(0.165), [0.22, 0.42]);
    }
}

/// The signal for people on foot on its post, with the button and its sign below.
fn walk(s: &mut Scene, d: &Device) {
    let base = on_ground(d.at.into());
    let attached = d.is("mount", "pole");
    if !attached {
        drum(
            s,
            BLACK,
            d.at.into(),
            (base.y - 0.3, 0.075),
            (base.y + d.number("high") + 0.4, 0.06),
            10,
            0.0,
        );
    }
    let base = base + d.face() * if attached { 0.065 } else { 0.0 };
    if attached {
        let f = Face::new(base, d.face());
        let y = d.number("high");
        slab(
            s,
            C(0xe59924),
            f,
            [-0.25, 0.25],
            [y - 0.25, y + 0.25],
            [0.065, 0.3],
        );
        slab(
            s,
            C(0xe59924),
            f,
            [-0.085, 0.085],
            [1.025, 1.22],
            [0.075, 0.153],
        );
    }
    let f = Face::new(base + Vec3::Y * d.number("high"), d.face());
    slab(s, BLACK, f, [-0.23, 0.23], [-0.23, 0.23], [0.1, 0.32]);
    slab(s, BLACK, f, [-0.23, 0.23], [0.23, 0.26], [0.1, 0.5]);
    let lit = M(if d.is("lit", "stop") {
        Mat::RedLight
    } else {
        Mat::WhitePaint
    });
    // A hand, or somebody who walks.
    let parts: &[[f32; 4]] = if d.is("lit", "stop") {
        &[
            [-0.09, -0.14, 0.08, 0.02],
            [-0.09, 0.02, -0.055, 0.12],
            [-0.045, 0.02, -0.01, 0.15],
            [0.0, 0.02, 0.035, 0.15],
            [0.045, 0.02, 0.08, 0.12],
            [0.09, -0.07, 0.13, 0.03],
        ]
    } else {
        &[
            [-0.03, 0.1, 0.03, 0.16],
            [-0.04, -0.03, 0.04, 0.09],
            [-0.09, -0.16, -0.03, -0.03],
            [0.03, -0.16, 0.09, -0.03],
        ]
    };
    for &[u0, v0, u1, v1] in parts {
        slab(s, lit, f, [u0, u1], [v0, v1], [0.32, 0.326]);
    }
    let f = Face::new(base, d.face());
    slab(s, WHITE, f, [-0.12, 0.12], [1.3, 1.65], [0.1, 0.12]);
    for y in [1.37, 1.45, 1.53] {
        slab(
            s,
            BLACK,
            f,
            [-0.09, 0.09],
            [y - 0.02, y + 0.02],
            [0.12, 0.124],
        );
    }
    slab(s, BLACK, f, [-0.07, 0.07], [1.05, 1.2], [0.08, 0.16]);
}

fn sign(s: &mut Scene, d: &Device) {
    let (base, tall) = (on_ground(d.at.into()), d.number("tall"));
    let f = Face::new(base, d.face());
    if d.is("kind", "banner") {
        return signs::banner(s, f, tall);
    }
    if d.is("kind", "directions") {
        return signs::directions(s, base, tall, f);
    }
    let f = if d.is("mount", "pole") {
        f.moved(0.0, 0.0, 0.16)
    } else {
        slab(s, STEEL, f, [-0.03, 0.03], [-0.3, tall], [-0.06, 0.0]);
        f
    };
    let y = tall - 0.42;
    let text = d.rest.get("text").map(|t| t.replace('_', " "));
    let words = |s: &mut Scene, mat: Mat, text: &str, y: f32, room: f32, most: f32| {
        // A letter and its gap are six dots wide.
        let pixel = (room / (text.chars().count() as f32 * 6.0)).min(most);
        s.letters(mat, text, f.p(0.0, y, 0.026), f.right, f.out, pixel);
    };
    let kind = d.rest["kind"];
    // The plates are open behind: this is the bare metal that shows there.
    let behind = Face {
        right: -f.right,
        out: -f.out,
        ..f
    };
    match kind {
        "stop" => {
            poly(
                s,
                STEEL,
                behind,
                &circle(
                    0.0,
                    y,
                    0.41,
                    std::f32::consts::PI / 8.0,
                    std::f32::consts::PI * 17.0 / 8.0,
                    8,
                )[..8],
                0.0,
            );
            for (r, paint, out) in [(0.41, WHITE, 0.012), (0.375, C(0xb01c22), 0.018)] {
                let corners: Vec<_> = circle(
                    0.0,
                    y,
                    r,
                    std::f32::consts::PI / 8.0,
                    std::f32::consts::PI * 17.0 / 8.0,
                    8,
                )[..8]
                    .to_vec();
                prism(s, paint, f, &corners, [0.0, out]);
            }
            words(s, Mat::WhitePaint, "STOP", y, 0.6, 0.026);
        }
        "yield" => {
            poly(
                s,
                STEEL,
                behind,
                &[[-0.45, y + 0.26], [0.45, y + 0.26], [0.0, y - 0.52]],
                0.0,
            );
            for (r, paint, out) in [(0.52, C(0xb01c22), 0.012), (0.27, WHITE, 0.018)] {
                prism(
                    s,
                    paint,
                    f,
                    &[
                        [-r * 0.87, y + r / 2.0],
                        [r * 0.87, y + r / 2.0],
                        [0.0, y - r],
                    ],
                    [0.0, out],
                );
            }
        }
        "street" => {
            slab(s, GREEN, f, [-0.6, 0.6], [y - 0.13, y + 0.13], [0.0, 0.02]);
            words(
                s,
                Mat::WhitePaint,
                text.as_deref().unwrap_or(""),
                y,
                1.1,
                0.02,
            );
        }
        "parking" => {
            slab(
                s,
                WHITE,
                f,
                [-0.15, 0.15],
                [tall - 0.46, tall],
                [0.0, 0.012],
            );
            slab(
                s,
                C(0x2f6b45),
                f,
                [-0.12, 0.12],
                [tall - 0.43, tall - 0.36],
                [0.012, 0.016],
            );
            slab(
                s,
                C(0x2f6b45),
                f,
                [-0.12, 0.12],
                [tall - 0.12, tall - 0.04],
                [0.012, 0.016],
            );
        }
        "junction" => signs::junction(s, f, y),
        "speed" | "no-parking" => {
            let speed = kind == "speed";
            let (half, h) = if speed { (0.30, 0.76) } else { (0.19, 0.55) };
            slab(
                s,
                if speed { BLACK } else { C(0x9e2827) },
                f,
                [-half, half],
                [tall - h, tall],
                [0.0, 0.012],
            );
            slab(
                s,
                WHITE,
                f,
                [-half + 0.015, half - 0.015],
                [tall - h + 0.015, tall - 0.015],
                [0.012, 0.018],
            );
            if speed {
                words(s, Mat::Charcoal, "SPEED", tall - 0.13, 0.51, 0.017);
                words(s, Mat::Charcoal, "LIMIT", tall - 0.28, 0.51, 0.017);
                words(s, Mat::Charcoal, d.rest["text"], tall - 0.54, 0.44, 0.037);
            } else {
                for (i, line) in ["NO", "PARKING", "THIS SIDE", "OF STREET"]
                    .into_iter()
                    .enumerate()
                {
                    words(
                        s,
                        Mat::Maroon,
                        line,
                        tall - 0.1 - i as f32 * 0.115,
                        0.33,
                        0.012,
                    );
                }
            }
        }
        "notice" => {
            // A white plate with a word on each line, and a small yellow one under it.
            slab(
                s,
                WHITE,
                f,
                [-0.23, 0.23],
                [tall - 0.61, tall],
                [0.0, 0.012],
            );
            let lines: Vec<&str> = text.as_deref().unwrap_or("").split(' ').collect();
            for (i, line) in lines.iter().enumerate() {
                words(
                    s,
                    Mat::Charcoal,
                    line,
                    tall - 0.61 * (i as f32 + 0.5) / lines.len() as f32,
                    0.38,
                    0.014,
                );
            }
            slab(
                s,
                C(0xe0a021),
                f,
                [-0.12, 0.12],
                [tall - 1.08, tall - 0.68],
                [0.0, 0.012],
            );
        }
        "narrow" => {
            // A yellow diamond with the two sides of a road that come together.
            poly(
                s,
                STEEL,
                behind,
                &[[0.0, y - 0.54], [0.54, y], [0.0, y + 0.54], [-0.54, y]],
                0.0,
            );
            for (r, paint, out) in [(0.54, C(0x1f1d18), 0.012), (0.515, C(0xe0b021), 0.018)] {
                prism(
                    s,
                    paint,
                    f,
                    &[[0.0, y - r], [r, y], [0.0, y + r], [-r, y]],
                    [0.0, out],
                );
            }
            for way in [-1.0, 1.0] {
                for [a, b] in [
                    [[0.17, -0.24], [0.17, -0.06]],
                    [[0.17, -0.06], [0.09, 0.06]],
                    [[0.09, 0.06], [0.09, 0.24]],
                ] {
                    bar(
                        s,
                        C(0x1f1d18),
                        f,
                        [way * a[0], y + a[1]],
                        [way * b[0], y + b[1]],
                        0.05,
                        [0.018, 0.022],
                    );
                }
            }
        }
        "route" => {
            slab(s, WHITE, f, [-0.5, 0.5], [y - 0.38, y + 0.38], [0.0, 0.02]);
            words(
                s,
                Mat::Charcoal,
                text.as_deref().unwrap_or(""),
                y,
                0.9,
                0.03,
            );
        }
        other => panic!("no such sign as {other}"),
    }
}

impl Scene {
    /// A fire hydrant, its large outlet to the road. One that is out of service is bagged.
    /// The shape and colour are made up: the layer gives neither.
    pub(super) fn hydrant(&mut self, map::Hydrant { at, works }: map::Hydrant) {
        let model = if works {
            "utilities/hydrants/standard"
        } else {
            "utilities/hydrants/bagged"
        };
        self.place("hydrant", model, |s| {
            let base = on_ground(at);
            let road = map::toward_road(at.into());
            let (to_road, along) = (Vec3::new(road.x, 0.0, road.y), Vec3::new(-road.y, 0.0, road.x));
            s.mat(Mat::Yellow)
                .block(base + Vec3::Y * 0.35, along, Vec3::new(0.24, 0.7, 0.24));
            s.mat(Mat::Yellow)
                .block(base + Vec3::Y * 0.6, along, Vec3::new(0.44, 0.13, 0.13));
            s.mat(Mat::Yellow).block(
                base + to_road * 0.14 + Vec3::Y * 0.45,
                along,
                Vec3::new(0.18, 0.18, 0.1),
            );
            s.mat(Mat::Trim)
                .block(base + Vec3::Y * 0.74, along, Vec3::new(0.18, 0.1, 0.18));
            if !works {
                s.mat(Mat::DarkCloth)
                    .block(base + Vec3::Y * 0.66, along, Vec3::new(0.52, 0.42, 0.4));
            }
        });
    }
}

#[test]
fn mounted_fixtures_do_not_generate_a_second_post() {
    let mut checked = 0;
    for line in include_str!("../../tools/exteriors/rust/data/street-devices.txt")
        .lines()
        .filter(|line| !line.starts_with('#') && line.contains(" mount="))
    {
        let d = parse(line);
        let mut scene = Scene::default();
        match d.kind {
            "walk" => walk(&mut scene, &d),
            "sign" => sign(&mut scene, &d),
            other => panic!("unexpected mounted device {other}"),
        }
        let bottom = scene
            .batches
            .values()
            .flat_map(|batch| batch.faces())
            .flat_map(|(points, _)| points)
            .map(|p| p.y)
            .reduce(f32::min)
            .expect("mounted fixture must draw geometry");
        assert!(bottom > on_ground(d.at.into()).y + 0.9, "{line}");
        checked += 1;
    }
    assert_eq!(checked, 4);
}

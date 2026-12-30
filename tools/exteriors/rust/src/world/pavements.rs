//! Pavements of streets, from data: raised slabs of concrete or brick with a kerb, dropped where a drive or a ramp crosses,
//! with a verge of grass where there is one. The map alone has a flat strip of one width beside a road. A street gets the real
//! ones from a file in `data/pavements`, whose README says how it is written, and which `tools/pavements.py` gives its heights.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};
use std::collections::HashMap;

use super::{kit::wound, parcel::Floor};
use crate::{
    batch::contains,
    city::{self, Mat, Scene},
};

const FILES: &[&str] = &[
    include_str!("../../data/pavements/washington-avenue.txt"),
    include_str!("../../data/pavements/third-cherry.txt"),
];

/// How far the ground is under the top of the slabs.
const UNDER: f32 = 0.08;
/// How far beside a slab a point of the ground can be and still be a corner of a square under it.
const REACH: f32 = 1.42;
const KERB: f32 = 0.15;

/// A place across a pavement: at the face of the kerb, and at the back; the heights of both, and of the road by the kerb.
#[derive(Clone, Copy)]
struct Row {
    kerb: Vec2,
    back: Vec2,
    high: [f32; 2],
    road: f32,
}

/// What a pavement is like from one row to the next.
#[derive(Clone, Copy, PartialEq)]
struct Look {
    top: Top,
    /// Whether the kerb is painted yellow.
    yellow: bool,
    /// Whether little is left of that paint.
    worn: bool,
    /// The colour of the slabs, before each gets its own.
    tone: [f32; 3],
    /// How much of the way from the kerb to the back is grass.
    verge: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Top {
    Concrete,
    Brick,
    Asphalt,
    /// A pad of bumps that is felt underfoot, orange.
    Pad,
    /// Concrete with yellow bars over it, where cars cross.
    Barred,
    Grass,
}

/// The pavement between two rows. Two triangles make its top, so that it can bend, and each is a floor.
struct Part {
    rows: [Row; 2],
    look: Look,
    /// How far along the street it starts, for the joints, and how far apart those are.
    from: f32,
    slab: f32,
}

impl Part {
    fn outline(&self) -> Vec<[f32; 2]> {
        let [a, b] = self.rows;
        wound([a.kerb, b.kerb, b.back, a.back].map(Into::into).to_vec())
    }

    /// The corners of its top: at the kerb and the back of the first row, then of the second.
    fn corners(&self) -> [Vec3; 4] {
        let [a, b] = self.rows;
        [
            (a.kerb, a.high[0]),
            (a.back, a.high[1]),
            (b.kerb, b.high[0]),
            (b.back, b.high[1]),
        ]
        .map(|(p, y)| Vec3::new(p.x, y, p.y))
    }

    /// A place on its top: so far along it, and across it from the kerb, both from 0 to 1.
    fn at(&self, along: f32, across: f32) -> Vec3 {
        let [a, b, c, d] = self.corners();
        // On the same two triangles as the floor.
        if along + across <= 1.0 {
            a + (c - a) * along + (b - a) * across
        } else {
            d + (b - d) * (1.0 - along) + (c - d) * (1.0 - across)
        }
    }

    fn floors(&self) -> [Floor; 2] {
        let [a, b, c, d] = self.corners();
        [[a, b, c], [d, c, b]].map(|[p, q, r]| {
            let normal = (q - p).cross(r - p);
            Floor {
                plan: wound([p, q, r].map(|p| [p.x, p.z]).to_vec()),
                at: p,
                slope: Vec2::new(-normal.x / normal.y, -normal.z / normal.y),
                thick: 0.2,
            }
        })
    }

    fn middle(&self) -> Vec2 {
        let [a, b] = self.rows;
        (a.kerb + a.back + b.kerb + b.back) / 4.0
    }
    fn length(&self) -> f32 {
        (self.rows[0].kerb.distance(self.rows[1].kerb) + self.rows[0].back.distance(self.rows[1].back)) / 2.0
    }
}

static PARTS: LazyLock<Vec<Part>> = LazyLock::new(|| FILES.iter().flat_map(|file| read(file)).collect());

fn read(file: &str) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut last: Option<(Row, Look)> = None;
    let (mut slab, mut gone) = (1.5, 0.0);
    for line in file
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
    {
        let words: Vec<&str> = line.split_whitespace().collect();
        let keys: HashMap<&str, &str> = words.iter().filter_map(|word| word.split_once('=')).collect();
        if words[0] == "walk" {
            (last, gone) = (None, 0.0);
            slab = keys.get("slab").map_or(1.5, |n| n.parse().expect("slab= is a length"));
            continue;
        }
        assert_eq!(words[0], "row", "a line of a pavement: {line}");
        let n: Vec<f32> = words[1..].iter().map_while(|word| word.parse().ok()).collect();
        let [kx, kz, bx, bz, y0, y1, road] = n[..] else {
            panic!("a row has seven numbers: {line}")
        };
        let row = Row {
            kerb: Vec2::new(kx, kz),
            back: Vec2::new(bx, bz),
            high: [y0, y1],
            road,
        };
        let top = match *keys.get("top").unwrap_or(&"concrete") {
            "concrete" => Top::Concrete,
            "brick" => Top::Brick,
            "asphalt" => Top::Asphalt,
            "pad" => Top::Pad,
            "barred" => Top::Barred,
            "grass" => Top::Grass,
            other => panic!("no such top as {other}"),
        };
        let verge = keys.get("verge").map_or(0.0, |n| {
            n.parse::<f32>().expect("verge= is a length") / row.kerb.distance(row.back)
        });
        let tone = match *keys.get("tone").unwrap_or(&"grey") {
            "grey" => [146.0, 141.0, 130.0],
            "brown" => [152.0, 131.0, 106.0],
            "pale" => [178.0, 173.0, 161.0],
            "dark" => [118.0, 115.0, 108.0],
            other => panic!("no such tone as {other}"),
        };
        let paint = keys.get("paint").copied();
        let look = Look {
            top,
            yellow: paint.is_some(),
            worn: paint == Some("worn"),
            tone,
            verge,
        };
        if let Some((before, look)) = last {
            let part = Part {
                rows: [before, row],
                look,
                from: gone,
                slab,
            };
            gone += part.length();
            parts.push(part);
        }
        // A row that ends a stretch: the next one starts anew.
        last = (!keys.contains_key("end")).then_some((row, look));
    }
    parts
}

/// A part, its floors, and the box round it with room for the ground that `level` changes beside it.
struct Spot {
    part: &'static Part,
    floors: [Floor; 2],
    area: [f32; 4],
}

/// Which parts are near each small square of the map. `level` is asked for every point of the ground, and there are hundreds of parts.
struct Squares {
    spots: Vec<Spot>,
    /// The box round all of them.
    whole: [f32; 4],
    /// The numbers of the parts whose box touches a square, in their order.
    squares: HashMap<IVec2, Vec<u32>>,
}

impl Squares {
    /// How long a square is.
    const SIDE: f32 = 4.0;

    fn of(p: Vec2) -> IVec2 {
        (p / Self::SIDE).floor().as_ivec2()
    }

    fn near(&self, p: Vec2) -> impl Iterator<Item = &Spot> + Clone {
        let holds = move |b: &[f32; 4]| p.x >= b[0] && p.x <= b[2] && p.y >= b[1] && p.y <= b[3];
        let found = if holds(&self.whole) {
            self.squares.get(&Self::of(p))
        } else {
            None
        };
        found
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .map(|&n| &self.spots[n as usize])
            .filter(move |spot| holds(&spot.area))
    }
}

static SQUARES: LazyLock<Squares> = LazyLock::new(|| {
    let grow = |[x0, z0, x1, z1]: [f32; 4]| [x0 - REACH, z0 - REACH, x1 + REACH, z1 + REACH];
    let spots: Vec<Spot> = PARTS
        .iter()
        .map(|part| Spot {
            part,
            floors: part.floors(),
            area: grow(city::bounds(&part.outline())),
        })
        .collect();
    let whole = spots
        .iter()
        .map(|spot| spot.area)
        .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |all, b| {
            [all[0].min(b[0]), all[1].min(b[1]), all[2].max(b[2]), all[3].max(b[3])]
        });
    let mut squares: HashMap<IVec2, Vec<u32>> = HashMap::default();
    for (
        n,
        Spot {
            area: [x0, z0, x1, z1], ..
        },
    ) in spots.iter().enumerate()
    {
        let (from, to) = (Squares::of(Vec2::new(*x0, *z0)), Squares::of(Vec2::new(*x1, *z1)));
        for i in from.x..=to.x {
            for j in from.y..=to.y {
                squares.entry(IVec2::new(i, j)).or_default().push(n as u32);
            }
        }
    }
    Squares { spots, whole, squares }
});

/// The height of a point of the ground: just under the slabs, so that nothing comes up through them, and as low as the road on
/// the other side of the kerb, which the survey blurs.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let near = SQUARES.near(p);
    // Where two pavements lie over one another, the ground is under the lower one.
    if let Some(lowest) = near
        .clone()
        .flat_map(|spot| &spot.floors)
        .filter(|floor| contains(&floor.plan, p))
        .map(|floor| floor.height(p))
        .reduce(f32::min)
    {
        return lowest - UNDER;
    }
    let mut y = natural;
    for spot in near {
        let [a, b] = spot.part.rows;
        let low = |row: Row| [row.high[0] - 0.02, row.high[1] - 0.02];
        let edges = [
            (a.kerb, b.kerb, [a.road, b.road], true),
            (a.back, b.back, [low(a)[1], low(b)[1]], false),
            (a.kerb, a.back, low(a), false),
            (b.kerb, b.back, low(b), false),
        ];
        for (from, to, high, is_road) in edges {
            let along = to - from;
            let share = ((p - from).dot(along) / along.length_squared()).clamp(0.0, 1.0);
            let away = p.distance(from + along * share);
            let line = high[0] + (high[1] - high[0]) * share;
            if is_road && away < 0.9 {
                y = line;
            } else if !is_road && away < REACH {
                y = y.min(line);
            }
            // Where the ground falls away behind it, a steep bank carries the slab.
            if !is_road && away < REACH && natural < line - 0.35 {
                y = y.max(line - 0.1 - 0.9 * away);
            }
        }
    }
    y
}

/// The height of the pavement at a place, if there is one.
pub fn height(p: Vec2) -> Option<f32> {
    SQUARES
        .near(p)
        .flat_map(|spot| &spot.floors)
        .find(|floor| contains(&floor.plan, p))
        .map(|floor| floor.height(p))
}

const BESIDE: f32 = 11.;
/// Whether a piece of a road of the map has its pavements from here, and so none of its own.
pub fn along(a: Vec2, b: Vec2) -> bool {
    // Most roads are nowhere near any of them.
    let middle = (a + b) / 2.0;
    let [x0, z0, x1, z1] = SQUARES.whole;
    let far = middle.x < x0 - BESIDE || middle.x > x1 + BESIDE || middle.y < z0 - BESIDE || middle.y > z1 + BESIDE;
    !far && PARTS
        .iter()
        .any(|part| part.middle().distance_squared(middle) < BESIDE * BESIDE)
}

pub(in crate::city) fn centers() -> impl Iterator<Item = [f32; 2]> {
    PARTS.iter().map(|p| p.middle().into())
}
/// The importer assigns each measured slab to exactly one street asset.
pub(in crate::city) fn draw_section(s: &mut Scene, start: usize, end: usize) {
    for part in &PARTS[start..end] {
        let [a, b] = part.rows;
        let into = |row: Row| row.kerb + (row.kerb - row.back).normalize() * 1.4;
        s.paint(
            Mat::Asphalt,
            &wound([a.kerb, b.kerb, into(b), into(a)].map(Into::into).to_vec()),
            0,
        );
        part.draw(s);
    }
}

impl Part {
    fn draw(&self, s: &mut Scene) {
        let [a, b, c, d] = self.corners();
        let up = |p: Vec3, y: f32| p + Vec3::Y * y;
        let normal = {
            let n = (b - a).cross(c - a).normalize();
            if n.y < 0.0 { -n } else { n }
        };
        let mat = match self.look.top {
            Top::Concrete | Top::Barred | Top::Pad => Mat::Concrete,
            Top::Brick => Mat::RedPaver,
            Top::Asphalt => Mat::Asphalt,
            Top::Grass => Mat::Lawn,
        };
        for corners in [[a, b, c], [d, c, b]] {
            s.mat(mat).triangle(corners, normal);
        }
        // The sides that show: the face of the kerb, and the back where the ground is lower.
        let out = |from: Vec3, to: Vec3, p: Vec3| {
            let away = (from - p) * Vec3::new(1.0, 0.0, 1.0);
            let along = (to - from).normalize();
            (away - along * away.dot(along)).normalize()
        };
        let foot = self.rows.map(|row| row.road - 0.12);
        let paint = match (self.look.yellow, self.look.worn) {
            (true, false) => 0xD0A02E,
            (true, true) => 0xB3A372,
            _ => 0xA7A297,
        };
        s.tinted(paint, |batch| {
            let face = [a, c, Vec3::new(c.x, foot[1], c.z), Vec3::new(a.x, foot[0], a.z)];
            batch.quad(face, out(a, c, b));
            let wide = [a.distance(b), c.distance(d)];
            batch.quad(
                [
                    up(a, 0.006),
                    up(c, 0.006),
                    up(c.lerp(d, KERB / wide[1]), 0.006),
                    up(a.lerp(b, KERB / wide[0]), 0.006),
                ],
                normal,
            );
        });
        s.mat(mat).quad([b, d, up(d, -0.3), up(b, -0.3)], out(b, d, a));

        let long = self.length();
        let across = |s: &mut Scene, at: f32, [from, to]: [f32; 2], wide: f32, lift: f32, lean: f32, rgb: u32| {
            let (near, far) = ((at / long).clamp(0.0, 1.0), ((at + wide) / long).clamp(0.0, 1.0));
            let (near2, far2) = (
                ((at + lean) / long).clamp(0.0, 1.0),
                ((at + lean + wide) / long).clamp(0.0, 1.0),
            );
            // In two halves, as the top bends along its diagonal.
            let half = (from + to) / 2.0;
            let mid = |u: f32, v: f32| (u + v) / 2.0;
            let corners = |p: f32, q: f32, u0: f32, u1: f32, v0: f32, v1: f32| {
                [self.at(u0, p), self.at(u1, p), self.at(v1, q), self.at(v0, q)].map(|p| up(p, lift))
            };
            let quads = [
                corners(from, half, near, far, mid(near, near2), mid(far, far2)),
                corners(half, to, mid(near, near2), mid(far, far2), near2, far2),
            ];
            s.tinted(rgb, |batch| quads.into_iter().for_each(|quad| batch.quad(quad, normal)));
        };
        let edge = KERB / a.distance(b).max(KERB * 2.0);
        if self.look.verge > edge {
            for corners in [
                [
                    self.at(0.0, edge),
                    self.at(0.0, self.look.verge),
                    self.at(1.0, self.look.verge),
                ],
                [self.at(0.0, edge), self.at(1.0, self.look.verge), self.at(1.0, edge)],
            ] {
                s.mat(Mat::Lawn).triangle(corners.map(|p| up(p, 0.02)), normal);
            }
        }
        let inner = [edge.max(self.look.verge), 1.0];
        match self.look.top {
            Top::Concrete | Top::Barred => {
                // One slab after another at even places along the whole street, whatever the rows are, each of its own colour.
                let first = (self.from / self.slab).floor();
                let mut slab = first;
                while slab * self.slab < self.from + long {
                    let start = (slab * self.slab - self.from).max(0.0);
                    let end = ((slab + 1.0) * self.slab - self.from).min(long);
                    // The number of a slab and the street's direction, not the row, so that a slab over two parts is one colour.
                    let chance = city::chance(
                        IVec2::new(slab as i32, (self.look.tone[0] + self.slab * 10.0) as i32),
                        77,
                    );
                    let rgb = self.look.tone.map(|c| (c * (0.9 + 0.2 * chance)).round() as u32);
                    if end - start > 0.03 {
                        across(
                            s,
                            start,
                            inner,
                            end - start,
                            0.004,
                            0.0,
                            (rgb[0] << 16) | (rgb[1] << 8) | rgb[2],
                        );
                    }
                    if slab > first {
                        across(s, start, inner, 0.018, 0.0075, 0.0, 0x4E4A44);
                    }
                    slab += 1.0;
                }
            }
            Top::Pad => {
                let count = (long / 0.12).round().max(1.0);
                across(s, 0.0, inner, long, 0.006, 0.0, 0xC9781E);
                for i in 0..count as usize {
                    across(
                        s,
                        (i as f32 + 0.3) * long / count,
                        [inner[0] + 0.02, 0.98],
                        0.035,
                        0.016,
                        0.0,
                        0xE08D2B,
                    );
                }
            }
            _ => {}
        }
        if self.look.top == Top::Barred {
            let mut at = 0.25;
            while at + 0.7 < long {
                across(s, at, inner, 0.18, 0.009, 0.5, 0xC9A436);
                at += 0.95;
            }
        }
    }
}

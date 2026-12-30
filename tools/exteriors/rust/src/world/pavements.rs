//! Pavements of streets, from data: raised slabs of concrete or brick with a kerb, dropped where a drive or a ramp crosses,
//! with a verge of grass where there is one. The map alone has a flat strip of one width beside a road. A street gets the real
//! ones from a file in `data/pavements`, whose README says how it is written, and which `tools/pavements.py` gives its heights.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};
use std::collections::HashMap;

use super::{kit::wound, parcel::Floor};
use crate::{
    batch::contains,
    city::{self},
};

const FILES: &[&str] = &[include_str!("../../data/pavements/washington-avenue.txt")];

/// How far the ground is under the top of the slabs.
const UNDER: f32 = 0.08;
/// How far beside a slab a point of the ground can be and still be a corner of a square under it.
const REACH: f32 = 1.42;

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

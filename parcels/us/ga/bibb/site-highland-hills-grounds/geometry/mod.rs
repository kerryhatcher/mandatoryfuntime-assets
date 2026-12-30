//! The woods round Highland Hills Baptist Church: the walking trail, the scout hut, the amphitheater, and the
//! way on foot from the church by the basketball court to the trail.
//!
//! The trail is a dirt track, one lane wide, that is cut into the slope all round the church. Trees hide it in photos from
//! above, but the lidar survey shows it. Places are in the block coordinates of the map, and heights are above the lab's
//! floor, 103.0 m above sea level. Sources are in `docs/research/highland-hills-baptist-church.md`.

mod amphitheater;
mod court;
mod hut;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::{
    city::{
        world::{
            kit::{self, Model},
            outdoors::{self, up},
            parcel::*,
            yard,
        },
        *,
    },
    map::Patch,
};

pub static PARCEL: Parcel = Parcel {
    address: "Woods of Highland Hills Baptist Church, 1370 Briarcliff Road",
    evidence: &[
        Evidence {
            what: "The trail: its line, how high it lies, and that it is cut level into the slope",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, along the line that the owner drew on 26 December 2026",
        },
        Evidence {
            what: "The trail is a dirt road of one lane, closed by a chain",
            known: Known::Seen,
            from: "The owner, 26 December 2026",
        },
        Evidence {
            what: "Where the chains hang, and their posts",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The hut: place, size, heights and slopes of its roofs, chimney",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The hut's front: boards, door, roof over it, sign, step, flagpole, table and vent",
            known: Known::Seen,
            from: "A photo by the owner from the trail, December 2026",
        },
        Evidence {
            what: "The hut's sides and back, and the height of the flagpole",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Ten rows of the amphitheater: their curve, spacing and heights",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 2025, and lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Its brick walks at both ends, the plaza, the stair from the car park, the walls and the bench",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 2025. Trees hide the southern walk, which is in the owner's photo",
        },
        Evidence {
            what: "The cross on its brick foot, and the row of clipped shrubs",
            known: Known::Seen,
            from: "A photo by the owner, December 2026",
        },
        Evidence {
            what: "Where exactly the cross stands and how tall it is, to about 2 m and 1 m",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "How many steps the walks and the stair have, and the heights of the low walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The court: its place, size and height, and the crosswalk and the landing in the car park",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo, 2026, and the county's elevation model",
        },
        Evidence {
            what: "The way from the church to the trail: two benches between low brick walls, brick stairs, the court's wall, the terraced path and the light",
            known: Known::Seen,
            from: "A map marked by the owner, 28 December 2026, and the owner's words",
        },
        Evidence {
            what: "How many steps and terraces there are, the hoop, the lines of the court, the height of the light, and the last part of the path",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    // The map has the hut as a plain house.
    also: &[Vec2::new(-1652.6, -2442.9)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1455.0, -2475.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        MODEL.draw(s);
        hut::draw(s);
        amphitheater::draw(s);
        court::draw(s);
        draw_chains(s);
    },
    ground: paint,
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    hut::build(&mut m);
    amphitheater::build(&mut m);
    court::build(&mut m);
    m
});

/// The middle of the trail, from the car park's west side round the church to the drive in the east.
pub const TRAIL: [[f32; 2]; 42] = [
    [-1602.9, -2513.8],
    [-1610.7, -2511.5],
    [-1615.4, -2508.8],
    [-1617.2, -2506.5],
    [-1618.8, -2501.1],
    [-1619.5, -2474.1],
    [-1613.8, -2438.7],
    [-1615.9, -2423.8],
    [-1621.0, -2406.6],
    [-1629.2, -2356.3],
    [-1627.9, -2338.4],
    [-1624.9, -2326.7],
    [-1614.7, -2311.7],
    [-1610.0, -2307.5],
    [-1597.1, -2299.5],
    [-1580.2, -2292.5],
    [-1559.0, -2290.0],
    [-1544.0, -2291.8],
    [-1526.4, -2296.2],
    [-1514.9, -2299.7],
    [-1500.9, -2305.3],
    [-1491.2, -2312.2],
    [-1486.7, -2316.2],
    [-1475.2, -2330.2],
    [-1459.2, -2347.8],
    [-1446.5, -2359.9],
    [-1430.8, -2390.6],
    [-1425.1, -2417.0],
    [-1413.6, -2441.5],
    [-1406.6, -2476.8],
    [-1408.1, -2488.6],
    [-1409.7, -2494.3],
    [-1424.7, -2527.0],
    [-1433.0, -2542.9],
    [-1442.5, -2554.5],
    [-1447.1, -2558.2],
    [-1452.5, -2560.7],
    [-1458.6, -2561.9],
    [-1476.6, -2559.1],
    [-1496.1, -2551.1],
    [-1503.8, -2546.3],
    [-1510.0, -2540.8],
];
/// How wide its dirt is. The level ground is some 4.7 m across.
const TRACK: f32 = 3.2;

const COUNT: usize = 271 * 296;

static HEIGHTS: [i16; COUNT] = {
    let bytes = include_bytes!("highland-hills-ground.bin");
    let mut all = [0; COUNT];
    let mut i = 0;
    while i < COUNT {
        all[i] = i16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]);
        i += 1;
    }
    all
};

/// The ground at every metre, made by `tools/highland_ground.py`.
pub static PATCH: Patch = Patch {
    first: IVec2::new(-1665, -2570),
    wide: 271,
    heights: &HEIGHTS,
};

fn line(points: &[[f32; 2]]) -> Vec<Vec2> {
    points.iter().map(|&p| p.into()).collect()
}

/// A strip with its corners cut to fit, so that no part of it lies on another.
fn ribbon(points: &[Vec2], wide: f32) -> Vec<Vec<[f32; 2]>> {
    let side = |i: usize| {
        let before = (points[i] - points[i.saturating_sub(1)]).normalize_or_zero();
        let after = (points[(i + 1).min(points.len() - 1)] - points[i]).normalize_or_zero();
        let across = (before + after).normalize().perp();
        let along = if i == 0 { after } else { before };
        across * wide / 2.0 / across.dot(along.perp())
    };
    (0..points.len() - 1)
        .map(|i| {
            [
                points[i] + side(i),
                points[i + 1] + side(i + 1),
                points[i + 1] - side(i + 1),
                points[i] - side(i),
            ]
            .map(Into::into)
            .to_vec()
        })
        .map(kit::wound)
        .collect()
}

/// Paints the part of the trail, the paths and the plaza that is in a tile.
fn paint(s: &mut Scene, tile: IVec2) {
    let (low, high) = (
        tile.as_vec2() * crate::map::TILE,
        (tile + 1).as_vec2() * crate::map::TILE,
    );
    if low.x > -1395.0 || high.x < -1668.0 || low.y > -2280.0 || high.y < -2572.0 {
        return;
    }
    for piece in ribbon(&line(&TRAIL), TRACK) {
        s.paint_in(tile, Mat::Dirt, &piece, -4);
    }
    hut::paint(s, tile);
    amphitheater::paint(s, tile);
    court::paint(s, tile);
}

/// Where a chain hangs across the trail, and which way the trail runs there.
const CHAINS: [([f32; 2], [f32; 2]); 2] = [
    ([-1613.0, -2510.2], [-0.867, 0.498]),
    ([-1505.5, -2544.8], [-0.748, 0.664]),
];
/// How far its posts are from the middle. There is room to walk past them.
const POST: f32 = 1.95;

fn posts((at, way): ([f32; 2], [f32; 2])) -> [Vec2; 2] {
    let side = Vec2::from(way).normalize().perp() * POST;
    [Vec2::from(at) - side, Vec2::from(at) + side]
}

fn draw_chains(s: &mut Scene) {
    for chain in CHAINS {
        let [a, b] = posts(chain);
        for p in [a, b] {
            drum(
                s,
                C(0x4d4a45),
                p.into(),
                (up(p, -0.3).y, 0.07),
                (up(p, 1.0).y, 0.07),
                8,
                0.0,
            );
        }
        const LINKS: usize = 44;
        let link = |i: usize| {
            let t = i as f32 / LINKS as f32;
            up(a, 0.86).lerp(up(b, 0.86), t) - Vec3::Y * 0.26 * 4.0 * t * (1.0 - t)
        };
        for i in 0..LINKS {
            let (from, to) = (link(i), link(i + 1));
            let along = (to - from).normalize();
            let above = (Vec3::Y - along * along.y).normalize();
            // Every other link is turned.
            let size = if i % 2 == 0 {
                Vec3::new(0.105, 0.045, 0.018)
            } else {
                Vec3::new(0.105, 0.018, 0.045)
            };
            ink(s, M(Mat::Steel), |batch| {
                batch.tilted_block((from + to) / 2.0, along, above, size)
            });
        }
    }
}

//! The playground of Amerson River Park with its pavilion of timber and the restrooms: the pad of dark rubber with decks, slides,
//! bridge and swings under ten sails, the walks round it, and the pines.
//!
//! In the frame `u` runs to the right and `v` down on the map, both turned a little, from the pad's north-west corner. Heights in
//! the frame are above the pad. Sources are in `notes/amerson-playground.md` in the research cache.

mod pavilion;
mod play;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    five_star_stadium::beam,
    st_joseph_church::shapes::{
        Ink::{self, C},
        block, drum, sheet3,
    },
};
use crate::{
    city::{
        Mat, Scene,
        world::{
            home::*,
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Playground at Amerson River Park",
    evidence: &[
        Evidence {
            what: "The pad, its sails and their posts, walks, squares of brick, pavilion and restrooms: place and size",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Height of the sails, roofs, trees and ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Decks, ramp, slides, stairs, bridge, swings, boat and the small set, the timbers, tables and walls of the pavilion",
            known: Known::Seen,
            from: "A photo at Wikimedia Commons, photos of the county's pages of 2016 and 2019",
        },
        Evidence {
            what: "Olive-sage vertical board-and-batten restroom siding, dark hip roof, vents, rear utility boxes, split-rail timber fence, granite landscape boulders and wooden trailhead signs",
            known: Known::Seen,
            from: "Ground-level photos of 2019-2024",
        },
        Evidence {
            what: "How the decks lie to each other under the sails, and how high each is; where the benches stand",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-4316.8, -1998.2), Vec2::new(-4265.8, -1982.2)],
    ..Parcel::EMPTY
};

const CORNER: Vec2 = Vec2::new(-4305.6, -2014.9);
const U: Vec2 = Vec2::new(0.97957, -0.20111);
const V: Vec2 = Vec2::new(0.20111, 0.97957);
/// The pad lies level.
const PAD: f32 = -4.15;
const EDGE: [[f32; 2]; 7] = [
    [0.0, 0.0],
    [10.9, -0.2],
    [15.8, 0.6],
    [21.4, 4.5],
    [21.3, 20.3],
    [20.2, 23.8],
    [0.0, 23.6],
];

const GREEN: Ink = C(0x14594d);
const BROWN: Ink = C(0x8b7a70);
const CREAM: Ink = C(0xd6cfbd);
const LEAF: Ink = C(0x1b7a4c);

fn at(u: f32, v: f32) -> Vec2 {
    CORNER + U * u + V * v
}
fn frame(p: Vec2) -> [f32; 2] {
    [(p - CORNER).dot(U), (p - CORNER).dot(V)]
}
fn lift(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
fn way(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0.0, v.y)
}
/// A place in the frame, so high over the pad.
fn up(u: f32, v: f32, y: f32) -> Vec3 {
    lift(at(u, v), PAD + y)
}
fn plan([u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
    outline(&[[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
}
fn outline(corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
    wound(corners.iter().map(|&[u, v]| at(u, v).into()).collect())
}
fn line(points: &[[f32; 2]]) -> Vec<Vec2> {
    points.iter().map(|&[u, v]| at(u, v)).collect()
}

/// The ground under the pad, its walks and the pavilion is level. Its grid has steps of five metres here, so the edge lies well outside.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if p.distance_squared(CORNER) > 60.0 * 60.0 {
        return natural;
    }
    let [u, v] = frame(p);
    if u > -25.5 && u < 27.0 && v > -5.6 && v < 29.5 {
        PAD
    } else {
        natural
    }
}

/// The restrooms, on the way to the car park: deep olive-sage vertical board-and-batten siding,
/// dark shingle hip roof with deep eaves, stacked vents, and rear utility boxes (IMG_1224).
static RESTROOMS: Home = Home {
    at: [-4266.7, -1977.5, 10.7],
    floor: -4.25,
    coat: Coat {
        wall: C(0x4d563c),
        boards: None,
        base: C(0x5c605a),
        trim: C(0x3a4030),
        shutter: C(0x2f3428),
        roof: C(0x504842),
        door: C(0x2f3830),
    },
    parts: &[Part::new([-4.1, 0.9, 4.1, 8.7], 3.3, 0.85, Crown::Hip(6.3))],
    lumps: &[
        // Vertical board-and-batten timber ribs across the back and side walls (IMG_1224).
        ([-3.6, 8.68, -3.52, 8.75], 0.0, 3.25, C(0x424a33)),
        ([-2.8, 8.68, -2.72, 8.75], 0.0, 3.25, C(0x424a33)),
        ([-2.0, 8.68, -1.92, 8.75], 0.0, 3.25, C(0x424a33)),
        ([-1.2, 8.68, -1.12, 8.75], 0.0, 3.25, C(0x424a33)),
        ([-0.4, 8.68, -0.32, 8.75], 0.0, 3.25, C(0x424a33)),
        ([0.4, 8.68, 0.48, 8.75], 0.0, 3.25, C(0x424a33)),
        ([1.2, 8.68, 1.28, 8.75], 0.0, 3.25, C(0x424a33)),
        ([2.0, 8.68, 2.08, 8.75], 0.0, 3.25, C(0x424a33)),
        ([2.8, 8.68, 2.88, 8.75], 0.0, 3.25, C(0x424a33)),
        ([3.6, 8.68, 3.68, 8.75], 0.0, 3.25, C(0x424a33)),
        // Dark-green electrical cabinet and white meter boxes mounted on the rear wall (IMG_1224).
        ([-2.45, 8.70, -1.25, 9.05], 0.0, 1.05, C(0x3a4836)),
        ([-2.38, 8.70, -2.02, 8.95], 1.15, 1.48, C(0xe2e4e0)),
        ([-1.85, 8.70, -1.48, 8.95], 1.15, 1.56, C(0xd6d8d5)),
    ],
    walls: &[
        (On::Front(0.9), &[hole(Kind::Door, &[-2.0, 2.0], 0.5, [0.0, 2.1])]),
        (On::Left(-4.1), &[hole(Kind::Louvre, &[2.6, 6.8], 0.5, [2.1, 2.7])]),
        (On::Right(4.1), &[hole(Kind::Louvre, &[2.6, 6.8], 0.5, [2.1, 2.7])]),
        (
            On::Back(8.7),
            &[
                hole(Kind::Louvre, &[0.15], 0.24, [0.82, 1.24]),
                hole(Kind::Louvre, &[0.15], 0.24, [2.20, 2.62]),
            ],
        ),
    ],
    ..Home::EMPTY
};
static SMALL: LazyLock<Model> = LazyLock::new(|| RESTROOMS.model());

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    play::build(&mut m);
    pavilion::build(&mut m);
    m
});

static DETAIL: Detail = Detail {
    at: Vec2::new(-4292.0, -2006.0),
    open_ground: false,

    cellars: || RESTROOMS.cellars(),
    doors: || RESTROOMS.doors(),

    tops: || RESTROOMS.tops(),

    contents: |s| {
        MODEL.draw(s);
        play::draw(s);
        pavilion::draw(s);
        RESTROOMS.draw(s, &SMALL);
        draw_grounds_extras(s);
    },
    ground: |s, tile| {
        RESTROOMS.ground(s, tile);
        paint(s, tile);
    },
};

fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Charcoal, &outline(&EDGE), 3);
    // The kerb of concrete round the rubber, and the walks beside it.
    let mut kerb = line(&EDGE);
    kerb.push(at(0.0, 0.0));
    s.lay_path(tile, Mat::Concrete, &kerb, 0.36, 4);
    for part in [
        [-1.95, -1.7, 0.0, 14.4],
        [0.0, -1.7, 10.9, -0.1],
        [-5.4, 13.4, 0.0, 25.0],
        [0.0, 23.7, 20.2, 25.0],
    ] {
        s.lay(tile, Mat::Concrete, &plan(part), 2);
    }
    s.lay_path(tile, Mat::Concrete, &line(&[[20.2, 24.2], [22.6, 27.6]]), 2.0, 2);
    s.lay(tile, Mat::Dirt, &plan([-5.3, 16.9, -3.1, 23.6]), 3);
    for part in [[-7.3, 13.7, -5.0, 16.1], [-3.2, 17.2, -1.2, 19.6]] {
        s.lay(tile, Mat::RedPaver, &plan(part), 4);
    }
    s.lay(tile, Mat::Concrete, &plan(pavilion::FLOOR), 3);
    // From the pavilion and the restrooms to the walk along the car park.
    let map = |points: &[[f32; 2]]| points.iter().map(|&p| Vec2::from(p)).collect::<Vec<_>>();
    s.lay_path(
        tile,
        Mat::Concrete,
        &map(&[[-4314.0, -1989.0], [-4311.6, -1975.4]]),
        2.8,
        3,
    );
    s.lay_path(
        tile,
        Mat::Concrete,
        &map(&[[-4266.9, -1978.6], [-4267.6, -1968.6]]),
        2.2,
        3,
    );
    s.lay_path(
        tile,
        Mat::Concrete,
        &map(&[
            [-4329.0, -1976.4],
            [-4314.0, -1974.9],
            [-4292.0, -1971.0],
            [-4270.0, -1967.8],
            [-4250.0, -1965.3],
        ]),
        2.4,
        2,
    );
}

/// Split-rail rustic timber fence behind the restrooms, weathered granite boulders beside the pavilion,
/// and twin-post wooden municipal park trail signs (IMG_1224, #534, #540).
fn draw_grounds_extras(s: &mut Scene) {
    let wood = C(0x6b5642);
    let sign_brown = C(0x524030);
    // Split-rail timber fence sections behind the restroom building (IMG_1224).
    for rail in [
        [Vec2::new(-4277.5, -1984.5), Vec2::new(-4271.2, -1986.2)],
        [Vec2::new(-4261.2, -1988.2), Vec2::new(-4254.0, -1989.8)],
    ] {
        let along = (rail[1] - rail[0]).normalize();
        let len = rail[0].distance(rail[1]);
        let posts = 4usize;
        for i in 0..posts {
            let p = rail[0].lerp(rail[1], i as f32 / (posts - 1) as f32);
            let y = map::ground(p);
            block(s, wood, Vec3::new(p.x, y + 0.55, p.y), way(along), Vec3::new(0.14, 1.35, 0.14));
        }
        let mid = rail[0].lerp(rail[1], 0.5);
        let my = map::ground(mid);
        for ry in [0.42_f32, 0.78, 1.10] {
            block(s, wood, Vec3::new(mid.x, my + ry, mid.y), way(along), Vec3::new(len, 0.09, 0.06));
        }
    }
    // Weathered tan granite landscape boulders near the timber pavilion & trail edge (#540).
    for (p, r) in [
        (at(-6.8, 22.8), 0.72),
        (at(-5.6, 23.4), 0.48),
        (at(-21.4, 15.2), 0.65),
        (at(-22.2, 13.8), 0.45),
    ] {
        outdoors::boulder(s, p, r * 0.35, r);
    }
    // Twin-post wooden municipal park trail sign ("GREAT LAWN" style, #534) beside the main trail.
    for (p, dir) in [(at(-4.4, 25.4), U), (at(18.6, 25.6), U)] {
        let y = map::ground(p);
        let right = way(dir);
        for side in [-0.55_f32, 0.55] {
            block(
                s,
                sign_brown,
                Vec3::new(p.x, y + 0.72, p.y) + right * side,
                right,
                Vec3::new(0.11, 1.65, 0.11),
            );
        }
        block(s, sign_brown, Vec3::new(p.x, y + 1.18, p.y), right, Vec3::new(1.18, 0.62, 0.07));
        block(
            s,
            C(0xebe9e0),
            Vec3::new(p.x, y + 1.18, p.y),
            right,
            Vec3::new(1.06, 0.50, 0.085),
        );
    }
}

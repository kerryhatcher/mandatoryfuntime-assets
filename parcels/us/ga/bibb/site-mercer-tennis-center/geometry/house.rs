//! The center itself. `u` runs to the east along its south front, and `v` in from there to the north.

use super::*;

const BRICK: Ink = Ink::M(Mat::RedBrick);
const PALE: Ink = C(0xb9a78c);
const STONE: Ink = C(0xd9cfba);
const DARK: Ink = C(0x2a2d32);

pub static HOME: Home = Home {
    at: [-1002.75, 2191.2, 0.0],
    floor: 30.3,
    coat: Coat {
        wall: BRICK,
        boards: None,
        base: BRICK,
        trim: STONE,
        shutter: DARK,
        roof: C(0x3f454d),
        door: Ink::M(Mat::Bark),
    },
    parts: &[
        Part::new([-2.25, 0.0, 2.25, 9.3], 6.5, 0.85, Crown::Hip(8.5)),
        Part::new([-6.35, 1.4, -2.25, 9.3], 3.7, 0.0, Crown::Flat(0.9)),
        Part::new([-5.25, 0.3, -2.25, 1.4], 3.7, 0.0, Crown::Flat(0.6)),
        Part::new([2.25, 0.3, 4.95, 1.8], 3.7, 0.0, Crown::Flat(0.6)),
        Part::new([2.25, 1.8, 7.45, 9.3], 3.7, 0.0, Crown::Flat(1.0)),
        Part::new([-12.95, 5.1, -6.35, 15.0], 3.7, 0.0, Crown::Flat(0.8)),
        Part::new([-6.35, 9.3, 3.25, 24.6], 4.1, 0.0, Crown::Flat(0.8)),
        Part::new([3.25, 13.8, 4.25, 20.6], 4.1, 0.0, Crown::Flat(1.0)).ink(PALE),
        Part::new([-12.95, 24.6, 4.25, 34.7], 3.7, 0.0, Crown::Flat(0.8)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Shop, &[0.0], 0.95, [0.0, 2.7]),
                hole(Kind::Fixed([4, 1]), &[0.0], 1.3, [5.0, 5.8]),
            ],
        ),
        (
            On::Front(5.1),
            &[hole(Kind::Fixed([2, 2]), &[-11.2, -8.6], 0.5, [0.8, 2.75])],
        ),
        (
            On::Right(7.45),
            &[hole(Kind::Fixed([2, 3]), &[4.4, 6.7], 0.5, [0.7, 2.75])],
        ),
        (
            On::Right(4.25),
            &[hole(Kind::Fixed([2, 2]), &[15.9, 18.5], 0.5, [1.75, 2.75])],
        ),
        (
            On::Right(3.25),
            &[hole(Kind::Fixed([2, 1]), &[11.6, 22.6], 0.6, [2.1, 2.7])],
        ),
        (On::Left(-6.35), &[hole(Kind::Shop, &[16.9], 0.9, [0.0, 2.4])]),
        (On::Back(15.0), &[hole(Kind::Glazed, &[-9.6], 0.5, [0.0, 2.25])]),
        (On::Back(34.7), &[hole(Kind::Glazed, &[2.4], 0.5, [0.0, 2.25])]),
    ],
    porches: &[Porch {
        deck: [1.2, 34.7, 4.2, 36.6],
        y: [-0.03, 2.75],
        beam: 0.2,
        over: 0.05,
        roof: Crown::Flat(0.0),
        post: Post::Square(0.06),
        posts: &[[1.3, 36.5], [4.1, 36.5]],
        rails: &[&[[1.27, 34.8], [1.27, 36.53], [4.13, 36.53]]],
        steps: &[([4.2, 35.6], On::Right(0.0), 1.6, Mat::Concrete)],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    skins: &[
        // A plinth of stone toward the street, where the ground falls away.
        Skin(On::Right(4.25), [24.6, 34.7], [-1.9, 0.0], 0.07, STONE),
        Skin(On::Right(4.25), [13.8, 20.6], [-1.2, 0.3], 0.07, STONE),
        Skin(On::Right(7.45), [1.8, 9.3], [-0.9, -0.1], 0.06, STONE),
        // Panels of pale brick.
        Skin(On::Right(7.45), [2.5, 3.1], [0.0, 4.2], 0.02, PALE),
        Skin(On::Right(7.45), [8.1, 8.7], [0.0, 4.2], 0.02, PALE),
        Skin(On::Right(4.25), [25.2, 26.0], [0.1, 4.0], 0.02, PALE),
        Skin(On::Right(4.25), [33.4, 34.2], [0.1, 4.0], 0.02, PALE),
        Skin(On::Front(0.3), [-4.6, -3.0], [0.0, 3.5], 0.02, PALE),
        Skin(On::Front(0.3), [3.0, 4.5], [0.0, 3.5], 0.02, PALE),
        Skin(On::Front(24.6), [-12.4, -6.95], [0.9, 3.5], 0.02, PALE),
        // Lintels.
        Skin(On::Right(7.45), [3.8, 5.0], [2.85, 3.25], 0.05, STONE),
        Skin(On::Right(7.45), [6.1, 7.3], [2.85, 3.25], 0.05, STONE),
        Skin(On::Right(4.25), [15.3, 16.5], [2.85, 3.15], 0.05, STONE),
        Skin(On::Right(4.25), [17.9, 19.1], [2.85, 3.15], 0.05, STONE),
        Skin(On::Front(5.1), [-11.8, -10.6], [2.85, 3.25], 0.05, STONE),
        Skin(On::Front(5.1), [-9.2, -8.0], [2.85, 3.25], 0.05, STONE),
    ],
    signs: &[
        Plate {
            on: On::Left(-6.35),
            at: [20.9, 3.35],
            text: "MACON UNIVERSITY",
            dot: 0.055,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Left(-6.35),
            at: [20.9, 2.75],
            text: "COURTS",
            dot: 0.055,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Right(4.25),
            at: [29.7, 3.35],
            text: "JANET & CARLISLE OVERSTREET",
            dot: 0.026,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Right(4.25),
            at: [29.7, 3.02],
            text: "TENNIS CENTER",
            dot: 0.026,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Right(4.25),
            at: [29.7, 2.35],
            text: "U",
            dot: 0.07,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Right(4.25),
            at: [29.7, 1.62],
            text: "KEVIN & CAROLYN SCHECK",
            dot: 0.026,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Right(4.25),
            at: [29.7, 1.29],
            text: "GOLF PERFORMANCE CENTER",
            dot: 0.026,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
    ],
    units: &[
        ([-9.6, 10.6], 3.7),
        ([-0.6, 12.6], 4.1),
        ([-1.4, 21.4], 4.1),
        ([-0.2, 28.4], 3.7),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lawns: &[
            &[[4.4, 9.4], [10.4, 9.4], [10.4, 35.0], [4.4, 35.0]],
            &[[7.6, -0.6], [10.4, -0.6], [10.4, 9.4], [7.6, 9.4]],
            &[[-13.0, -0.6], [-6.6, -0.6], [-6.6, 5.0], [-13.0, 5.0]],
        ],
        beds: &[
            &[[2.4, -0.7], [7.4, -0.7], [7.4, 0.25], [2.4, 0.25]],
            &[[-6.3, -0.7], [-2.4, -0.7], [-2.4, 0.25], [-6.3, 0.25]],
            &[[7.5, 0.6], [8.5, 0.6], [8.5, 9.2], [7.5, 9.2]],
            &[[4.3, 9.6], [5.4, 9.6], [5.4, 34.2], [4.3, 34.2]],
        ],
        paths: &[
            (
                Mat::Concrete,
                &[[-13.9, 6.4], [-13.7, 2.6], [-12.0, -0.6], [-9.4, -1.7], [11.6, -1.7]],
                1.5,
            ),
            (Mat::Concrete, &[[0.0, 0.0], [0.0, -1.7]], 2.6),
            (Mat::Concrete, &[[0.4, -2.4], [0.4, -20.4]], 3.1),
            (Mat::Concrete, &[[7.0, 35.6], [11.6, 35.6]], 1.5),
        ],
        shrubs: &[
            ([3.0, -0.3], 0.4, 0.75, Mat::FreshLeaf),
            ([4.0, -0.35], 0.42, 0.8, Mat::FreshLeaf),
            ([5.0, -0.3], 0.4, 0.75, Mat::FreshLeaf),
            ([6.0, -0.35], 0.42, 0.8, Mat::FreshLeaf),
            ([6.9, -0.3], 0.4, 0.75, Mat::FreshLeaf),
            ([-3.2, -0.3], 0.4, 0.75, Mat::FreshLeaf),
            ([-4.2, -0.35], 0.42, 0.8, Mat::FreshLeaf),
            ([-5.2, -0.3], 0.4, 0.75, Mat::FreshLeaf),
            ([8.0, 1.6], 0.35, 0.6, Mat::DarkLeaf),
            ([8.0, 3.2], 0.35, 0.6, Mat::DarkLeaf),
            ([8.0, 7.8], 0.35, 0.6, Mat::DarkLeaf),
            ([4.9, 11.0], 0.35, 0.6, Mat::DarkLeaf),
            ([4.9, 12.8], 0.35, 0.6, Mat::DarkLeaf),
            ([4.9, 22.0], 0.35, 0.6, Mat::DarkLeaf),
            ([4.9, 25.4], 0.35, 0.6, Mat::DarkLeaf),
            ([4.9, 28.0], 0.35, 0.6, Mat::DarkLeaf),
            ([4.9, 30.6], 0.35, 0.6, Mat::DarkLeaf),
            ([4.9, 33.0], 0.35, 0.6, Mat::DarkLeaf),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "mercer_tennis_golf",
    storeys: &[[0.0, 2.9], [3.0, 6.3]],
    trim: C(0x2b3138),
    rooms: &[
        Section {
            level: 0,
            plan: [-2.25, 0.0, 2.25, 9.3],
        }, // lobby
        Section {
            level: 1,
            ..Section {
                level: 0,
                plan: [-2.25, 0.0, 2.25, 9.3],
            }
        }, // its upper half
        Section {
            level: 0,
            plan: [-6.35, 1.4, -2.25, 9.3],
        }, // the lobby's side
        Section {
            level: 0,
            plan: [2.25, 1.8, 7.45, 9.3],
        }, // conference
        Section {
            level: 0,
            plan: [-12.95, 5.1, -6.35, 15.0],
        }, // tennis lounge
        Section {
            level: 0,
            plan: [-1.6, 9.3, 0.4, 24.6],
        }, // hall
        Section {
            level: 0,
            plan: [-6.35, 9.3, -1.6, 12.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [-6.35, 12.2, -1.6, 15.2],
        }, // coaches
        Section {
            level: 0,
            plan: [-6.35, 15.2, -1.6, 24.6],
        }, // golf lounge
        Section {
            level: 0,
            plan: [0.4, 9.3, 3.25, 13.8],
        }, // restroom
        Section {
            level: 0,
            plan: [0.4, 13.8, 4.25, 20.6],
        }, // women's lockers
        Section {
            level: 0,
            plan: [0.4, 20.6, 3.25, 24.6],
        }, // repairs
        Section {
            level: 0,
            plan: [-1.6, 24.6, 0.4, 34.7],
        }, // hall
        Section {
            level: 0,
            plan: [0.4, 24.6, 4.25, 31.6],
        }, // men's lockers
        Section {
            level: 0,
            plan: [0.4, 31.6, 4.25, 34.7],
        }, // way out to the street
        Section {
            level: 0,
            plan: [-7.3, 24.6, -1.6, 29.6],
        }, // hitting bay
        Section {
            level: 0,
            plan: [-12.95, 24.6, -7.3, 29.6],
        }, // hitting bay
        Section {
            level: 0,
            plan: [-12.95, 29.6, -1.6, 34.7],
        }, // putting
    ],
};

pub fn spot(u: f32, v: f32) -> Vec2 {
    HOME.site().at(u, v)
}

/// The patio, and its fence of iron between piers of brick, open at the south where two steps go down.
const PATIO: [[f32; 2]; 10] = [
    [-6.2, 15.02],
    [-6.2, 24.58],
    [-12.97, 24.58],
    [-12.97, 26.3],
    [-14.85, 26.3],
    [-16.85, 24.3],
    [-16.85, 15.3],
    [-14.75, 13.0],
    [-12.97, 13.0],
    [-12.97, 15.02],
];
const FENCE: [[[f32; 2]; 2]; 6] = [
    [[-12.97, 26.15], [-14.8, 26.15]],
    [[-14.8, 26.15], [-16.7, 24.25]],
    [[-16.7, 24.25], [-16.7, 21.3]],
    [[-16.7, 21.3], [-16.7, 18.3]],
    [[-16.7, 18.3], [-16.7, 15.35]],
    [[-16.7, 15.35], [-14.72, 13.15]],
];
/// The tables of the patio, each with its umbrella and four chairs.
const TABLES: [[f32; 2]; 4] = [[-9.2, 22.2], [-12.2, 21.4], [-12.4, 17.4], [-14.6, 19.4]];

/// Which way each of the four chairs stands from its table.
fn chair_way(i: usize) -> Vec2 {
    Vec2::from_angle(0.6 + i as f32 * std::f32::consts::FRAC_PI_2)
}
fn square(p: Vec2, wide: f32) -> Vec<[f32; 2]> {
    outdoors::rect([p.x - wide / 2.0, p.y - wide / 2.0, p.x + wide / 2.0, p.y + wide / 2.0])
}

pub fn build(m: &mut Model) {
    let up = HOME.floor;
    let deck = up - 0.04;
    m.floor(
        turned(PATIO.iter().map(|&[u, v]| spot(u, v)).collect()),
        deck,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );
    for [a, b] in FENCE {
        let (a, b) = (spot(a[0], a[1]), spot(b[0], b[1]));
        // The wall that holds the patio, and the rail on it.
        m.solid(Mat::RedBrick, Model::band(a, b, 0.24), 27.6, deck - 0.005);
        m.edge(a, b, 0.12, deck - 0.3, deck + 1.1);
        m.solid(Mat::RedBrick, square(b, 0.44), 27.6, deck + 1.12);
        m.show(Mat::Stone, square(b, 0.54), deck + 1.12, deck + 1.24);
    }
    outdoors::steps(
        m,
        spot(-13.85, 11.6),
        spot(-13.85, 13.02),
        1.5,
        [map::ground(spot(-13.85, 11.6)).min(deck - 0.3), deck],
        Mat::Concrete,
    );
    // Nobody gets under the slab beside the steps.
    for [u0, u1] in [[-15.3, -14.64], [-13.06, -12.8]] {
        m.edge(spot(u0, 12.9), spot(u1, 12.9), 0.24, 27.6, deck + 1.1);
    }
    // Nor walks into their sides.
    for u in [-14.68, -13.02] {
        m.edge(spot(u, 12.0), spot(u, 13.0), 0.1, 27.6, deck + 0.3);
    }
    for [u, v] in TABLES {
        let p = spot(u, v);
        m.show(Mat::Charcoal, outdoors::round(p, 0.6, 14), deck + 0.7, deck + 0.74);
        m.edge(p - Vec2::X * 0.42, p + Vec2::X * 0.42, 0.84, deck, deck + 0.8);
        m.show(Mat::Charcoal, outdoors::round(p, 0.05, 8), deck, deck + 0.7);
        for i in 0..4 {
            let out = chair_way(i);
            m.edge(p + out * 0.64, p + out * 1.1, 0.44, deck, deck + 0.86);
        }
        m.show(Mat::Charcoal, outdoors::round(p, 0.3, 10), deck, deck + 0.04);
    }
    // The dark wall in the lobby, with the screen on it.
    let site = HOME.site();
    m.solid(Mat::Navy, site.plan([-5.5, 8.75, -2.7, 8.95]), up, up + 2.78);
    m.show(Mat::Charcoal, site.plan([-4.9, 8.69, -3.3, 8.74]), up + 1.4, up + 2.3);
    // Screens to hit into, and mats before them.
    for u in [-4.4, -10.2] {
        m.show(
            Mat::Trim,
            site.plan([u - 1.8, 29.34, u + 1.8, 29.38]),
            up + 0.15,
            up + 2.6,
        );
        m.edge(spot(u - 1.8, 29.36), spot(u + 1.8, 29.36), 0.1, up, up + 2.6);
        m.show(
            Mat::FreshLeaf,
            site.plan([u - 0.75, 26.6, u + 0.75, 27.9]),
            up - 0.02,
            up + 0.03,
        );
    }
    // The sign by the walk.
    let (a, b) = (spot(9.0, -0.4), spot(9.0, 0.9));
    let foot = map::ground(a).min(map::ground(b)) - 0.3;
    m.solid(Mat::Charcoal, Model::band(a, b, 0.16), foot + 0.65, foot + 1.75);
    for p in [a, b] {
        m.solid(Mat::Charcoal, square(p, 0.16), foot, foot + 1.8);
    }
    m.edge(a, b, 0.16, foot, foot + 1.8);
}

pub fn draw(s: &mut Scene) {
    let site = HOME.site();
    let up = HOME.floor;
    let deck = up - 0.04;
    let p = |u: f32, y: f32, v: f32| lift(spot(u, v), y);
    // Flat canopies on rods over the way in and over the door to the patio.
    site.cuboid(s, DARK, [-1.7, 1.7], [up + 3.05, up + 3.25], [-2.1, 0.0]);
    for u in [-1.5, 1.5] {
        beam(s, DARK, p(u, up + 3.2, -1.9), p(u, up + 4.3, -0.02), 0.03, 0.03);
    }
    site.cuboid(s, DARK, [-7.75, -6.36], [up + 2.75, up + 2.93], [15.5, 18.3]);
    // Pipes for the rain with their boxes.
    for (u, v) in [
        (-2.65, -0.02 + 0.3),
        (2.65, -0.02 + 0.3),
        (3.33, 13.5),
        (3.33, 20.9),
        (7.53, 9.05),
        (-9.7, 24.52),
    ] {
        site.cuboid(s, DARK, [u - 0.06, u + 0.06], [up - 0.5, up + 3.3], [v - 0.12, v]);
        site.cuboid(s, DARK, [u - 0.17, u + 0.17], [up + 3.3, up + 3.62], [v - 0.22, v]);
    }
    // Iron between the piers of the patio.
    for [a, b] in FENCE {
        iron(s, spot(a[0], a[1]), spot(b[0], b[1]), [deck + 0.06, deck + 1.02]);
    }
    // Closed umbrellas of orange cloth, and chairs of wire.
    for [u, v] in TABLES {
        let at = spot(u, v);
        let foot = [at.x, at.y];
        drum(s, DARK, foot, (deck + 0.7, 0.025), (deck + 2.75, 0.025), 6, 0.0);

        drum(s, C(0xf5f5ef), foot, (deck + 1.2, 0.24), (deck + 2.6, 0.06), 9, 0.0);
        for i in 0..4 {
            let out = chair_way(i);
            let seat = at + out * 0.86;
            block(s, DARK, lift(seat, deck + 0.44), way(out), Vec3::new(0.42, 0.03, 0.42));
            block(
                s,
                DARK,
                lift(seat + out * 0.21, deck + 0.66),
                way(out),
                Vec3::new(0.03, 0.36, 0.42),
            );
            for (x, y) in [(-0.17, -0.17), (0.17, -0.17), (-0.17, 0.17), (0.17, 0.17)] {
                let leg = seat + out * x + out.perp() * y;
                beam(s, DARK, lift(leg, deck), lift(leg, deck + 0.44), 0.025, 0.025);
            }
        }
    }
    // Words on the sign, to both sides.
    let ground = map::ground(spot(9.0, -0.4)).min(map::ground(spot(9.0, 0.9))) - 0.3;
    for side in [-1.0_f32, 1.0] {
        let toward = Vec3::X * side;
        let right = Vec3::Y.cross(toward).normalize();
        let on = |y: f32| p(9.0, ground + y, 0.25) + toward * 0.09;
        for (text, y, dot) in [
            ("OVERSTREET", 1.5, 0.02),
            ("TENNIS CENTER", 1.32, 0.013),
            ("SCHECK GOLF", 1.08, 0.018),
            ("PERFORMANCE CENTER", 0.9, 0.0105),
        ] {
            words(s, C(0xf2f0ea), text, on(y), right, Vec3::Y, dot);
        }
    }
}

/// Bars of iron between two places.
pub fn iron(s: &mut Scene, a: Vec2, b: Vec2, [low, high]: [f32; 2]) {
    for y in [low, high] {
        beam(s, DARK, lift(a, y), lift(b, y), 0.04, 0.04);
    }
    let count = (a.distance(b) / 0.13).ceil() as usize;
    for i in 1..count {
        let p = a.lerp(b, i as f32 / count as f32);
        beam(s, DARK, lift(p, low), lift(p, high), 0.018, 0.018);
    }
}

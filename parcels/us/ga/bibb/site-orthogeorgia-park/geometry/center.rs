//! The Cantrell Family Baseball Performance Center of 2026, along University Center Drive. The street lies higher than the field: its
//! main floor is up at the deck, and the floor with the cages is level with the field. `u` runs to the north-west along its street
//! front, and `v` in towards the field.

use super::*;

const BRICK: Ink = C(0x8c4a3a);
const STONE: Ink = C(0xd9cfba);

const TEAM_WHITE: Ink = C(0xf5f5ef);
const LOW: f32 = -4.1;

pub static HOME: Home = Home {
    at: [-1244.2, 2205.6, 194.5],
    floor: 35.1,
    coat: Coat {
        wall: BRICK,
        boards: None,
        base: BRICK,
        trim: C(0x2f3438),
        shutter: C(0x2a2d30),
        roof: C(0x43494f),
        door: C(0x2f3438),
    },
    parts: &[
        Part::new([-15.3, 0.0, 15.3, 10.6], 3.75, 0.0, Crown::Wide(6.7)),
        Part::new([-15.3, 10.6, -9.4, 16.0], 3.75, 0.0, Crown::Deep(5.9)),
        Part::new([-9.4, 10.6, 15.3, 15.5], -0.32, 0.0, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([4, 2]), &[12.6, 8.0, -1.4, -6.4, -11.2], 1.05, [0.7, 2.9]),
                hole(Kind::Shop, &[3.4], 0.9, [0.0, 2.4]),
            ],
        ),
        (
            On::Back(10.6),
            &[
                hole(Kind::Fixed([3, 1]), &[-6.7, -2.0, 7.4, 12.2], 1.6, [0.15, 2.6]),
                hole(Kind::Shop, &[2.7], 0.9, [0.0, 2.4]),
            ],
        ),
        (
            On::Back(16.0),
            &[
                hole(Kind::Fixed([3, 3]), &[-12.35], 1.5, [0.3, 3.1]),
                hole(Kind::Louvre, &[-12.35], 0.25, [4.1, 4.8]),
            ],
        ),
        (On::Back(15.5), &[hole(Kind::Glazed, &[-7.4], 0.5, [LOW, LOW + 2.25])]),
        (
            On::Right(15.3),
            &[
                hole(Kind::Fixed([4, 2]), &[5.3], 1.6, [0.6, 2.9]),
                sash(&[2.6, 8.0], 0.4, [0.6, 2.9]),
                hole(Kind::Louvre, &[5.3], 0.3, [4.6, 5.5]),
            ],
        ),
        (
            On::Left(-15.3),
            &[
                sash(&[2.6, 8.0, 13.3], 0.4, [0.6, 2.9]),
                hole(Kind::Fixed([2, 2]), &[5.3], 1.2, [0.6, 2.9]),
                hole(Kind::Glazed, &[13.3], 0.5, [LOW, LOW + 2.25]),
                hole(Kind::Louvre, &[5.3], 0.3, [4.6, 5.5]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [1.6, -2.2, 5.2, 0.0],
        y: [-0.03, 2.75],
        beam: 0.25,
        over: 0.1,
        roof: Crown::Flat(0.0),
        post: Post::Square(0.08),
        posts: &[[1.75, -2.05], [5.05, -2.05]],
        rails: &[&[[1.68, -0.1], [1.68, -2.12], [5.12, -2.12]]],
        steps: &[([5.2, -1.1], On::Right(0.0), 1.7, Mat::Concrete)],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    // Piers in the wall of the lower floor, under the deck.
    lumps: &[
        ([-9.0, 15.4, -8.4, 15.85], -4.8, -0.06, BRICK),
        ([-4.3, 15.4, -3.7, 15.85], -4.8, -0.06, BRICK),
        ([0.4, 15.4, 1.0, 15.85], -4.8, -0.06, BRICK),
        ([5.1, 15.4, 5.7, 15.85], -4.8, -0.06, BRICK),
        ([9.8, 15.4, 10.4, 15.85], -4.8, -0.06, BRICK),
        ([14.6, 15.4, 15.2, 15.85], -4.8, -0.06, BRICK),
        // Low walls round the yard with the machines.
        ([-21.6, 1.0, -21.3, 7.6], -5.0, -2.6, BRICK),
        ([-21.6, 7.6, -15.3, 7.9], -5.0, -2.6, BRICK),
        ([-21.6, 0.7, -15.3, 1.0], -5.0, -2.6, BRICK),
    ],
    skins: &[
        Skin(On::Front(0.0), [-15.3, 15.3], [-0.35, -0.05], 0.06, STONE),
        Skin(On::Front(0.0), [-15.3, 15.3], [3.4, 3.7], 0.06, STONE),
        Skin(On::Right(15.3), [0.0, 10.6], [-0.35, -0.05], 0.06, STONE),
        Skin(On::Left(-15.3), [0.0, 16.0], [-0.35, -0.05], 0.06, STONE),
        Skin(On::Back(16.0), [-15.3, -9.4], [-0.35, -0.05], 0.06, STONE),
        Skin(On::Back(16.0), [-14.0, -10.7], [-3.4, -0.8], 0.05, STONE),
        Skin(On::Back(10.6), [-9.4, 15.3], [3.4, 3.7], 0.06, STONE),
    ],
    signs: &[
        Plate {
            on: On::Front(0.0),
            at: [-6.4, 3.16],
            text: "CANTRELL FAMILY",
            dot: 0.04,
            mat: Mat::Trim,
            board: Plank::None,
        },
        Plate {
            on: On::Front(0.0),
            at: [8.0, 3.16],
            text: "BASEBALL PERFORMANCE CENTER",
            dot: 0.036,
            mat: Mat::Trim,
            board: Plank::None,
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lawns: &[&[[15.6, -1.0], [26.0, -1.0], [26.0, 12.6], [15.6, 14.6]]],
        paved: &[
            (Mat::Concrete, &[[-21.3, 1.0], [-15.3, 1.0], [-15.3, 7.6], [-21.3, 7.6]]),
            (Mat::Concrete, &[[1.6, -2.4], [13.0, -2.4], [13.0, 0.0], [1.6, 0.0]]),
        ],
        coolers: &[
            [-19.6, 2.4],
            [-19.6, 4.3],
            [-19.6, 6.2],
            [-17.2, 2.4],
            [-17.2, 4.3],
            [-17.2, 6.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cantrell_center",
    storeys: &[[LOW, -0.7], [0.0, 3.3]],
    trim: C(0x2f3438),
    rooms: &[
        Section {
            level: 0,
            plan: [-9.4, 10.6, 15.3, 15.5],
        }, // pitching lanes, under the deck
        Section {
            level: 0,
            plan: [-3.6, 0.0, 15.3, 10.6],
        }, // batting cages
        Section {
            level: 0,
            plan: [-9.4, 0.0, -3.6, 10.6],
        }, // stairs
        Section {
            level: 0,
            plan: [-15.3, 0.0, -9.4, 16.0],
        }, // strength
        Section {
            level: 1,
            plan: [-9.4, 8.0, 15.3, 10.6],
        }, // hall along the deck
        Section {
            level: 1,
            plan: [-9.4, 0.0, -3.6, 8.0],
        }, // stairs
        Section {
            level: 1,
            plan: [-3.6, 0.0, 1.2, 4.0],
        }, // office
        Section {
            level: 1,
            plan: [-3.6, 4.0, 1.2, 8.0],
        }, // coaches' lockers
        Section {
            level: 1,
            plan: [1.2, 0.0, 5.7, 8.0],
        }, // way in from the street
        Section {
            level: 1,
            plan: [5.7, 0.0, 15.3, 8.0],
        }, // team meetings
        Section {
            level: 1,
            plan: [-15.3, 0.0, -9.4, 5.4],
        }, // office
        Section {
            level: 1,
            plan: [-15.3, 5.4, -9.4, 16.0],
        }, // recruiting lounge
    ],
};

pub fn spot(u: f32, v: f32) -> Vec2 {
    HOME.site().at(u, v)
}

/// The lanes for batting: from and to of each across the hall.
const LANES: [[f32; 2]; 3] = [[-1.6, 3.4], [3.9, 8.9], [9.4, 14.4]];

pub fn build(m: &mut Model) {
    let (up, low) = (HOME.floor, HOME.floor + LOW);
    let band = |u: [f32; 2], v: f32, thick: f32| Model::band(spot(u[0], v), spot(u[1], v), thick);
    let site = HOME.site();
    // The deck, with an iron rail.
    m.floor(
        site.plan([-9.42, 10.58, 15.33, 15.54]),
        up - 0.03,
        0.26,
        Mat::Concrete,
        Mat::PaintGrey,
    );
    for [a, b] in RAIL {
        m.edge(spot(a[0], a[1]), spot(b[0], b[1]), 0.1, up - 0.3, up + 1.1);
    }
    // Chairs of the team meeting room, in rows to the screen.
    for (i, v) in [2.0, 3.0, 4.0, 5.0].into_iter().enumerate() {
        for u in [8.0, 9.6, 11.2, 12.8] {
            if i == 3 && u < 8.5 {
                continue;
            }
            m.solid(
                Mat::Charcoal,
                Model::band(spot(u - 0.21, v), spot(u + 0.21, v), 0.44),
                up + 0.4,
                up + 0.46,
            );

            m.show(
                Mat::Charcoal,
                Model::band(spot(u - 0.21, v), spot(u - 0.17, v), 0.42),
                up + 0.46,
                up + 0.86,
            );
            m.show(
                Mat::Steel,
                Model::band(spot(u - 0.15, v), spot(u + 0.15, v), 0.05),
                up,
                up + 0.4,
            );
            m.edge(spot(u - 0.21, v), spot(u + 0.21, v), 0.44, up, up + 0.86);
        }
    }
    // Two mounds and their plates in the lanes under the deck, and the plates in the cages.
    for v in [12.0, 14.0] {
        m.show(Mat::Coral, band([13.0, 14.4], v, 1.2), low - 0.05, low + 0.12);
        m.edge(spot(13.0, v), spot(14.4, v), 1.2, low - 0.4, low + 0.1);
        m.show(Mat::Trim, band([13.6, 13.7], v, 0.6), low + 0.1, low + 0.14);
        m.show(Mat::Trim, band([-4.6, -4.2], v, 0.42), low - 0.02, low + 0.02);
    }
    for [u0, u1] in LANES {
        let middle = (u0 + u1) / 2.0;
        m.show(
            Mat::Trim,
            band([middle - 0.2, middle + 0.2], 2.0, 0.42),
            low - 0.02,
            low + 0.02,
        );
        m.show(
            Mat::Coral,
            band([middle - 1.5, middle + 1.5], 2.0, 2.6),
            low - 0.03,
            low + 0.008,
        );
        // A screen for the pitcher.
        m.solid(
            Mat::Charcoal,
            band([middle - 0.9, middle + 0.9], 8.6, 0.06),
            low + 0.02,
            low + 0.1,
        );
        m.edge(spot(middle - 0.9, 8.6), spot(middle + 0.9, 8.6), 0.1, low, low + 2.1);
    }
    // Racks for weights: posts, a bar with its plates, and a bench.
    for v in [3.4, 6.6, 12.4] {
        let u = -13.2;
        for du in [-0.6, 0.6] {
            m.solid(
                Mat::Charcoal,
                band([u + du - 0.05, u + du + 0.05], v, 0.1),
                low,
                low + 2.2,
            );
            m.show(
                Mat::Charcoal,
                band([u + du - 0.03, u + du + 0.03], v + 0.5, 1.1),
                low + 0.01,
                low + 0.07,
            );

            m.solid(
                Mat::Charcoal,
                band([u + du * 1.5 - 0.06, u + du * 1.5 + 0.06], v, 0.42),
                low + 0.9,
                low + 1.32,
            );
        }
        m.edge(spot(u - 1.05, v), spot(u + 1.05, v), 0.1, low + 0.9, low + 1.3);
        m.show(
            Mat::Steel,
            band([u - 1.05, u + 1.05], v, 0.035),
            low + 1.09,
            low + 1.125,
        );
        m.show(
            Mat::Charcoal,
            band([u - 0.55, u + 0.55], v, 0.08),
            low + 2.1,
            low + 2.18,
        );
        m.solid(Mat::Charcoal, band([u - 0.15, u + 0.15], v + 0.8, 1.1), low, low + 0.44);
    }
}

/// The rail of the deck.
const RAIL: [[[f32; 2]; 2]; 2] = [[[-9.3, 15.4], [15.2, 15.4]], [[15.2, 15.4], [15.2, 10.7]]];

pub fn draw(s: &mut Scene) {
    let site = HOME.site();
    let (up, low) = (HOME.floor, HOME.floor + LOW);
    let p = |u: f32, y: f32, v: f32| {
        let p = spot(u, v);
        Vec3::new(p.x, y, p.y)
    };
    for [a, b] in RAIL {
        wings::iron(s, spot(a[0], a[1]), spot(b[0], b[1]), [up, up + 1.05]);
    }
    // Pale caps up the gables, and the steps at their feet.
    for u in [-15.3_f32, 15.3] {
        let out = u + u.signum() * 0.02;
        for (a, b) in [([-0.1, 3.95], [5.3, 6.95]), ([10.7, 3.95], [5.3, 6.95])] {
            beam(s, STONE, p(out, up + a[1], a[0]), p(out, up + b[1], b[0]), 0.16, 0.44);
        }
        for v in [0.25, 10.35] {
            if u > 0.0 || v < 5.0 {
                site.cuboid(
                    s,
                    BRICK,
                    [out - 0.2, out + 0.2],
                    [up + 3.72, up + 4.35],
                    [v - 0.32, v + 0.32],
                );
                site.cuboid(
                    s,
                    STONE,
                    [out - 0.26, out + 0.26],
                    [up + 4.35, up + 4.47],
                    [v - 0.38, v + 0.38],
                );
            }
        }
    }
    for (a, b) in [([-15.4, 3.85], [-12.35, 6.1]), ([-9.3, 3.85], [-12.35, 6.1])] {
        beam(
            s,
            STONE,
            p(a[0], up + a[1], 16.02),
            p(b[0], up + b[1], 16.02),
            0.16,
            0.44,
        );
    }
    // Nets round the lanes: thin lines from the ceiling.
    let net = C(0x2a2e31);
    for u in [LANES[0][0], LANES[0][1] + 0.25, LANES[1][1] + 0.25, LANES[2][1]] {
        for y in [2.3, 2.7, 3.1] {
            beam(s, net, p(u, low + y, 0.4), p(u, low + y, 10.2), 0.015, 0.015);
        }
        for i in 0..=24 {
            let v = 0.4 + 9.8 * i as f32 / 24.0;
            beam(s, net, p(u, low + 2.3, v), p(u, low + 3.36, v), 0.012, 0.012);
        }
    }
    for [u0, u1] in LANES {
        let middle = (u0 + u1) / 2.0;
        for du in [-0.9, 0.9] {
            beam(
                s,
                net,
                p(middle + du, low + 0.05, 8.6),
                p(middle + du, low + 2.1, 8.6),
                0.05,
                0.05,
            );
        }
        for i in 0..=7 {
            let y = low + 0.1 + 2.0 * i as f32 / 7.0;
            beam(s, net, p(middle - 0.9, y, 8.6), p(middle + 0.9, y, 8.6), 0.02, 0.02);
        }
    }
    // A stripe of orange along the cages.
    site.cuboid(s, TEAM_WHITE, [-3.4, 15.1], [low + 2.6, low + 2.85], [0.17, 0.18]);
}

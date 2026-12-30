//! The front building on the corner of Adams Street: a passage from the street to the seats with the ticket office beside it, and
//! upstairs a hall with a row of five rooms over the field between two open ones. `u` runs to the west along the street front, and
//! `v` in towards the field.

use super::*;

const BRICK: Ink = C(0x8c4a3a);
const STONE: Ink = C(0xcfc6b2);

/// The upper floor.
const UP: f32 = 3.65;

pub static HOME: Home = Home {
    at: [-1335.466, 2182.319, TURN + 180.0],
    floor: LEVEL + 0.02,
    coat: Coat {
        wall: BRICK,
        boards: None,
        base: BRICK,
        trim: STONE,
        shutter: C(0x2a2d30),
        roof: C(0x4e565e),
        door: C(0x3a3f43),
    },
    parts: &[
        Part::new([-6.5, 0.8, 6.5, 4.3], 6.6, 0.0, Crown::Flat(1.0)),
        Part::new([-10.0, 4.3, 10.0, 9.9], 7.2, 0.15, Crown::Wide(8.8)),
        Part::new([-2.6, 0.0, 2.6, 4.3], 7.3, 0.02, Crown::Deep(8.7)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Open, &[0.0], 1.35, [0.0, 2.85]),
                hole(Kind::Open, &[0.0], 1.35, [UP, 6.05]),
                hole(Kind::Louvre, &[0.0], 0.2, [7.25, 8.0]),
            ],
        ),
        (
            On::Front(0.8),
            &[
                hole(Kind::Fixed([2, 1]), &[-4.5], 0.75, [1.0, 2.05]),
                sash(&[-4.5, 4.5], 0.36, [4.5, 5.9]),
            ],
        ),
        (On::Front(4.3), &[hole(Kind::Open, &[-8.25, 8.25], 1.4, [UP, 6.2])]),
        (
            On::Back(9.9),
            &[
                hole(Kind::Open, &[0.0], 1.5, [0.0, 2.7]),
                hole(Kind::Open, &[-8.15, 8.15], 1.5, [UP, 6.2]),
                hole(
                    Kind::Fixed([1, 1]),
                    &[-5.67, -4.41, -3.15, -1.89, -0.63, 0.63, 1.89, 3.15, 4.41, 5.67],
                    0.53,
                    [4.6, 6.0],
                ),
            ],
        ),
    ],
    // The piers of brick at both ends, which go up over the roof.
    lumps: &[
        ([-10.45, 4.1, -10.0, 10.1], -0.5, 8.0, BRICK),
        ([10.0, 4.1, 10.45, 10.1], -0.5, 8.0, BRICK),
        ([-10.51, 4.04, -9.94, 10.16], 8.0, 8.12, STONE),
        ([9.94, 4.04, 10.51, 10.16], 8.0, 8.12, STONE),
        ([-10.45, 5.8, -10.0, 8.4], 8.12, 9.0, BRICK),
        ([10.0, 5.8, 10.45, 8.4], 8.12, 9.0, BRICK),
        ([-10.51, 5.74, -9.94, 8.46], 9.0, 9.12, STONE),
        ([9.94, 5.74, 10.51, 8.46], 9.0, 9.12, STONE),
    ],
    skins: &[
        Skin(On::Front(0.8), [-6.5, -2.6], [3.3, 3.6], 0.05, STONE),
        Skin(On::Front(0.8), [2.6, 6.5], [3.3, 3.6], 0.05, STONE),
        Skin(On::Front(0.8), [-6.5, -2.6], [6.5, 6.75], 0.05, STONE),
        Skin(On::Front(0.8), [2.6, 6.5], [6.5, 6.75], 0.05, STONE),
        Skin(On::Front(0.0), [-1.75, -1.4], [0.0, 6.1], 0.06, STONE),
        Skin(On::Front(0.0), [1.4, 1.75], [0.0, 6.1], 0.06, STONE),
        Skin(On::Front(0.0), [-1.75, 1.75], [6.1, 6.4], 0.06, STONE),
        // The white box with the windows over the seats.
        Skin(On::Back(9.9), [-6.35, 6.35], [2.75, 6.45], 0.09, C(0xdcddd8)),
    ],
    signs: &[
        Plate {
            on: On::Front(0.0),
            at: [0.0, 6.85],
            text: "ORTHOGEORGIA PARK",
            dot: 0.042,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(0.0),
            at: [0.0, 3.2],
            text: "M. DIANE OWENS PLAZA",
            dot: 0.024,
            mat: Mat::Charcoal,
            board: Plank::Flat(1.7, 0.5, C(0xe6e2d6)),
        },
        Plate {
            on: On::Front(0.8),
            at: [-4.5, 2.5],
            text: "TICKET OFFICE",
            dot: 0.022,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
    ],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orthogeorgia_park",
    storeys: &[[0.0, 3.2], [UP, 6.35]],
    trim: C(0x8b9092),
    rooms: &[
        Section {
            level: 0,
            plan: [-2.6, 0.0, 2.6, 9.9],
        }, // passage
        Section {
            level: 0,
            plan: [-6.5, 0.8, -2.6, 4.3],
        }, // tickets
        Section {
            level: 0,
            plan: [2.6, 0.8, 6.5, 4.3],
        }, // store
        Section {
            level: 0,
            plan: [-10.0, 4.3, -2.6, 9.9],
        }, // store
        Section {
            level: 0,
            plan: [2.6, 4.3, 10.0, 7.4],
        }, // stairs
        Section {
            level: 0,
            plan: [2.6, 7.4, 10.0, 9.9],
        }, // store
        Section {
            level: 1,
            plan: [-2.6, 0.0, 2.6, 4.3],
        }, // hall over the street
        Section {
            level: 1,
            plan: [-6.5, 0.8, -2.6, 4.3],
        }, // restroom
        Section {
            level: 1,
            plan: [2.6, 0.8, 6.5, 4.3],
        }, // pantry
        Section {
            level: 1,
            plan: [-10.0, 4.3, 10.0, 7.0],
        }, // hall
        Section {
            level: 1,
            plan: [-10.0, 7.0, -6.3, 9.9],
        }, // open suites
        Section {
            level: 1,
            plan: [6.3, 7.0, 10.0, 9.9],
        },
        Section {
            level: 1,
            plan: [-6.3, 7.0, -3.78, 9.9],
        }, // suites, with the press room in the middle
        Section {
            level: 1,
            plan: [-3.78, 7.0, -1.26, 9.9],
        },
        Section {
            level: 1,
            plan: [-1.26, 7.0, 1.26, 9.9],
        },
        Section {
            level: 1,
            plan: [1.26, 7.0, 3.78, 9.9],
        },
        Section {
            level: 1,
            plan: [3.78, 7.0, 6.3, 9.9],
        },
    ],
};

fn spot(u: f32, v: f32) -> Vec2 {
    HOME.site().at(u, v)
}

/// The counter of the press room with its chairs, and the high tables and seats of the open suites.
pub fn build(m: &mut Model) {
    let up = HOME.floor + UP;
    for u in [-1.5, 1.5] {
        m.edge(spot(u, 0.25), spot(u, 1.55), 0.08, HOME.floor, HOME.floor + 2.3);
    }
    let band = |u: [f32; 2], v: f32, thick: f32| Model::band(spot(u[0], v), spot(u[1], v), thick);
    m.solid(Mat::Charcoal, band([-1.18, 1.18], 9.48, 0.5), up + 0.72, up + 0.78);
    m.edge(spot(-1.18, 9.48), spot(1.18, 9.48), 0.5, up, up + 0.75);
    for u in [-0.75, 0.05, 0.85] {
        chair(m, u, 8.85, up, [Mat::Charcoal, Mat::Charcoal], 0.46);
    }
    for u0 in [-9.55, 6.75] {
        m.solid(Mat::Steel, band([u0, u0 + 2.8], 9.3, 0.4), up + 1.0, up + 1.05);
        m.edge(spot(u0, 9.3), spot(u0 + 2.8, 9.3), 0.4, up, up + 1.0);
        for du in [0.1, 2.7] {
            m.show(
                Mat::Steel,
                band([u0 + du - 0.04, u0 + du + 0.04], 9.3, 0.08),
                up,
                up + 1.0,
            );
        }
        for i in 0..4 {
            chair(
                m,
                u0 + 0.4 + i as f32 * 0.66,
                8.74,
                up,
                [Mat::Orange, Mat::Charcoal],
                0.62,
            );
        }
    }
}

/// A chair that looks to the field.
fn chair(m: &mut Model, u: f32, v: f32, y: f32, [seat, leg]: [Mat; 2], high: f32) {
    let band = |v: f32, half: f32, thick: f32| Model::band(spot(u - half, v), spot(u + half, v), thick);
    m.solid(seat, band(v, 0.22, 0.42), y + high - 0.06, y + high);
    m.show(seat, band(v - 0.2, 0.22, 0.05), y + high + 0.08, y + high + 0.45);
    m.show(leg, band(v, 0.05, 0.1), y, y + high - 0.06);
    m.edge(spot(u - 0.22, v), spot(u + 0.22, v), 0.44, y, y + high + 0.45);
}

pub fn draw(s: &mut Scene) {
    let (site, floor) = (HOME.site(), HOME.floor);
    let y = |a: f32, b: f32| [floor + a, floor + b];
    // The roof over the last row, on brackets.
    site.cuboid(s, C(0x4e565e), [-10.3, 10.3], y(6.42, 6.54), [10.12, 11.35]);
    site.cuboid(s, M(Mat::Charcoal), [-10.4, 10.4], y(6.36, 6.6), [11.35, 11.42]);
    // The board below the windows: words between stripes that slope.
    let on = |u: f32, h: f32, by: f32| {
        let p = spot(u, 9.9 + by);
        Vec3::new(p.x, floor + h, p.y)
    };
    let right = way(U);
    sheet3(
        s,
        C(0x23272b),
        &[
            on(-6.1, 4.35, 0.115),
            on(6.1, 4.35, 0.115),
            on(5.0, 2.95, 0.115),
            on(-5.0, 2.95, 0.115),
        ],
        on(0.0, 3.6, 50.0),
    );
    for (i, paint) in [C(0xd9662c), C(0xf2f0ea), C(0xd9662c)].into_iter().enumerate() {
        let c = 0.25 + i as f32 * 0.3;
        for side in [-1.0, 1.0] {
            sheet3(
                s,
                paint,
                &[
                    on(side * (6.05 - c), 4.32, 0.125),
                    on(side * (6.05 - c - 0.2), 4.32, 0.125),
                    on(side * (4.98 - c - 0.2), 2.98, 0.125),
                    on(side * (4.98 - c), 2.98, 0.125),
                ],
                on(0.0, 3.6, 50.0),
            );
        }
    }
    words(s, C(0xf2f0ea), "MERCER", on(2.55, 3.65, 0.12), right, Vec3::Y, 0.085);
    words(s, C(0xf2f0ea), "BEARS", on(-2.3, 3.65, 0.12), right, Vec3::Y, 0.085);
    words(s, C(0xd9662c), "MU", on(0.1, 3.65, 0.12), right, Vec3::Y, 0.12);
    // A stripe of orange along the hall.
    site.cuboid(s, C(0xd9662c), [-6.3, 6.3], y(UP + 2.2, UP + 2.4), [6.926, 6.934]);
    // Lamps over the name, strips of light beside the way in, and the leaves of the gate, which stand open.
    for i in 0..5 {
        let u = -2.0 + i as f32;
        let p = |v: f32, h: f32| {
            let p = spot(u, v);
            Vec3::new(p.x, floor + h, p.y)
        };
        beam(s, M(Mat::Charcoal), p(0.0, 7.2), p(-0.3, 7.28), 0.04, 0.04);
        beam(s, C(0x2b2f32), p(-0.34, 7.3), p(-0.26, 7.14), 0.14, 0.14);
    }
    for u in [-2.1, 2.1] {
        site.cuboid(s, M(Mat::LitGlass), [u - 0.07, u + 0.07], y(2.0, 3.0), [-0.1, -0.02]);
    }
    for u in [-1.5, 1.5] {
        wings::iron(s, spot(u, 0.25), spot(u, 1.55), [floor + 0.05, floor + 2.3]);
    }
}

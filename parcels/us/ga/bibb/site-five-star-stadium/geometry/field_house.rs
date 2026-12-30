//! The Homer and Ruth Drake Field House. The slope puts its main floor level with the street, and the floor below it level with the
//! field. Its frame looks to the street: `u` runs across the field, and `v` from the front towards the field.

use super::*;

const BRICK: Ink = C(0x8c4a3a);
const STONE: Ink = C(0xd9cfba);
const WHITE: Ink = C(0xeceae3);
const LIME: Ink = C(0xb5bb55);
/// The lower floor and the main one, and their ceilings.
const LOW: f32 = -5.05;

const fn gable(u0: f32, v0: f32, u1: f32, v1: f32) -> Part {
    Part::new([u0, v0, u1, v1], 5.15, 0.0, Crown::Deep(8.6)).on(5.1)
}
const fn dormer(u: f32) -> Part {
    Part::new([u - 1.8, 4.3, u + 1.8, 8.6], 6.9, 0.12, Crown::Deep(8.1))
        .on(6.7)
        .ink(WHITE)
}

pub static HOME: Home = Home {
    at: [-1064.408, 2355.478, TURN - 90.0],
    floor: FIELD + 7.2,
    coat: Coat {
        wall: BRICK,
        boards: None,
        base: BRICK,
        trim: C(0xf0eee7),
        shutter: C(0x2a2d30),
        roof: C(0x4e565e),
        door: C(0xe8e6df),
    },
    parts: &[
        Part::new([-31.0, 0.0, -15.5, 30.0], 5.2, 0.0, Crown::Flat(0.5)),
        Part::new([15.5, 0.0, 30.4, 30.0], 5.2, 0.0, Crown::Flat(0.5)),
        Part::new([-15.5, 0.7, 15.5, 26.0], 5.2, 0.0, Crown::Flat(0.0)),
        Part::new(
            [-27.4, 1.3, 26.8, 26.2],
            5.3,
            0.1,
            Crown::Deck([-21.0, 13.9, 20.4, 14.1], 11.1),
        )
        .on(5.22),
        gable(-26.6, 19.0, -16.4, 30.1),
        gable(17.9, 19.0, 28.1, 30.1),
        gable(-26.6, -0.1, -16.4, 10.0),
        gable(17.9, -0.1, 28.1, 10.0),
        dormer(-7.0),
        dormer(0.0),
        dormer(7.0),
    ],
    walls: &[
        // To the street.
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([5, 2]), &[-21.5, 23.0], 2.2, [0.5, 3.2]),
                sash(&[-29.0, -17.0, 17.1, 28.8], 0.5, [0.6, 2.9]).panes([2, 2]),
            ],
        ),
        (
            On::Front(0.7),
            &[
                hole(Kind::Fixed([3, 3]), &[-7.0, 0.0, 7.0], 1.6, [0.4, 3.4]),
                hole(Kind::Entrance, &[12.9], 0.5, [0.0, 2.3]),
            ],
        ),
        (On::Front(-0.1), &[hole(Kind::Louvre, &[-21.5, 23.0], 0.35, [5.6, 7.4])]),
        // To the field.
        (
            On::Back(30.0),
            &[
                hole(Kind::Fixed([5, 3]), &[-21.5, 23.0], 2.2, [-4.5, -1.2]),
                hole(Kind::Fixed([5, 3]), &[-21.5, 23.0], 2.2, [0.5, 3.9]),
                sash(&[-28.9, -17.0, 28.8], 0.5, [-4.0, -1.7]).panes([2, 2]),
                sash(&[-28.9, -17.0, 17.6, 28.8], 0.5, [0.8, 3.1]).panes([2, 2]),
                hole(Kind::Glazed, &[18.4], 0.5, [LOW, LOW + 2.25]),
            ],
        ),
        (On::Back(30.1), &[hole(Kind::Louvre, &[-21.5, 23.0], 0.35, [5.6, 7.4])]),
        (
            On::Back(26.0),
            &[
                hole(Kind::Fixed([4, 2]), &[-12.4, -6.2, 6.2, 12.4], 2.4, [-4.7, -1.4]),
                hole(Kind::Fixed([2, 2]), &[-1.55, 1.55], 0.85, [-4.7, -1.4]),
                hole(Kind::Glazed, &[0.0], 0.5, [LOW, LOW + 2.25]),
                hole(Kind::Fixed([4, 2]), &[-12.4, 0.0, 12.4], 2.4, [0.25, 3.9]),
                hole(Kind::Fixed([2, 2]), &[-7.75, -4.65, 4.65, 7.75], 0.85, [0.25, 3.9]),
                hole(Kind::Glazed, &[-6.2, 6.2], 0.5, [0.0, 2.25]),
                hole(Kind::Fixed([1, 1]), &[-6.2, 6.2], 0.5, [2.45, 3.9]),
            ],
        ),
        (
            On::Left(-31.0),
            &[
                sash(&[3.0, 15.0, 20.0, 26.0], 0.6, [0.6, 2.9]).panes([2, 2]),
                hole(Kind::Glazed, &[8.0], 0.5, [0.0, 2.25]),
            ],
        ),
        (
            On::Right(30.4),
            &[sash(&[4.0, 10.0, 16.0, 26.0], 0.6, [0.6, 2.9]).panes([2, 2])],
        ),
    ],
    porches: &[
        // The ways in at the street and at the car park.
        Porch {
            deck: [10.8, -1.4, 15.0, 0.7],
            y: [-0.03, 2.95],
            beam: 1.0,
            over: 0.15,
            roof: Crown::Flat(0.1),
            post: Post::Square(0.2),
            posts: &[[11.1, -1.1], [14.7, -1.1]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-33.4, 5.6, -31.0, 10.4],
            y: [-0.03, 2.95],
            beam: 1.0,
            over: 0.15,
            roof: Crown::Flat(0.1),
            post: Post::Square(0.2),
            posts: &[[-33.1, 5.9], [-33.1, 10.1]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    // Piers of brick under the balcony, and white ones in pairs with their beam along the street.
    lumps: &[
        ([-15.4, 28.1, -14.4, 29.0], -5.6, -0.36, BRICK),
        ([-9.8, 28.1, -8.8, 29.0], -5.6, -0.36, BRICK),
        ([-3.6, 28.1, -2.6, 29.0], -5.6, -0.36, BRICK),
        ([2.6, 28.1, 3.6, 29.0], -5.6, -0.36, BRICK),
        ([8.8, 28.1, 9.8, 29.0], -5.6, -0.36, BRICK),
        ([14.4, 28.1, 15.4, 29.0], -5.6, -0.36, BRICK),
        ([-11.1, 0.05, -10.7, 0.45], -0.5, 3.9, WHITE),
        ([-10.3, 0.05, -9.9, 0.45], -0.5, 3.9, WHITE),
        ([-4.1, 0.05, -3.7, 0.45], -0.5, 3.9, WHITE),
        ([-3.3, 0.05, -2.9, 0.45], -0.5, 3.9, WHITE),
        ([2.9, 0.05, 3.3, 0.45], -0.5, 3.9, WHITE),
        ([3.7, 0.05, 4.1, 0.45], -0.5, 3.9, WHITE),
        ([9.5, 0.05, 9.9, 0.45], -0.5, 3.9, WHITE),
        ([-15.4, 0.0, 10.6, 0.66], 3.9, 5.35, WHITE),
        // The yellow-green wall of the treatment room.
        ([-30.83, 12.7, -30.8, 29.8], LOW, -0.8, LIME),
    ],
    skins: &[
        Skin(On::Front(0.0), [-31.0, -15.5], [3.75, 4.05], 0.06, STONE),
        Skin(On::Front(0.0), [15.5, 30.4], [3.75, 4.05], 0.06, STONE),
        Skin(On::Back(30.0), [-31.0, -15.5], [-0.75, -0.4], 0.06, STONE),
        Skin(On::Back(30.0), [15.5, 30.4], [-0.75, -0.4], 0.06, STONE),
        Skin(On::Back(30.0), [-31.0, -15.5], [4.25, 4.55], 0.06, STONE),
        Skin(On::Back(30.0), [15.5, 30.4], [4.25, 4.55], 0.06, STONE),
        Skin(On::Left(-31.0), [0.0, 30.0], [3.75, 4.05], 0.06, STONE),
        Skin(On::Right(30.4), [0.0, 30.0], [3.75, 4.05], 0.06, STONE),
    ],
    signs: &[Plate {
        on: On::Back(29.0),
        at: [0.0, 4.86],
        text: "HOMER AND RUTH DRAKE FIELD HOUSE",
        dot: 0.075,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "drake_field_house",
    storeys: &[[LOW, -0.75], [0.0, 4.3]],
    trim: C(0xe8e6df),
    rooms: &[
        Section {
            level: 0,
            plan: [-31.0, 12.5, -15.5, 30.0],
        }, // treatment room
        Section {
            level: 0,
            plan: [-31.0, 0.0, -15.5, 12.5],
        }, // equipment
        Section {
            level: 0,
            plan: [-15.5, 0.7, 15.5, 12.5],
        }, // locker room
        Section {
            level: 0,
            plan: [-15.5, 12.5, 15.5, 15.0],
        }, // hall
        Section {
            level: 0,
            plan: [-15.5, 15.0, -4.0, 26.0],
        }, // shop
        Section {
            level: 0,
            plan: [-4.0, 15.0, 4.0, 26.0],
        }, // way in from the field
        Section {
            level: 0,
            plan: [4.0, 15.0, 15.5, 26.0],
        }, // team meetings
        Section {
            level: 0,
            plan: [15.5, 12.5, 19.5, 30.0],
        }, // stairs
        Section {
            level: 0,
            plan: [19.5, 12.5, 30.4, 30.0],
        }, // second locker room
        Section {
            level: 0,
            plan: [15.5, 0.0, 30.4, 12.5],
        }, // weight room
        Section {
            level: 1,
            plan: [7.5, 0.7, 15.5, 12.5],
        }, // lobby
        Section {
            level: 1,
            plan: [-15.5, 0.7, -4.0, 10.5],
        }, // office
        Section {
            level: 1,
            plan: [-4.0, 0.7, 7.5, 10.5],
        }, // office
        Section {
            level: 1,
            plan: [-15.5, 10.5, 7.5, 12.5],
        }, // hall
        Section {
            level: 1,
            plan: [-15.5, 12.5, 15.5, 26.0],
        }, // team meeting room with the balcony
        Section {
            level: 1,
            plan: [-31.0, 0.0, -15.5, 12.5],
        }, // coaches
        Section {
            level: 1,
            plan: [-31.0, 12.5, -15.5, 30.0],
        }, // meeting room
        Section {
            level: 1,
            plan: [15.5, 12.5, 19.5, 30.0],
        }, // stairs
        Section {
            level: 1,
            plan: [19.5, 12.5, 30.4, 30.0],
        }, // meeting room
        Section {
            level: 1,
            plan: [15.5, 0.0, 30.4, 12.5],
        }, // office
    ],
};

/// A place in the frame of the field house.
pub fn spot(u: f32, v: f32) -> Vec2 {
    at(102.0 - v, u)
}

/// What the photos show that no list of furniture has: bikes and the frame of a weight machine, the M, and the chairs on the balcony.
/// The balcony over the field, on columns and piers. It hangs over the walk by the field, so its heights are from the lower floor.
pub static BALCONY: Home = Home {
    at: HOME.at,
    floor: FIELD + 7.2 + LOW,
    coat: HOME.coat,
    porches: &[Porch {
        deck: [-15.4, 26.0, 15.4, 29.0],
        y: [4.99, 9.5],
        beam: 0.75,
        over: 0.0,
        roof: Crown::Flat(0.5),
        post: Post::Doric(0.27),
        posts: &[
            [-14.9, 28.55],
            [-9.75, 28.55],
            [-8.85, 28.55],
            [-3.55, 28.55],
            [-2.65, 28.55],
            [2.65, 28.55],
            [3.55, 28.55],
            [8.85, 28.55],
            [9.75, 28.55],
            [14.9, 28.55],
        ],
        rails: &[&[[-15.35, 28.9], [15.35, 28.9]]],
        floor: Mat::PaintGrey,
        ..Porch::EMPTY
    }],
    ..Home::EMPTY
};

pub fn build(m: &mut Model) {
    for u in chairs() {
        m.edge(
            spot(u - 0.24, 28.18),
            spot(u + 0.24, 28.18),
            0.42,
            FIELD + 7.14,
            FIELD + 8.0,
        );
    }
    for v in [17.0, 18.4, 19.8] {
        let p = |u: f32, dv: f32| spot(u, v + dv);
        let low = FIELD + 7.2 + LOW;
        m.solid(
            Mat::Charcoal,
            Model::band(p(-29.4, 0.0), p(-28.0, 0.0), 0.16),
            low,
            low + 0.35,
        );
        m.edge(p(-29.45, 0.0), p(-28.0, 0.0), 0.45, low, low + 1.2);
        m.show(
            Mat::Steel,
            Model::band(p(-29.2, 0.0), p(-29.1, 0.0), 0.08),
            low + 0.35,
            low + 1.15,
        );
        m.show(
            Mat::Charcoal,
            Model::band(p(-29.3, 0.0), p(-29.0, 0.0), 0.45),
            low + 1.12,
            low + 1.18,
        );
        m.show(
            Mat::Steel,
            Model::band(p(-28.4, 0.0), p(-28.3, 0.0), 0.08),
            low + 0.35,
            low + 0.85,
        );
        m.show(
            Mat::Charcoal,
            Model::band(p(-28.5, 0.0), p(-28.2, 0.0), 0.24),
            low + 0.85,
            low + 0.93,
        );
    }
    let low = FIELD + 7.2 + LOW;
    for (u, v) in [(-22.4, 16.2), (-21.0, 16.2), (-22.4, 17.4), (-21.0, 17.4)] {
        m.solid(
            Mat::Orange,
            Model::band(spot(u - 0.05, v), spot(u + 0.05, v), 0.1),
            low,
            low + 2.0,
        );
    }
    for v in [16.2, 17.4] {
        m.show(
            Mat::Orange,
            Model::band(spot(-22.45, v), spot(-20.95, v), 0.1),
            low + 2.0,
            low + 2.1,
        );
    }
    m.solid(
        Mat::Charcoal,
        Model::band(spot(-22.3, 16.8), spot(-21.9, 16.8), 0.5),
        low,
        low + 1.2,
    );
    // Racks for weights in the weight room, each with its bar, a bench and two stacks of plates.
    for (u, v) in [
        (19.0, 4.6),
        (22.6, 4.6),
        (26.2, 4.6),
        (19.0, 9.0),
        (22.6, 9.0),
        (26.2, 9.0),
    ] {
        for du in [-0.6, 0.6] {
            m.solid(
                Mat::Charcoal,
                Model::band(spot(u + du - 0.05, v), spot(u + du + 0.05, v), 0.1),
                low,
                low + 2.2,
            );
            m.show(
                Mat::Charcoal,
                Model::band(spot(u + du - 0.03, v + 0.5), spot(u + du + 0.03, v + 0.5), 1.1),
                low + 0.01,
                low + 0.07,
            );
            m.solid(
                Mat::Orange,
                Model::band(spot(u + du * 1.5 - 0.06, v), spot(u + du * 1.5 + 0.06, v), 0.42),
                low + 0.9,
                low + 1.32,
            );
        }
        m.edge(spot(u - 1.05, v), spot(u + 1.05, v), 0.1, low + 0.9, low + 1.3);
        m.show(
            Mat::Steel,
            Model::band(spot(u - 1.05, v), spot(u + 1.05, v), 0.035),
            low + 1.09,
            low + 1.125,
        );
        m.show(
            Mat::Charcoal,
            Model::band(spot(u - 0.55, v), spot(u + 0.55, v), 0.08),
            low + 2.1,
            low + 2.18,
        );
        m.solid(
            Mat::Charcoal,
            Model::band(spot(u - 0.15, v + 0.8), spot(u + 0.15, v + 0.8), 1.1),
            low,
            low + 0.44,
        );
    }
}

/// Where the chairs of the balcony are, with room at the columns.
fn chairs() -> impl Iterator<Item = f32> {
    (0..22)
        .map(|i| -13.6 + i as f32 * 1.29)
        .filter(|u| [-9.3_f32, -3.1, 3.1, 9.3].iter().all(|c| (c - u).abs() >= 0.95))
}

pub fn draw(s: &mut Scene) {
    let main = FIELD + 7.2;
    // The chairs along the rail of the balcony.
    for u in chairs() {
        let p = |v: f32, y: f32| {
            let p = spot(u, v);
            Vec3::new(p.x, main - 0.06 + y, p.y)
        };
        block(s, C(0x25282a), p(28.2, 0.44), way(ACROSS), Vec3::new(0.46, 0.05, 0.42));
        block(s, C(0x25282a), p(27.97, 0.7), way(ACROSS), Vec3::new(0.44, 0.36, 0.04));
        for du in [-0.2, 0.2] {
            let q = |v: f32, y: f32| p(v, y) + way(ACROSS) * du;
            beam(s, M(Mat::Steel), q(28.38, 0.0), q(28.2, 0.42), 0.025, 0.025);
            beam(s, M(Mat::Steel), q(27.98, 0.0), q(28.2, 0.42), 0.025, 0.025);
        }
    }
    s.artwork(|s| {
        // The orange M on the white wall of the treatment room, with a dark bear's head of plain shapes.
        let y = main + LOW + 2.2;
        let on = |v: f32, y: f32, out: f32| {
            let p = spot(-15.6 - out, v);
            Vec3::new(p.x, y, p.y)
        };
        for (c, wide, high, out) in [(C(0xf2f0ea), 0.8, 2.0, 0.0), (C(0xd9662c), 0.66, 1.86, 0.012)] {
            for v in [23.0, 25.4] {
                block(s, c, on(v, y, out), way(ALONG), Vec3::new(wide, high, 0.02));
            }
            beam(
                s,
                c,
                on(23.2, y + high * 0.4, out),
                on(24.2, y - high * 0.36, out),
                wide * 0.6,
                0.02,
            );
            beam(
                s,
                c,
                on(25.2, y + high * 0.4, out),
                on(24.2, y - high * 0.36, out),
                wide * 0.6,
                0.02,
            );
        }
        for (v, dy, wide, high, c, out) in [
            (24.2, 0.05, 1.1, 0.95, 0x23272b, 0.03),
            (23.75, 0.55, 0.36, 0.32, 0x23272b, 0.03),
            (24.65, 0.55, 0.36, 0.32, 0x23272b, 0.03),
            (24.2, -0.18, 0.5, 0.36, 0xf2f0ea, 0.045),
            (24.0, 0.2, 0.14, 0.1, 0xf2f0ea, 0.045),
            (24.4, 0.2, 0.14, 0.1, 0xf2f0ea, 0.045),
            (24.2, -0.08, 0.2, 0.12, 0x23272b, 0.06),
        ] {
            block(s, C(c), on(v, y + dy, out), way(ALONG), Vec3::new(wide, high, 0.02));
        }
    });
}

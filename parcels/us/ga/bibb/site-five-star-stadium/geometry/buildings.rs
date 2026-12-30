//! The press box and the two concession stands behind the low stand, and the brick hall at the end of the main one. Nothing is known
//! of their insides, so they stay closed.

use super::*;

const BRICK: Ink = C(0x8c4a3a);
const STONE: Ink = C(0xd9cfba);
const COAT: Coat = Coat {
    wall: BRICK,
    boards: None,
    base: BRICK,
    trim: C(0xe9e6de),
    shutter: C(0x2a2d30),
    roof: C(0x59626a),
    door: C(0x3a3f43),
};

/// Two storeys, with a gable in the middle. Its front looks over the low stand onto the field.
pub static PRESS: Home = Home {
    at: [-1076.273, 2239.235, TURN],
    floor: FIELD + LEVEL + 0.03,
    coat: COAT,
    parts: &[
        Part::new([-12.3, 0.0, 11.4, 8.4], 8.2, 0.0, Crown::Flat(1.0)),
        Part::new([-5.0, -0.25, 4.2, 8.65], 8.6, 0.25, Crown::Deep(12.1)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([3, 2]), &[-10.4, -7.0, 6.2, 9.4], 1.45, [4.95, 7.1]),
                hole(Kind::Door, &[-8.7, 7.8], 0.5, [0.0, 2.2]),
                sash(&[-11.2, -6.4, 5.4, 10.2], 0.5, [1.0, 2.5]),
            ],
        ),
        (
            On::Front(-0.25),
            &[
                hole(Kind::Fixed([3, 2]), &[-3.3, -0.4, 2.5], 1.35, [4.95, 7.1]),
                hole(Kind::Garage, &[-2.7, 1.9], 1.4, [1.0, 2.7]),
                hole(Kind::Louvre, &[-0.4], 0.35, [9.7, 10.9]),
            ],
        ),
        (
            On::Back(8.65),
            &[
                hole(Kind::Fixed([5, 3]), &[-0.4], 2.4, [3.9, 7.4]),
                hole(Kind::Fixed([5, 2]), &[-0.4], 2.4, [0.4, 2.9]),
                hole(Kind::Louvre, &[-0.4], 0.3, [9.4, 10.9]),
            ],
        ),
        (
            On::Back(8.4),
            &[
                sash(&[-8.6, 7.8], 0.5, [4.9, 6.6]),
                hole(Kind::Door, &[-8.6], 0.5, [0.0, 2.2]),
            ],
        ),
        (On::Right(11.4), &[hole(Kind::Door, &[5.4], 0.5, [4.1, 6.3])]),
        (On::Left(-12.3), &[sash(&[2.6, 5.8], 0.55, [4.9, 6.6])]),
    ],
    skins: &[
        Skin(On::Front(0.0), [-12.3, 11.4], [3.5, 3.85], 0.06, STONE),
        Skin(On::Front(0.0), [-12.3, 11.4], [7.5, 8.1], 0.05, C(0x33383d)),
        Skin(On::Front(-0.25), [-5.0, 4.2], [3.5, 3.85], 0.06, STONE),
        Skin(On::Back(8.4), [-12.3, 11.4], [3.5, 3.75], 0.06, STONE),
        Skin(On::Right(11.4), [0.0, 8.4], [3.5, 3.75], 0.06, STONE),
        Skin(On::Left(-12.3), [0.0, 8.4], [3.5, 3.75], 0.06, STONE),
    ],
    signs: &[Plate {
        on: On::Front(-0.25),
        at: [-0.4, 8.0],
        text: "FIVE STAR STADIUM",
        dot: 0.075,
        mat: Mat::Trim,
        board: Plank::Flat(4.3, 0.75, C(0x2a2d30)),
    }],
    // The flight up to the press, along the end.
    porches: &[Porch {
        deck: [11.4, 4.2, 13.4, 6.6],
        y: [4.08, 6.6],
        beam: 0.12,
        over: 0.0,
        roof: Crown::Bare,
        post: Post::Square(0.07),
        posts: &[],
        rails: &[&[[11.45, 6.55], [13.35, 6.55], [13.35, 4.2]]],
        floor: Mat::PaintGrey,
        ..Porch::EMPTY
    }],
    units: &[
        ([-9.5, 2.4], 8.2),
        ([-8.0, 5.6], 8.2),
        ([7.4, 3.2], 8.2),
        ([9.0, 6.0], 8.2),
    ],
    ..Home::EMPTY
};

const STAND: Home = Home {
    floor: FIELD + LEVEL + 0.03,
    coat: COAT,
    parts: &[
        Part::new(
            [-5.3, 0.0, 5.3, 7.9],
            4.05,
            0.55,
            Crown::Deck([-1.4, 3.9, 1.4, 4.0], 7.4),
        ),
        Part::new([-1.4, 0.6, 1.4, 3.0], 5.3, 0.2, Crown::Deep(6.5)).on(4.6),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[hole(Kind::Garage, &[-3.2, 0.0, 3.2], 1.25, [1.05, 2.7])],
        ),
        (On::Front(0.6), &[hole(Kind::Louvre, &[0.0], 0.45, [5.25, 5.7])]),
        (
            On::Back(7.9),
            &[
                hole(Kind::Door, &[-3.4], 0.5, [0.0, 2.2]),
                hole(Kind::Garage, &[0.6], 1.2, [0.0, 2.6]),
            ],
        ),
        (On::Left(-5.3), &[hole(Kind::Garage, &[3.9], 1.25, [1.05, 2.7])]),
        (On::Right(5.3), &[hole(Kind::Garage, &[3.9], 1.25, [1.05, 2.7])]),
    ],
    skins: &[
        Skin(On::Front(0.0), [-5.3, 5.3], [2.95, 3.2], 0.05, STONE),
        Skin(On::Back(7.9), [-5.3, 5.3], [2.95, 3.2], 0.05, STONE),
        Skin(On::Left(-5.3), [0.0, 7.9], [2.95, 3.2], 0.05, STONE),
        Skin(On::Right(5.3), [0.0, 7.9], [2.95, 3.2], 0.05, STONE),
    ],
    signs: &[Plate {
        on: On::Front(0.0),
        at: [0.0, 3.55],
        text: "CONCESSIONS",
        dot: 0.055,
        mat: Mat::Trim,
        board: Plank::Flat(2.2, 0.55, C(0x2a2d30)),
    }],
    ..Home::EMPTY
};
pub static WEST: Home = Home {
    at: [-1105.122, 2203.526, 44.474],
    ..STAND
};
pub static EAST: Home = Home {
    at: [-1052.452, 2278.103, 65.474],
    ..STAND
};

/// The brick hall between the board and the road, with an orange awning towards the field.
pub static HALL: Home = Home {
    at: [-1186.852, 2241.758, -67.7],
    floor: FIELD - 0.25,
    coat: Coat {
        roof: C(0x6b6f70),
        ..COAT
    },
    parts: &[
        Part::new([-8.1, 0.0, 8.1, 24.0], 3.9, 0.5, Crown::Wide(9.3)),
        Part::new([-3.2, -0.8, 3.2, 8.0], 4.3, 0.3, Crown::Deep(7.2)),
        Part::new([8.1, 9.0, 12.0, 15.6], 4.9, 0.0, Crown::Flat(0.5)),
    ],
    walls: &[
        (
            On::Front(-0.8),
            &[
                hole(Kind::Shop, &[0.0], 1.6, [0.0, 2.6]),
                hole(Kind::Louvre, &[0.0], 0.4, [5.0, 5.9]),
            ],
        ),
        (On::Front(0.0), &[sash(&[-5.6, 5.6], 0.6, [0.9, 2.7])]),
        (On::Back(24.0), &[sash(&[-5.4, -1.8, 1.8, 5.4], 0.6, [0.9, 2.7])]),
        (On::Left(-8.1), &[sash(&[4.0, 8.0, 12.0, 16.0, 20.0], 0.6, [0.9, 2.7])]),
        (
            On::Right(8.1),
            &[
                sash(&[4.0, 20.0], 0.6, [0.9, 2.7]),
                hole(Kind::Door, &[17.4], 0.5, [0.0, 2.2]),
            ],
        ),
        (On::Right(12.0), &[hole(Kind::Garage, &[12.3], 1.5, [0.0, 2.8])]),
    ],
    awnings: &[Awning {
        on: On::Front(-0.8),
        span: [-3.1, 3.1],
        top: 3.6,
        down: 0.8,
        out: 3.0,
        edge: 0.3,
        ink: C(0xe0683a),
    }],
    ..Home::EMPTY
};

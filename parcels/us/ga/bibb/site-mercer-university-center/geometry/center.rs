//! The center: the hall under the skylights with the food court, shops and lounge to its west, the gym and the pool to its east, and the
//! lobby of the arena behind its arcade.

use super::*;

const GLASS: Kind = Kind::Fixed([3, 3]);

const fn gable(u: f32) -> Part {
    Part::new([u - 3.75, 13.0, u + 3.75, 24.4], 5.76, 0.1, Crown::Deep(8.95))
        .on(5.7)
        .ink(BRICK)
}
/// The upper part of a tower: over the roofs beside it.
const fn tower(u0: f32, v0: f32) -> Part {
    Part::new([u0, v0, u0 + 6.0, v0 + 6.0], 13.2, 0.0, Crown::Flat(0.0)).on(5.6)
}

pub static HOME: Home = Home {
    at: PLACE,
    floor: MAIN,
    coat: COAT,
    parts: &[
        // West of the hall: food court, kitchen, shop and lounge.
        Part::new([0.0, 0.0, 35.3, 23.2], 5.85, 0.0, Crown::Flat(0.3)),
        Part::new([35.3, 10.5, 49.8, 23.2], 5.85, 0.0, Crown::Flat(0.3)),
        Part::new([49.8, 14.5, 71.0, 23.2], 5.85, 0.0, Crown::Flat(0.3)),
        Part::new([71.0, 0.4, 117.0, 23.2], 5.85, 0.0, Crown::Flat(0.3)),
        // The loading dock under its red roof.
        Part::new([49.8, 7.6, 71.0, 14.5], 3.5, 0.2, Crown::Shed(On::Back(0.0), 5.4)),
        // The hall.
        Part::new([-4.4, 23.2, 57.2, 38.0], 8.0, 0.0, Crown::Flat(0.3)),
        Part::new([57.2, 23.2, 111.0, 37.0], 8.0, 0.0, Crown::Flat(0.3)),
        // Gym, the rooms south of it, the pool, and the lockers.
        Part::new([-5.2, 38.0, 57.2, 72.4], 9.35, 0.0, Crown::Flat(0.35)),
        Part::new([57.2, 37.0, 75.0, 64.0], 5.2, 0.0, Crown::Flat(0.3)),
        Part::new([75.0, 37.0, 96.5, 65.9], 6.25, 0.0, Crown::Flat(0.3)),
        Part::new([96.5, 37.0, 111.0, 64.2], 5.2, 0.0, Crown::Flat(0.3)),
        // Housings of the machines.
        Part::new([57.5, 31.5, 75.3, 48.6], 10.8, 0.0, Crown::Flat(0.2))
            .on(5.1)
            .ink(C(0x8d8a82)),
        Part::new([96.2, 31.8, 110.9, 48.9], 10.8, 0.0, Crown::Flat(0.2))
            .on(5.1)
            .ink(C(0x8d8a82)),
        // The lobby of the arena, with five gables.
        Part::new([117.0, 13.3, 174.0, 24.5], 5.75, 0.0, Crown::Flat(0.2)),
        Part::new([111.0, 23.2, 117.0, 24.5], 5.8, 0.0, Crown::Flat(0.3)),
        gable(119.7),
        gable(129.8),
        gable(140.3),
        gable(150.7),
        gable(161.0),
        // Towers: their feet, and over the roofs.
        Part::new([-6.3, 17.5, 0.0, 23.2], 5.7, 0.0, Crown::Bare),
        Part::new([117.05, 7.4, 123.05, 13.3], 5.7, 0.0, Crown::Bare),
        Part::new([168.0, 8.4, 174.0, 13.3], 5.7, 0.0, Crown::Bare),
        tower(-6.3, 17.6),
        tower(117.05, 7.45),
        tower(168.0, 8.45),
    ],
    walls: &[
        // The food court, to the terrace and to the west.
        (
            On::Left(0.0),
            &[
                hole(Kind::Fixed([4, 3]), &[3.4, 8.2, 16.0], 1.5, [0.5, 3.6]).head(Head::Cornice),
                hole(Kind::Glazed, &[11.6, 12.7], 0.5, [0.0, 2.25]),
            ],
        ),
        (
            On::Front(0.0),
            &[hole(
                Kind::Fixed([3, 3]),
                &[5.0, 11.0, 17.0, 23.0, 29.0],
                1.2,
                [0.8, 3.4],
            )],
        ),
        (On::Front(10.5), &[hole(Kind::Louvre, &[41.0, 46.0], 0.8, [2.6, 3.6])]),
        (
            On::Front(7.6),
            &[hole(Kind::Garage, &[54.0, 60.4, 66.8], 1.7, [-0.6, 2.7])],
        ),
        // Shop and lounge.
        (
            On::Front(0.4),
            &[hole(
                Kind::Fixed([3, 3]),
                &[75.5, 81.5, 87.5, 93.5, 99.5, 105.5, 111.5],
                1.3,
                [0.8, 3.4],
            )],
        ),
        (On::Right(117.0), &[hole(Kind::Fixed([3, 3]), &[3.6], 1.3, [0.8, 3.4])]),
        // The way in from the north, high and arched, and the gym beside it.
        (
            On::Left(-4.4),
            &[
                hole(Kind::Glazed, &[30.2, 31.3], 0.5, [0.0, 2.25]),
                hole(Kind::Arched(4), &[30.75], 1.6, [2.7, 4.4]),
                hole(Kind::Fixed([2, 3]), &[27.0, 34.5], 1.0, [0.6, 3.8]),
            ],
        ),
        (
            On::Left(-5.2),
            &[
                hole(GLASS, &[43.5, 50.0, 56.5], 1.9, [0.9, 4.4]),
                hole(Kind::Arched(4), &[64.5], 1.4, [0.9, 3.2]),
            ],
        ),
        // To the east.
        (
            On::Back(72.4),
            &[
                hole(GLASS, &[7.0, 14.6, 22.2, 29.8, 37.4, 45.0], 2.0, [0.9, 4.4]),
                hole(Kind::Arched(4), &[-0.6, 52.6], 1.4, [0.9, 3.2]),
                hole(Kind::Glazed, &[52.0, 53.1], 0.5, [LOW, LOW + 2.25]),
            ],
        ),
        (
            On::Back(64.0),
            &[hole(Kind::Fixed([2, 2]), &[62.0, 66.0, 70.0], 1.0, [0.9, 3.0])],
        ),
        (
            On::Back(65.9),
            &[
                hole(Kind::Arched(4), &[79.0, 83.4, 87.8, 92.2], 1.5, [LOW + 1.4, LOW + 3.6]),
                hole(Kind::Arched(6), &[79.0, 83.4, 87.8, 92.2], 0.9, [2.4, 2.5]),
            ],
        ),
        (
            On::Back(64.2),
            &[
                hole(Kind::Glazed, &[100.6, 101.7], 0.5, [LOW, LOW + 2.25]),
                hole(Kind::Arched(4), &[106.4], 1.3, [LOW + 0.9, LOW + 2.6]),
                hole(Kind::Fixed([2, 2]), &[101.0, 106.4], 1.0, [0.9, 3.0]),
            ],
        ),
        // The lobby of the arena: doors under the gables, and a half-round window in each of these.
        (
            On::Front(13.3),
            &[
                hole(
                    Kind::Glazed,
                    &[129.25, 130.35, 139.75, 140.85, 150.15, 151.25],
                    0.5,
                    [0.0, 2.25],
                ),
                hole(
                    Kind::Fixed([3, 3]),
                    &[125.6, 134.9, 145.5, 155.8, 160.4, 165.0],
                    1.5,
                    [0.4, 2.8],
                ),
            ],
        ),
        (
            On::Front(13.0),
            &[hole(Kind::Arched(6), &[129.8, 140.3, 150.7, 161.0], 1.9, [6.0, 6.1])],
        ),
        (
            On::Right(174.0),
            &[
                hole(Kind::Fixed([3, 3]), &[17.0], 1.4, [0.6, 3.4]),
                hole(Kind::Glazed, &[21.0, 22.1], 0.5, [0.0, 2.25]),
            ],
        ),
        (
            On::Back(24.5),
            &[
                hole(Kind::Open, &[121.6, 126.0, 158.0, 164.0], 1.2, [0.0, 2.6]),
                hole(Kind::Open, &[134.0], 0.7, [LOW, LOW + 2.4]),
            ],
        ),
        (
            On::Right(111.0),
            &[
                hole(Kind::Open, &[30.0], 1.3, [0.0, 2.6]),
                hole(Kind::Open, &[28.0], 0.9, [LOW, LOW + 2.4]),
            ],
        ),
        // Three arched windows on each side of the towers.
        (
            On::Left(-6.3),
            &[hole(Kind::Arched(2), &[18.9, 20.6, 22.3], 0.6, [8.4, 11.2])],
        ),
        (
            On::Front(17.6),
            &[hole(Kind::Arched(2), &[-5.0, -3.3, -1.6], 0.6, [8.4, 11.2])],
        ),
        (
            On::Back(23.6),
            &[hole(Kind::Arched(2), &[-5.0, -3.3, -1.6], 0.6, [9.0, 11.2])],
        ),
        (
            On::Front(7.45),
            &[hole(Kind::Arched(2), &[118.35, 120.05, 121.75], 0.6, [8.4, 11.2])],
        ),
        (
            On::Left(117.05),
            &[hole(Kind::Arched(2), &[8.75, 10.45, 12.15], 0.6, [8.4, 11.2])],
        ),
        (
            On::Right(123.05),
            &[hole(Kind::Arched(2), &[8.75, 10.45, 12.15], 0.6, [8.4, 11.2])],
        ),
        (
            On::Front(8.45),
            &[hole(Kind::Arched(2), &[169.3, 171.0, 172.7], 0.6, [8.4, 11.2])],
        ),
        (
            On::Left(168.0),
            &[hole(Kind::Arched(2), &[9.75, 11.45, 13.15], 0.6, [8.4, 11.2])],
        ),
    ],
    porches: &[
        // The arcade.
        Porch {
            deck: [123.05, 8.3, 168.0, 13.3],
            y: [0.0, 2.95],
            beam: 0.7,
            over: 0.1,
            roof: Crown::Flat(0.08),
            post: Post::Brick(0.9),
            posts: &[
                [127.2, 8.8],
                [131.9, 8.8],
                [137.7, 8.8],
                [142.9, 8.8],
                [148.2, 8.8],
                [153.3, 8.8],
                [158.4, 8.8],
                [163.6, 8.8],
            ],
            floor: Mat::Paver,
            ..Porch::EMPTY
        },
    ],
    skins: &[
        Skin(On::Left(0.0), [0.0, 17.4], [4.3, 4.6], 0.05, STONE),
        Skin(On::Front(0.0), [0.0, 35.3], [4.3, 4.6], 0.05, STONE),
        Skin(On::Front(0.4), [71.0, 117.0], [4.3, 4.6], 0.05, STONE),
        Skin(On::Back(72.4), [-5.2, 57.2], [0.1, 0.45], 0.05, STONE),
        Skin(On::Back(72.4), [-5.2, 57.2], [6.4, 6.7], 0.05, STONE),
        Skin(On::Left(-5.2), [38.0, 72.4], [6.4, 6.7], 0.05, STONE),
        Skin(On::Back(65.9), [75.0, 96.5], [0.1, 0.45], 0.05, STONE),
        Skin(On::Left(-4.4), [24.0, 38.0], [6.4, 6.7], 0.05, STONE),
    ],
    units: &[
        ([41.0, 14.0], 5.86),
        ([28.0, 14.5], 5.86),
        ([62.0, 53.0], 5.21),
        ([70.5, 57.0], 5.21),
        ([99.5, 53.5], 5.21),
        ([102.0, 58.5], 5.21),
        ([4.0, 44.0], 9.36),
        ([54.0, 66.0], 9.36),
    ],
    envelope: Some(&INSIDE),
    yard: grounds::YARD,
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "university_center",
    storeys: &[[LOW, -0.4], [0.0, 4.9], [5.2, 8.9]],
    trim: C(0x5b4436),
    rooms: &[
        // Level with the floor of the arena.
        Section {
            level: 0,
            plan: [0.0, 0.0, 35.3, 23.2],
        }, // stores
        Section {
            level: 0,
            plan: [35.3, 10.5, 49.8, 23.2],
        }, // machines
        Section {
            level: 0,
            plan: [49.8, 14.5, 71.0, 23.2],
        }, // workshop
        Section {
            level: 0,
            plan: [71.0, 0.4, 96.0, 23.2],
        }, // training room
        Section {
            level: 0,
            plan: [96.0, 0.4, 117.0, 23.2],
        }, // team rooms
        Section {
            level: 0,
            plan: [-4.4, 23.2, 57.2, 38.0],
        }, // lower hall
        Section {
            level: 0,
            plan: [57.2, 23.2, 111.0, 37.0],
        },
        Section {
            level: 0,
            plan: [-5.2, 38.0, 57.2, 72.4],
        }, // gym
        Section {
            level: 0,
            plan: [57.2, 37.0, 75.0, 64.0],
        }, // lockers
        Section {
            level: 0,
            plan: [75.0, 37.0, 96.5, 65.9],
        }, // pool
        Section {
            level: 0,
            plan: [96.5, 37.0, 111.0, 64.2],
        }, // way in from the east
        Section {
            level: 0,
            plan: [117.0, 13.3, 174.0, 24.5],
        }, // meeting rooms
        // The main floor.
        Section {
            level: 1,
            plan: [0.0, 0.0, 35.3, 23.2],
        }, // food court
        Section {
            level: 1,
            plan: [35.3, 10.5, 49.8, 23.2],
        }, // kitchen
        Section {
            level: 1,
            plan: [49.8, 14.5, 71.0, 23.2],
        }, // stores of the kitchen
        Section {
            level: 1,
            plan: [71.0, 0.4, 96.0, 23.2],
        }, // shop
        Section {
            level: 1,
            plan: [96.0, 0.4, 117.0, 23.2],
        }, // lounge
        Section {
            level: 1,
            plan: [-4.4, 23.2, 57.2, 38.0],
        }, // hall
        Section {
            level: 1,
            plan: [57.2, 23.2, 111.0, 37.0],
        },
        Section {
            level: 1,
            plan: [-5.2, 38.0, 57.2, 72.4],
        }, // track
        Section {
            level: 1,
            plan: [57.2, 37.0, 75.0, 64.0],
        }, // machines for exercise
        Section {
            level: 1,
            plan: [75.0, 37.0, 96.5, 65.9],
        },
        Section {
            level: 1,
            plan: [96.5, 37.0, 111.0, 64.2],
        }, // offices
        Section {
            level: 1,
            plan: [117.0, 13.3, 174.0, 24.5],
        }, // lobby of the arena
        Section {
            level: 2,
            plan: [-5.2, 38.0, 57.2, 72.4],
        },
    ],
};

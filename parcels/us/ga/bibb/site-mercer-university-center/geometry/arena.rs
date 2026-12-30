//! The walls and rooms of Hawkins Arena. The bowl of seats in it is in `bowl.rs`.

use super::*;

/// Its walls, and the hall within them where the seats are.
pub const HALL: [f32; 4] = [111.0, 24.5, 174.2, 104.5];
pub const BOWL: [f32; 4] = [117.3, 32.5, 167.9, 92.0];

const OPENINGS: [f32; 12] = [44.0, 49.0, 54.0, 59.0, 64.0, 69.0, 74.0, 79.0, 84.0, 89.0, 94.0, 99.0];

pub static HOME: Home = Home {
    at: PLACE,
    floor: MAIN,
    coat: COAT,
    parts: &[
        Part::new(HALL, 9.3, 0.0, Crown::Flat(0.35)),
        Part::new([114.0, 86.0, 124.0, 104.6], 9.4, 0.1, Crown::Deep(14.3))
            .on(9.35)
            .ink(BRICK),
        Part::new([160.0, 87.5, 170.0, 104.6], 9.4, 0.1, Crown::Deep(14.3))
            .on(9.35)
            .ink(BRICK),
    ],
    walls: &[
        // From the lobby and from the hall of the center.
        (
            On::Front(24.5),
            &[
                hole(Kind::Open, &[121.6, 126.0, 158.0, 164.0], 1.2, [0.0, 2.6]),
                hole(Kind::Open, &[134.0], 0.7, [LOW, LOW + 2.4]),
            ],
        ),
        (
            On::Left(111.0),
            &[
                hole(Kind::Open, &[30.0], 1.3, [0.0, 2.6]),
                hole(Kind::Open, &[28.0], 0.9, [LOW, LOW + 2.4]),
            ],
        ),
        // To the south: ways out on the main floor and to the car park, and a row of small openings.
        (
            On::Right(174.2),
            &[
                hole(Kind::Glazed, &[29.0, 30.1], 0.5, [0.0, 2.25]),
                hole(Kind::Glazed, &[72.0, 73.1], 0.5, [LOW, LOW + 2.25]),
                hole(Kind::Fixed([1, 1]), &OPENINGS, 0.45, [2.9, 3.8]),
            ],
        ),
        // To the east.
        (
            On::Back(104.5),
            &[
                hole(Kind::Glazed, &[126.0, 127.1], 0.5, [LOWEST, LOWEST + 2.25]),
                hole(
                    Kind::Fixed([2, 2]),
                    &[116.0, 121.0, 132.0, 138.0, 148.0, 154.0, 162.0, 168.0],
                    1.0,
                    [LOWEST + 0.9, LOWEST + 2.9],
                ),
                hole(Kind::Fixed([3, 3]), &[131.0, 138.0, 145.0, 152.0], 1.6, [0.9, 3.9]),
                hole(Kind::Fixed([3, 4]), &[119.0], 2.4, [0.9, 4.4]),
            ],
        ),
    ],
    skins: &[
        Skin(On::Right(174.2), [24.5, 104.5], [2.2, 2.5], 0.05, STONE),
        Skin(On::Right(174.2), [24.5, 104.5], [7.4, 7.7], 0.05, STONE),
        Skin(On::Back(104.5), [111.0, 174.2], [-6.2, -5.9], 0.05, STONE),
        Skin(On::Back(104.5), [111.0, 174.2], [7.4, 7.7], 0.05, STONE),
        // The blank panel in the southern gable.
        Skin(On::Back(104.5), [162.0, 168.0], [0.9, 7.0], 0.06, STONE),
    ],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "hawkins_arena",
    storeys: &[[LOWEST, -6.45], [LOW, -0.4], [0.0, 4.9], [5.2, 8.9]],
    trim: C(0x5b4436),
    rooms: &[
        // Offices of athletics, level with the ground in the east.
        Section {
            level: 0,
            plan: [111.0, 88.0, 174.2, 104.5],
        },
        Section {
            level: 0,
            plan: [111.0, 52.0, 142.0, 88.0],
        },
        Section {
            level: 0,
            plan: [142.0, 52.0, 174.2, 88.0],
        },
        // Round the bowl, under the walk behind the seats.
        Section {
            level: 1,
            plan: [111.0, 24.5, 174.2, 32.5],
        },
        Section {
            level: 1,
            plan: [111.0, 32.5, 117.3, 104.5],
        },
        Section {
            level: 1,
            plan: [167.9, 32.5, 174.2, 104.5],
        },
        Section {
            level: 1,
            plan: [117.3, 92.0, 167.9, 104.5],
        },
        Section { level: 1, plan: BOWL },
        // The walk behind the seats, and weights and machines in the east.
        Section {
            level: 2,
            plan: [111.0, 24.5, 174.2, 92.0],
        },
        Section {
            level: 2,
            plan: [111.0, 92.0, 174.2, 104.5],
        },
        Section {
            level: 3,
            plan: [111.0, 24.5, 174.2, 92.0],
        },
    ],
};

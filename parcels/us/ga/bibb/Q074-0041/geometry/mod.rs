//! 1021 Georgia Avenue, Mercer University's Walter F. George School of Law: red brick of 1955 after Independence Hall
//! in Philadelphia, with two wings, a half-round portico to the lawn and a white tower with a clock. See
//! `notes/georgia-avenue.md` in the research cache.

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::world::home::sash;
use crate::{
    city::{
        Mat, Scene,
        world::{home::*, house::Site, kit::Model, parcel::*},
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "1021 Georgia Avenue",
    numbers: &["Q074-0041"],
    detail: Some(&DETAIL),
    evidence: &[
        Evidence {
            what: "Outline, heights of the eaves, roofs, portico and tower up to its dome",
            known: Known::Measured,
            from: "County building outline and lidar of 2019-20",
        },
        Evidence {
            what: "East front with the portico, the ends of the wings, the tower, clock, dome and spire, the gate and the wall on Georgia Avenue",
            known: Known::Seen,
            from: "Three photos on Wikimedia Commons (CC BY 3.0) and Flickr, looked at",
        },
        Evidence {
            what: "Car park, brick court, walks, terrace and trees",
            known: Known::Seen,
            from: "County aerial photo of 2025 and lidar",
        },
        Evidence {
            what: "Windows of the west side, and the height of the spire",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Envelope: dean's office with white shutters, mantel, chandelier, dark wood floor and rugs; waiting room with a dado and a tufted sofa; trial courtroom with dark wood, its double doors, bench, bar and portraits",
            known: Known::Seen,
            from: "Mercer Lawyer, spring 2015 and spring 2016, looked at",
        },
        Evidence {
            what: "On which storey they are: dean's suite and admissions on the first, library with a lobby and study area, registrar and the former dean's office on the second, trial courtroom on the third",
            known: Known::Seen,
            from: "Mercer Lawyer, spring 2015 and spring 2016, in words",
        },
        Evidence {
            what: "Where on each storey the rooms lie, the stairs, the classrooms and offices; the two wings and the foot of the tower are not entered",
            known: Known::Guess,
            from: "",
        },
    ],
    ..Parcel::EMPTY
};

const COAT: Coat = Coat {
    wall: C(0x94452f),
    boards: None,
    base: C(0x8a4030),
    trim: C(0xf1efe8),
    shutter: C(0x2a302e),
    roof: C(0x77797b),
    door: C(0xe9e7e0),
};
const WHITE: Ink = C(0xf1efe8);
const COPPER: Ink = C(0xa8564a);

/// The wing toward Coleman Hill.
static NORTH: Home = Home {
    at: [-750.1, -2.2, -90.0],
    floor: 38.6,
    coat: COAT,
    parts: &[
        Part::new([0.0, 0.0, 19.5, 38.6], 10.8, 0.4, Crown::Hip(14.1)),
        Part::new([4.4, 0.0, 15.1, 10.0], 10.82, 0.42, Crown::Deep(13.7)),
        Part::new([4.4, 28.6, 15.1, 38.6], 10.82, 0.42, Crown::Deep(13.7)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Entrance, &[9.75], 1.0, [0.0, 2.6]),
                hole(Kind::Arched(1), &[1.9, 5.0, 14.3, 17.4], 0.55, [0.7, 2.35]),
                sash(&[1.9, 5.0, 9.75, 14.3, 17.4], 0.52, [4.4, 6.2]).panes([3, 2]),
                sash(&[1.9, 5.0, 9.75, 14.3, 17.4], 0.5, [8.0, 9.4]).panes([3, 1]),
            ],
        ),
        (
            On::Back(38.6),
            &[
                hole(Kind::Entrance, &[9.75], 1.0, [0.0, 2.6]),
                hole(Kind::Arched(1), &[1.9, 5.0, 14.3, 17.4], 0.55, [0.7, 2.35]),
                sash(&[1.9, 5.0, 9.75, 14.3, 17.4], 0.52, [4.4, 6.2]).panes([3, 2]),
                sash(&[1.9, 5.0, 9.75, 14.3, 17.4], 0.5, [8.0, 9.4]).panes([3, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                hole(Kind::Arched(1), &[26.0, 29.4, 32.8, 36.2], 0.55, [0.7, 2.35]),
                sash(&[26.0, 29.4, 32.8, 36.2], 0.52, [4.4, 6.2]).panes([3, 2]),
                sash(&[26.0, 29.4, 32.8, 36.2], 0.5, [8.0, 9.4]).panes([3, 1]),
            ],
        ),
        (
            On::Right(19.5),
            &[
                hole(
                    Kind::Arched(1),
                    &[2.6, 6.0, 9.4, 12.8, 16.2, 19.6, 23.0, 26.4, 29.8, 33.2, 36.6],
                    0.55,
                    [0.7, 2.35],
                ),
                sash(
                    &[2.6, 6.0, 9.4, 12.8, 16.2, 19.6, 23.0, 26.4, 29.8, 33.2, 36.6],
                    0.52,
                    [4.4, 6.2],
                )
                .panes([3, 2]),
                sash(
                    &[2.6, 6.0, 9.4, 12.8, 16.2, 19.6, 23.0, 26.4, 29.8, 33.2, 36.6],
                    0.5,
                    [8.0, 9.4],
                )
                .panes([3, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [8.2, -1.7, 11.3, 0.0],
            y: [-0.04, 2.8],
            roof: Crown::Bare,
            steps: &[([9.75, -1.7], On::Front(0.0), 2.2, Mat::Stone)],
            rails: &[&[[8.3, -0.1], [8.3, -1.6]], &[[11.2, -0.1], [11.2, -1.6]]],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.2, 38.6, 11.3, 40.3],
            y: [-0.04, 2.8],
            roof: Crown::Bare,
            steps: &[([9.75, 40.3], On::Back(0.0), 2.2, Mat::Stone)],
            rails: &[&[[8.3, 38.7], [8.3, 40.2]], &[[11.2, 38.7], [11.2, 40.2]]],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
    ],
    ..Home::EMPTY
};

/// The wing along Georgia Avenue.
static SOUTH: Home = Home {
    at: [-722.8, 62.8, -125.0],
    floor: 38.6,
    coat: COAT,
    parts: &[
        Part::new([0.0, 0.0, 19.5, 38.6], 10.8, 0.4, Crown::Hip(14.1)),
        Part::new([4.4, 0.0, 15.1, 10.0], 10.82, 0.42, Crown::Deep(13.7)),
        Part::new([4.4, 28.6, 15.1, 38.6], 10.82, 0.42, Crown::Deep(13.7)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Entrance, &[9.75], 1.0, [0.0, 2.6]),
                hole(Kind::Arched(1), &[1.9, 5.0, 14.3, 17.4], 0.55, [0.7, 2.35]),
                sash(&[1.9, 5.0, 9.75, 14.3, 17.4], 0.52, [4.4, 6.2]).panes([3, 2]),
                sash(&[1.9, 5.0, 9.75, 14.3, 17.4], 0.5, [8.0, 9.4]).panes([3, 1]),
            ],
        ),
        (
            On::Back(38.6),
            &[
                hole(Kind::Entrance, &[9.75], 1.0, [0.0, 2.6]),
                hole(Kind::Arched(1), &[1.9, 5.0, 14.3, 17.4], 0.55, [0.7, 2.35]),
                sash(&[1.9, 5.0, 9.75, 14.3, 17.4], 0.52, [4.4, 6.2]).panes([3, 2]),
                sash(&[1.9, 5.0, 9.75, 14.3, 17.4], 0.5, [8.0, 9.4]).panes([3, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                hole(
                    Kind::Arched(1),
                    &[2.6, 6.0, 9.4, 12.8, 16.2, 19.6, 23.0, 26.4, 29.8, 33.2, 36.6],
                    0.55,
                    [0.7, 2.35],
                ),
                sash(
                    &[2.6, 6.0, 9.4, 12.8, 16.2, 19.6, 23.0, 26.4, 29.8, 33.2, 36.6],
                    0.52,
                    [4.4, 6.2],
                )
                .panes([3, 2]),
                sash(
                    &[2.6, 6.0, 9.4, 12.8, 16.2, 19.6, 23.0, 26.4, 29.8, 33.2, 36.6],
                    0.5,
                    [8.0, 9.4],
                )
                .panes([3, 1]),
            ],
        ),
        (
            On::Right(19.5),
            &[
                hole(Kind::Arched(1), &[27.0, 30.4, 33.8, 36.6], 0.55, [0.7, 2.35]),
                sash(&[27.0, 30.4, 33.8, 36.6], 0.52, [4.4, 6.2]).panes([3, 2]),
                sash(&[27.0, 30.4, 33.8, 36.6], 0.5, [8.0, 9.4]).panes([3, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [8.2, -1.7, 11.3, 0.0],
            y: [-0.04, 2.8],
            roof: Crown::Bare,
            steps: &[([9.75, -1.7], On::Front(0.0), 2.2, Mat::Stone)],
            rails: &[&[[8.3, -0.1], [8.3, -1.6]], &[[11.2, -0.1], [11.2, -1.6]]],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.2, 38.6, 11.3, 40.3],
            y: [-0.04, 2.8],
            roof: Crown::Bare,
            steps: &[([9.75, 40.3], On::Back(0.0), 2.2, Mat::Stone)],
            rails: &[&[[8.3, 38.7], [8.3, 40.2]], &[[11.2, 38.7], [11.2, 40.2]]],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
    ],
    ..Home::EMPTY
};

/// The middle, with its portico, and the foot of the tower.
pub static HOME: Home = Home {
    at: [-734.1, 41.9, -108.4],
    floor: 38.6,
    coat: COAT,
    parts: &[
        Part::new([-11.0, 3.0, -1.0, 23.0], 10.4, 0.2, Crown::Wide(13.4)),
        Part::new([43.0, 3.0, 50.0, 25.0], 10.4, 0.2, Crown::Wide(13.4)),
        Part::new([-1.0, 10.0, 43.0, 27.6], 10.9, 0.3, Crown::Shed(On::Front(0.0), 14.3)),
        Part::new([-1.0, 0.0, 43.0, 10.0], 14.4, 0.1, Crown::Flat(0.0)),
        Part::new([15.0, 25.4, 27.8, 37.9], 19.8, 0.15, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Entrance, &[21.95], 1.1, [0.0, 2.7]),
                hole(
                    Kind::Arched(1),
                    &[
                        13.6, 16.4, 19.2, 24.7, 27.5, 30.3, 1.2, 4.2, 7.2, 10.2, 33.8, 36.8, 39.8,
                    ],
                    0.6,
                    [0.5, 2.5],
                ),
                sash(
                    &[
                        1.2, 4.2, 7.2, 10.2, 13.6, 16.4, 19.2, 21.95, 24.7, 27.5, 30.3, 33.8, 36.8, 39.8,
                    ],
                    0.55,
                    [4.9, 6.7],
                )
                .panes([3, 2]),
                sash(
                    &[
                        1.2, 4.2, 7.2, 10.2, 13.6, 16.4, 19.2, 21.95, 24.7, 27.5, 30.3, 33.8, 36.8, 39.8,
                    ],
                    0.55,
                    [10.6, 12.2],
                )
                .panes([3, 2]),
            ],
        ),
        (
            On::Front(3.0),
            &[
                sash(&[46.0], 0.52, [0.7, 2.6]).panes([3, 2]),
                sash(&[46.0], 0.52, [4.4, 6.2]).panes([3, 2]),
                sash(&[46.0], 0.5, [8.0, 9.4]).panes([3, 1]),
            ],
        ),
        (
            On::Back(27.6),
            &[
                hole(
                    Kind::Arched(1),
                    &[1.6, 5.0, 8.4, 11.8, 31.0, 34.4, 37.8, 41.0],
                    0.55,
                    [0.7, 2.35],
                ),
                sash(&[1.6, 5.0, 8.4, 11.8, 31.0, 34.4, 37.8, 41.0], 0.52, [4.4, 6.2]).panes([3, 2]),
                sash(&[1.6, 5.0, 8.4, 11.8, 31.0, 34.4, 37.8, 41.0], 0.5, [8.0, 9.4]).panes([3, 1]),
            ],
        ),
        (
            On::Back(37.9),
            &[
                hole(Kind::Entrance, &[21.4], 1.1, [0.0, 2.7]),
                hole(Kind::Arched(1), &[17.6, 25.2], 0.55, [0.7, 2.35]),
                sash(&[17.6, 21.4, 25.2], 0.55, [4.6, 6.6]).panes([3, 2]),
                hole(Kind::Arched(2), &[21.4], 1.0, [9.6, 12.8]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [12.0, -5.2, 31.9, 0.0],
            y: [-0.04, 7.3],
            roof: Crown::Bare,
            post: Post::Doric(0.4),
            posts: &[
                [31.2, -0.6],
                [30.3, -2.0],
                [28.6, -3.2],
                [26.3, -4.1],
                [23.6, -4.5],
                [20.7, -4.6],
                [17.9, -4.1],
                [15.5, -3.3],
                [13.7, -2.2],
                [12.8, -0.8],
            ],
            steps: &[([21.95, -5.2], On::Front(0.0), 9.0, Mat::Stone)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [19.6, 37.9, 23.2, 39.8],
            y: [-0.04, 2.8],
            roof: Crown::Bare,
            steps: &[([21.4, 39.8], On::Back(0.0), 3.0, Mat::Stone)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "georgia_ave_1021",
    storeys: &[[0.0, 3.4], [3.7, 7.05], [7.35, 10.3]],
    trim: C(0xf1efe8),
    rooms: &[
        Section {
            level: 0,
            plan: [15.5, 0.0, 28.5, 10.0],
        }, // lobby
        Section {
            level: 0,
            plan: [-1.0, 0.0, 8.5, 10.0],
        }, // dean's office
        Section {
            level: 0,
            plan: [8.5, 0.0, 15.5, 10.0],
        }, // waiting room of the deans
        Section {
            level: 0,
            plan: [28.5, 0.0, 36.0, 10.0],
        }, // admissions
        Section {
            level: 0,
            plan: [36.0, 0.0, 43.0, 10.0],
        }, // financial aid
        Section {
            level: 0,
            plan: [-1.0, 10.0, 43.0, 12.8],
        }, // corridor
        Section {
            level: 0,
            plan: [24.5, 12.8, 29.5, 27.6],
        }, // stairs
        Section {
            level: 1,
            plan: [-1.0, 10.0, 43.0, 12.8],
        }, // corridor
        Section {
            level: 1,
            plan: [24.5, 12.8, 29.5, 27.6],
        }, // stairs
        Section {
            level: 2,
            plan: [-1.0, 10.0, 43.0, 12.8],
        }, // corridor
        Section {
            level: 2,
            plan: [24.5, 12.8, 29.5, 27.6],
        }, // stairs
        Section {
            level: 0,
            plan: [-1.0, 12.8, 11.5, 27.6],
        }, // classroom
        Section {
            level: 0,
            plan: [11.5, 12.8, 24.5, 27.6],
        }, // moot courtroom
        Section {
            level: 0,
            plan: [29.5, 12.8, 43.0, 27.6],
        }, // classroom
        Section {
            level: 1,
            plan: [-1.0, 0.0, 15.5, 10.0],
        }, // former dean's office, for meetings
        Section {
            level: 1,
            plan: [15.5, 0.0, 28.5, 10.0],
        }, // lobby and study area
        Section {
            level: 1,
            plan: [28.5, 0.0, 43.0, 10.0],
        }, // registrar
        Section {
            level: 1,
            plan: [-1.0, 12.8, 24.5, 27.6],
        }, // library
        Section {
            level: 1,
            plan: [29.5, 12.8, 43.0, 27.6],
        }, // library, reading room
        Section {
            level: 2,
            plan: [-1.0, 0.0, 8.0, 10.0],
        }, // office
        Section {
            level: 2,
            plan: [8.0, 0.0, 15.5, 10.0],
        }, // office
        Section {
            level: 2,
            plan: [15.5, 0.0, 28.5, 10.0],
        }, // seminar room
        Section {
            level: 2,
            plan: [28.5, 0.0, 36.0, 10.0],
        }, // office
        Section {
            level: 2,
            plan: [36.0, 0.0, 43.0, 10.0],
        }, // office
        Section {
            level: 2,
            plan: [-1.0, 12.8, 6.0, 27.6],
        }, // jury room
        Section {
            level: 2,
            plan: [6.0, 12.8, 24.5, 27.6],
        }, // trial courtroom
        Section {
            level: 2,
            plan: [29.5, 12.8, 43.0, 27.6],
        }, // classroom
    ],
};

/// The grounds, in a frame that is square to the map: `u` is x and `v` is -z.
static GROUNDS: Home = Home {
    at: [0.0, 0.0, 0.0],
    floor: 38.6,
    coat: COAT,
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[
                    [-806.0, 6.0],
                    [-790.5, 6.0],
                    [-790.5, -20.0],
                    [-782.0, -50.0],
                    [-779.0, -60.0],
                    [-770.0, -76.0],
                    [-766.0, -100.0],
                    [-773.0, -107.0],
                    [-779.0, -96.0],
                    [-806.0, -48.0],
                ],
            ),
            (
                Mat::RedPaver,
                &[
                    [-787.3, -37.6],
                    [-783.6, -43.0],
                    [-778.8, -42.4],
                    [-776.4, -36.0],
                    [-779.0, -29.2],
                    [-785.0, -28.4],
                ],
            ),
        ],
        paths: &[
            (
                Mat::RedPaver,
                &[[-749.0, 20.0], [-744.5, 8.0], [-740.0, 0.0], [-738.6, -3.4]],
                1.6,
            ),
            (Mat::RedPaver, &[[-787.0, 24.6], [-752.0, 24.6]], 1.6),
            (
                Mat::RedPaver,
                &[[-774.0, -70.0], [-768.0, -90.0], [-764.0, -100.0]],
                1.6,
            ),
        ],
        walls: &[
            (&[[-744.4, -91.0], [-718.0, -72.5]], 0.4, 1.7, Mat::RedBrick),
            (&[[-762.2, -100.8], [-757.8, -99.0]], 0.4, 1.2, Mat::RedBrick),
            (&[[-778.6, -101.6], [-775.8, -102.9]], 0.35, 0.9, Mat::Concrete),
        ],
        trees: &[
            [-705.5, 55.5, 7.0, 27.2],
            [-705.5, 3.5, 7.0, 26.6],
            [-697.5, 42.5, 7.0, 26.5],
            [-698.5, 1.5, 7.0, 24.5],
            [-689.0, 2.0, 7.0, 23.7],
            [-739.5, -26.0, 7.0, 22.0],
            [-685.5, 11.5, 7.0, 19.6],
            [-803.0, -22.5, 5.5, 18.7],
            [-712.0, 66.0, 6.0, 18.0],
            [-829.5, 9.5, 5.5, 17.5],
            [-776.0, 47.5, 5.5, 15.5],
            [-771.0, 63.5, 6.5, 15.1],
            [-754.0, 96.0, 5.5, 14.7],
            [-818.5, -6.0, 6.5, 14.6],
            [-778.0, 57.5, 4.0, 14.6],
            [-770.5, 51.5, 4.0, 14.3],
            [-726.5, -21.5, 5.0, 14.1],
            [-817.0, 0.0, 6.0, 14.0],
            [-768.0, 52.0, 2.5, 13.9],
            [-766.0, 57.5, 6.0, 11.3],
            [-686.5, 40.5, 7.0, 10.9],
            [-685.0, 35.0, 7.0, 10.5],
            [-765.0, -25.0, 2.5, 10.0],
            [-801.5, 63.0, 6.0, 9.8],
            [-799.0, 69.0, 6.0, 9.0],
            [-791.5, -26.2, 5.5, 7.4],
            [-700.0, -20.5, 3.0, 6.5],
            [-735.0, -10.5, 2.5, 5.8],
            [-820.5, -26.5, 3.0, 5.3],
            [-692.5, -17.5, 2.0, 5.1],
            [-713.0, -17.5, 2.0, 4.8],
            [-765.5, 45.0, 1.5, 4.1],
            [-815.0, 12.5, 2.0, 4.0],
            [-776.5, 16.0, 2.5, 3.8],
            [-756.5, 59.5, 1.5, 3.8],
            [-781.0, 99.5, 2.0, 3.5],
            [-813.0, 22.0, 2.0, 2.7],
        ],
        lot: &[
            [-743.0, -27.8],
            [-841.2, -28.0],
            [-831.7, 18.7],
            [-829.7, 18.5],
            [-775.0, 111.7],
            [-687.9, 50.3],
            [-684.5, 46.8],
            [-679.4, 40.7],
            [-677.4, 37.9],
            [-675.7, 34.8],
            [-674.3, 31.6],
            [-673.2, 28.3],
            [-672.5, 24.8],
            [-672.1, 21.3],
            [-672.0, 17.8],
            [-672.4, 14.3],
            [-673.0, 10.8],
            [-674.0, 7.6],
            [-677.4, 1.4],
            [-686.1, -16.9],
            [-692.1, -28.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

/// Brick piers with an iron fence between them at the corner of Bond Street, and the marker before it.
const CORNER: [[f32; 2]; 7] = [
    [-670.6, 21.5],
    [-670.2, 25.2],
    [-670.4, 29.2],
    [-671.2, 32.9],
    [-672.7, 36.5],
    [-674.8, 39.9],
    [-677.5, 42.9],
];
const MARKER: [f32; 2] = [-668.9, 31.2];

/// The pillars of the gate.
const PILLARS: [[f32; 2]; 3] = [[-763.4, 101.6], [-757.0, 98.8], [-775.0, 103.4]];

static MODELS: LazyLock<[Model; 4]> = LazyLock::new(|| [NORTH.model(), SOUTH.model(), HOME.model(), GROUNDS.model()]);
fn homes() -> impl Iterator<Item = (&'static Home, &'static Model)> {
    [&NORTH, &SOUTH, &HOME, &GROUNDS].into_iter().zip(MODELS.iter())
}

static DETAIL: Detail = Detail {
    at: Vec2::new(-755.0, 30.0),
    open_ground: false,

    cellars: || homes().flat_map(|(h, _)| h.cellars()).collect(),
    doors: || HOME.doors(),

    tops: || homes().flat_map(|(h, _)| h.tops()).collect(),

    contents: |s| {
        for (h, m) in homes() {
            h.draw(s, m);
        }
        portico(s, HOME.site());
        tower(s, HOME.site());
        corner(s);
        for p in PILLARS {
            let y = map::ground(p.into());
            cube(
                s,
                C(0x94452f),
                [p[0] - 0.4, p[0] + 0.4],
                [y - 0.2, y + 2.4],
                [p[1] - 0.4, p[1] + 0.4],
            );
            cube(
                s,
                WHITE,
                [p[0] - 0.5, p[0] + 0.5],
                [y + 2.4, y + 2.62],
                [p[1] - 0.5, p[1] + 0.5],
            );
        }
    },
    ground: |s, tile| GROUNDS.ground(s, tile),
};

fn corner(s: &mut Scene) {
    for p in CORNER {
        let y = map::ground(p.into());
        cube(
            s,
            C(0x8a4231),
            [p[0] - 0.3, p[0] + 0.3],
            [y - 0.3, y + 1.9],
            [p[1] - 0.3, p[1] + 0.3],
        );
        cube(
            s,
            C(0x9a4d3a),
            [p[0] - 0.4, p[0] + 0.4],
            [y + 1.9, y + 2.05],
            [p[1] - 0.4, p[1] + 0.4],
        );
    }
    for w in CORNER.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let (d, m, y) = (b - a, (a + b) / 2.0, map::ground(a).min(map::ground(b)));
        let along = Vec3::new(d.x, 0.0, d.y).normalize();
        block(
            s,
            C(0x8a4231),
            Vec3::new(m.x, y + 0.1, m.y),
            along,
            Vec3::new(d.length() - 0.58, 0.8, 0.3),
        );
        for high in [0.7, 1.6] {
            block(
                s,
                C(0x202224),
                Vec3::new(m.x, y + high, m.y),
                along,
                Vec3::new(d.length() - 0.58, 0.05, 0.04),
            );
        }
        let count = ((d.length() - 0.6) / 0.16) as usize;
        for i in 0..count {
            let p = m + d.normalize() * ((i as f32 + 0.5) / count as f32 - 0.5) * (d.length() - 0.6);
            block(
                s,
                C(0x202224),
                Vec3::new(p.x, y + 1.1, p.y),
                along,
                Vec3::new(0.022, 1.24, 0.022),
            );
        }
    }
    // Two stone posts that hold a stone with its plate.
    let (p, y) = (MARKER, map::ground(MARKER.into()));
    for z in [-0.36, 0.36] {
        cube(
            s,
            C(0xd2d0c6),
            [p[0] - 0.08, p[0] + 0.08],
            [y - 0.2, y + 1.2],
            [p[1] + z - 0.06, p[1] + z + 0.06],
        );
    }
    cube(
        s,
        C(0xdad8ce),
        [p[0] - 0.1, p[0] + 0.1],
        [y + 0.75, y + 1.55],
        [p[1] - 0.299, p[1] + 0.299],
    );
    cube(
        s,
        C(0x3f5a4c),
        [p[0] + 0.1, p[0] + 0.13],
        [y + 0.85, y + 1.33],
        [p[1] - 0.25, p[1] + 0.25],
    );
}

/// The half-round beam, cornice and rail over the columns.
fn portico(s: &mut Scene, site: Site) {
    let edge = |more: f32| -> Vec<Vec2> {
        (0..=24)
            .map(|i| (i as f32 / 24.0 * std::f32::consts::PI).sin_cos())
            .map(|(sin, cos)| site.at(21.95 + (9.85 + more) * cos, -(5.1 + more) * sin))
            .collect()
    };
    for (more, low, high) in [(0.0, 45.9, 46.7), (0.35, 46.7, 46.95)] {
        let e = edge(more);
        for pair in e.windows(2) {
            let m = (pair[0] + pair[1]) / 2.0;
            let along = pair[1] - pair[0];
            block(
                s,
                WHITE,
                Vec3::new(m.x, (low + high) / 2.0, m.y),
                Vec3::new(along.x, 0.0, along.y).normalize(),
                Vec3::new(along.length() + 0.06, high - low, 0.7),
            );
        }
    }
    let e = edge(-0.1);
    let flat = |y: f32| -> Vec<Vec3> { e.iter().map(|p| Vec3::new(p.x, y, p.y)).collect() };
    sheet3(s, C(0xd5d5d0), &flat(46.9), Vec3::Y);
    sheet3(s, WHITE, &flat(46.3), Vec3::NEG_Y);
    // The rail along the edge of the high roof.
    let (a, b) = (site.at(-0.8, 0.3), site.at(42.8, 0.3));
    let along = Vec3::new(b.x - a.x, 0.0, b.y - a.y).normalize();
    let m = (a + b) / 2.0;
    for (y, high) in [(53.2, 0.14), (54.0, 0.12)] {
        block(s, WHITE, Vec3::new(m.x, y, m.y), along, Vec3::new(43.6, high, 0.2));
    }
    for i in 0..=72 {
        let p = a.lerp(b, i as f32 / 72.0);
        let wide = if i % 9 == 0 { 0.3 } else { 0.12 };
        block(
            s,
            WHITE,
            Vec3::new(p.x, 53.6, p.y),
            along,
            Vec3::new(wide, 0.72, wide.min(0.24)),
        );
    }
}

/// From the top of the brick: a square stage with clocks, eight arches, a red dome and a white spire.
fn tower(s: &mut Scene, site: Site) {
    let c = site.at(21.4, 31.65);
    let (u, v) = (
        site.at(1.0, 0.0) - site.at(0.0, 0.0),
        site.at(0.0, 1.0) - site.at(0.0, 0.0),
    );
    let (u3, at) = (Vec3::new(u.x, 0.0, u.y), |y: f32| Vec3::new(c.x, y, c.y));
    for (half, low, high) in [(4.0, 58.3, 64.7), (4.3, 64.7, 65.2), (2.9, 65.2, 66.7)] {
        block(
            s,
            WHITE,
            at((low + high) / 2.0),
            u3,
            Vec3::new(half * 2.0, high - low, half * 2.0),
        );
    }
    for out in [u, -u, v, -v] {
        let o = Vec3::new(out.x, 0.0, out.y);
        let f = Face::new(at(61.6) + o * 4.0, o);
        ring(s, WHITE, f, [0.0, 0.0], 1.25, 1.5, [0.0, 0.14]);
        disc(s, C(0x23262b), f, [0.0, 0.0], 1.25, 0.05);
        for i in 0..12 {
            let (sin, cos) = (i as f32 / 12.0 * std::f32::consts::TAU).sin_cos();
            bar(
                s,
                M(Mat::Gold),
                f,
                [sin * 0.95, cos * 0.95],
                [sin * 1.15, cos * 1.15],
                0.09,
                [0.05, 0.09],
            );
        }
        bar(s, M(Mat::Gold), f, [0.0, 0.0], [0.5, 0.42], 0.1, [0.05, 0.1]);
        bar(s, M(Mat::Gold), f, [0.0, 0.0], [-0.15, 0.95], 0.08, [0.05, 0.11]);
        // The rail round the stage above.
        let side = Vec3::new(-out.y, 0.0, out.x);
        block(s, WHITE, at(66.15) + o * 4.1, side, Vec3::new(8.2, 0.12, 0.18));
        for i in 0..14 {
            block(
                s,
                WHITE,
                at(65.65) + o * 4.1 + side * (i as f32 * 0.6 - 3.9),
                side,
                Vec3::new(0.12, 0.9, 0.12),
            );
        }
    }
    // Eight piers with arches between them.
    drum(s, WHITE, [c.x, c.y], (66.7, 3.1), (67.6, 3.1), 8, 0.0);
    drum(s, C(0x3a3d42), [c.x, c.y], (67.6, 1.5), (72.0, 1.5), 8, 0.0);
    for i in 0..8 {
        let (sin, cos) = ((i as f32 + 0.5) / 8.0 * std::f32::consts::TAU).sin_cos();
        let p = Vec3::new(c.x + cos * 2.6, 69.8, c.y + sin * 2.6);
        block(s, WHITE, p, Vec3::new(-sin, 0.0, cos), Vec3::new(0.8, 4.4, 0.7));
    }
    drum(s, WHITE, [c.x, c.y], (72.0, 3.0), (73.5, 3.0), 8, 0.0);
    drum(s, WHITE, [c.x, c.y], (73.5, 3.3), (73.9, 3.3), 8, 0.0);
    let dome: Vec<(f32, f32)> = (0..=8)
        .map(|i| (i as f32 / 8.0 * 1.35).sin_cos())
        .map(|(sin, cos)| (73.9 + 3.4 * sin, 2.8 * cos))
        .collect();
    lathe(s, COPPER, [c.x, c.y], &dome, 16, 0.0);
    lathe(
        s,
        WHITE,
        [c.x, c.y],
        &[
            (77.1, 0.95),
            (77.5, 0.8),
            (79.6, 0.7),
            (79.8, 0.9),
            (80.3, 0.75),
            (80.8, 0.42),
            (88.4, 0.06),
        ],
        8,
        0.0,
    );
    drum(s, M(Mat::Charcoal), [c.x, c.y], (88.3, 0.04), (90.0, 0.04), 6, 0.0);
    block(s, M(Mat::Charcoal), at(89.4), Vec3::X, Vec3::new(1.5, 0.07, 0.07));
    block(s, M(Mat::Charcoal), at(88.9), Vec3::Z, Vec3::new(1.0, 0.06, 0.06));
}

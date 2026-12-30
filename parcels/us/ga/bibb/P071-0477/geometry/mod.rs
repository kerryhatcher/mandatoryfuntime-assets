//! 2510 Vineville Avenue: the Coddington House of 1913 by Neel Reid: red brick with panels of half timber under the upper windows, a steep gabled hood on wooden posts before a bright blue door, and a side porch with brick arches.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P071-0477"],
    address: "2510 Vineville Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, half timber, hood, blue door, steps with piers and planters, groups of windows with small panes, herringbone walk, side porch with arches and iron rail, terrace, small metal hood behind, garden house with a white door, low shed, walks edged with brick",
            known: Known::Seen,
            from: "Photos of a listing, looked at only",
        },
        Evidence {
            what: "Brown roofs, white flat roofs at both sides, terrace of brick, chimneys, clipped garden",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Wood floors, living room with panels and a fireplace, dining room with a fireplace between two openings, white kitchen with granite, study with arched windows and a built-in bookcase, yellow stair hall with a wall of glass, blue bedroom with a fireplace",
            known: Known::Seen,
            from: "Photos of a listing, looked at only",
        },
        Evidence {
            what: "The rooms: a listing tells of 4 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-2893.0, 982.9)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-2910.9, 965.4));

pub static HOME: Home = Home {
    at: [-2910.03, 951.77, 140.3],
    floor: 49.68,
    coat: Coat {
        wall: C(0x9a4a38),
        boards: None,
        base: C(0x8a4334),
        trim: C(0xf3f0e8),
        shutter: C(0x2a302e),
        roof: C(0x6d5446),
        door: C(0x2f63b4),
    },
    parts: &[
        Part::new([4.2, 3.3, 15.5, 11.7], 6.5, 0.35, Crown::Wide(9.6)),
        Part::new([9.0, 11.7, 15.5, 19.2], 6.5, 0.35, Crown::Deep(9.6)),
        Part::new([15.5, 3.4, 18.8, 19.2], 3.5, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 3.3, 4.2, 9.6], 3.5, 0.12, Crown::Flat(0.0)),
        Part::new([2.3, 31.0, 11.05, 37.28], 1.66, 0.35, Crown::Shed(On::Back(0.0), 2.17)),
        Part::new([15.07, 32.18, 19.2, 42.05], 2.75, 0.35, Crown::Hip(3.6)),
    ],
    skins: &[
        Skin(On::Front(3.3), [4.90, 7.70], [2.95, 4.25], 0.04, C(0xe9e4d6)),
        Skin(On::Front(3.3), [11.10, 13.90], [2.95, 4.25], 0.04, C(0xe9e4d6)),
        Skin(On::Front(3.3), [4.90, 7.70], [2.95, 3.07], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [4.90, 7.70], [4.13, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [4.90, 5.02], [2.95, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [5.57, 5.69], [2.95, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [6.24, 6.36], [2.95, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [6.91, 7.03], [2.95, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [7.58, 7.70], [2.95, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [11.10, 13.90], [2.95, 3.07], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [11.10, 13.90], [4.13, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [11.10, 11.22], [2.95, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [11.77, 11.89], [2.95, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [12.44, 12.56], [2.95, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [13.11, 13.23], [2.95, 4.25], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.3), [13.78, 13.90], [2.95, 4.25], 0.07, C(0x3a2a22)),
    ],
    walls: &[
        (On::Front(3.3), &[hole(Kind::Glazed, &[9.3], 0.48, [0.0, 2.15])]),
        (
            On::Back(11.7),
            &[
                sash(&[6.5], 0.46, [0.95, 2.55]).panes([2, 5]),
                sash(&[6.5], 0.46, [4.0, 5.75]).panes([2, 5]),
            ],
        ),
        (
            On::Left(4.2),
            &[
                sash(&[10.6], 0.46, [0.65, 2.55]).panes([2, 5]),
                sash(&[4.7, 7.5, 10.3], 0.46, [4.0, 5.75]).panes([2, 5]),
                sash(&[7.5], 0.36, [6.85, 7.95]).panes([2, 5]),
            ],
        ),
        (
            On::Right(15.5),
            &[
                sash(&[4.7, 7.5, 10.3], 0.46, [4.0, 5.75]).panes([2, 5]),
                sash(&[7.5], 0.36, [6.85, 7.95]).panes([2, 5]),
            ],
        ),
        (On::Front(11.7), &[sash(&[12.25], 0.36, [6.85, 7.95]).panes([2, 5])]),
        (
            On::Back(19.2),
            &[
                hole(Kind::Glazed, &[13.88], 0.45, [0.0, 2.1]),
                sash(&[10.62], 0.46, [0.65, 2.55]).panes([2, 5]),
                sash(&[10.62, 13.88], 0.46, [4.0, 5.75]).panes([2, 5]),
                sash(&[12.25], 0.36, [6.85, 7.95]).panes([2, 5]),
            ],
        ),
        (
            On::Left(9.0),
            &[
                sash(&[13.57, 17.32], 0.46, [0.65, 2.55]).panes([2, 5]),
                sash(&[13.57, 17.32], 0.46, [4.0, 5.75]).panes([2, 5]),
            ],
        ),
        (
            On::Right(15.5),
            &[sash(&[13.57, 17.32], 0.46, [4.0, 5.75]).panes([2, 5])],
        ),
        (
            On::Front(3.4),
            &[sash(&[16.32, 17.98], 0.46, [0.65, 2.75]).panes([2, 5])],
        ),
        (On::Back(19.2), &[sash(&[17.15], 0.46, [0.65, 2.75]).panes([2, 5])]),
        (
            On::Right(18.8),
            &[sash(&[4.98, 8.14, 11.3, 14.46, 17.62], 0.46, [0.65, 2.75]).panes([2, 5])],
        ),
        (On::Back(9.6), &[sash(&[2.1], 0.46, [0.65, 2.75]).panes([2, 5])]),
        (On::Front(32.18), &[hole(Kind::Garage, &[17.13], 1.25, [-0.2, 1.9])]),
        (
            On::Front(3.3),
            &[
                sash(&[5.4, 6.3, 7.2, 11.6, 12.5, 13.4], 0.42, [0.5, 2.7]).panes([2, 5]),
                sash(&[5.4, 6.3, 7.2, 11.6, 12.5, 13.4], 0.42, [4.4, 6.1]).panes([2, 4]),
                sash(&[9.3], 0.4, [4.6, 6.0]).panes([2, 3]),
                hole(Kind::Arched(1), &[1.1, 3.0], 0.75, [0.05, 2.7]),
            ],
        ),
        (On::Left(0.0), &[hole(Kind::Arched(1), &[4.9, 7.9], 0.8, [0.05, 2.7])]),
    ],
    porches: &[
        Porch {
            deck: [13.07, 19.2, 14.68, 20.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.88, 20.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.6, 0.6, 11.0, 3.3],
            y: [-0.06, 2.5],
            beam: 0.3,
            over: 0.35,
            roof: Crown::Deep(4.9),
            post: Post::Square(0.11),
            posts: &[[7.85, 0.85], [10.75, 0.85]],
            steps: &[([9.3, 0.6], On::Front(0.0), 2.0, Mat::RedBrick)],
            floor: Mat::RedPaver,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.9, 7.8],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x9a4c38),
        },
        Stack {
            at: [14.4, 7.4],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x9a4c38),
        },
        Stack {
            at: [14.4, 14.6],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x9a4c38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[
            (Mat::RedPaver, &[[9.3, 1.8], [9.3, -15.1]], 1.6),
            (Mat::RedPaver, &[[9.3, -0.8], [9.3, -13.6]], 1.5),
        ],
        shrubs: &[
            ([4.6, 2.3], 0.7, 1.1, Mat::DarkLeaf),
            ([6.0, 2.3], 0.7, 1.1, Mat::DarkLeaf),
            ([12.4, 2.3], 0.7, 1.1, Mat::DarkLeaf),
            ([13.8, 2.3], 0.7, 1.1, Mat::DarkLeaf),
            ([1.2, 1.6], 0.9, 1.4, Mat::DarkLeaf),
        ],
        walls: &[(&[[-1.8, 17.3], [-2.4, 38.3]], 0.3, 0.6, Mat::RedBrick)],
        trees: &[
            [-2926.5, 956.5, 6.5, 15.8],
            [-2915.5, 946.5, 6.0, 7.7],
            [-2899.0, 984.0, 1.5, 9.5],
            [-2901.0, 975.5, 2.0, 7.2],
            [-2892.0, 969.0, 3.0, 2.7],
        ],
        lot: &[[-2880.0, 982.1], [-2916.2, 938.8], [-2932.4, 952.0], [-2896.4, 995.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "vineville_ave_2510",
    storeys: &[[0.0, 3.2], [3.55, 6.25]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [8.1, 3.3, 10.5, 11.7],
        }, // hall
        Section {
            level: 0,
            plan: [4.2, 3.3, 8.1, 7.82],
        }, // dining
        Section {
            level: 0,
            plan: [4.2, 7.82, 8.1, 11.7],
        }, // study
        Section {
            level: 0,
            plan: [10.5, 3.3, 15.5, 9.59],
        }, // living
        Section {
            level: 0,
            plan: [10.5, 9.59, 15.5, 11.7],
        }, // half
        Section {
            level: 0,
            plan: [15.5, 3.4, 18.8, 19.2],
        }, // study
        Section {
            level: 0,
            plan: [9.0, 11.7, 15.5, 16.65],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.0, 16.65, 15.5, 19.2],
        }, // laundry
        Section {
            level: 0,
            plan: [0.0, 3.3, 4.2, 9.6],
        }, // family
        Section {
            level: 1,
            plan: [8.1, 3.3, 10.5, 11.7],
        }, // landing
        Section {
            level: 1,
            plan: [4.2, 3.3, 8.1, 6.8],
        }, // bed
        Section {
            level: 1,
            plan: [4.2, 6.8, 8.1, 9.5],
        }, // bath
        Section {
            level: 1,
            plan: [4.2, 9.5, 8.1, 11.7],
        }, // bath
        Section {
            level: 1,
            plan: [10.5, 3.3, 15.5, 8.15],
        }, // bed
        Section {
            level: 1,
            plan: [10.5, 8.15, 15.5, 11.7],
        }, // bed
        Section {
            level: 1,
            plan: [9.0, 11.7, 15.5, 19.2],
        }, // bed
    ],
};

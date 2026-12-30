//! 122 Buford Place: a sage-green house of 1915 with white trim, white boards in a grid in its front gable, and a deep porch across its front on white brick piers with red brick feet.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P071-0261"],
    address: "122 Buford Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, gable, brackets, dark sashes, porch, piers, steps, urns, brick walk and drive, low wall, white fence, garage with its round louvre, open pavilion with a stove, shrubs",
            known: Known::Seen,
            from: "Photos of a listing of 2024, looked at only",
        },
        Evidence {
            what: "Grey roofs, tall chimney, wing behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Heights at the north front: a tree stood over it when the lidar was flown",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Dark wood floors, cream walls with picture rails, living room with an arched white fireplace, dining room with a white mantel and two lanterns, white kitchen with a long marble island, blue small bathroom, bedrooms with small fireplaces, stair with white boards and a dark rail",
            known: Known::Seen,
            from: "Photos of a listing of 2024, looked at only",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-2988.8, 911.6)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-2984.3, 888.0));

pub static HOME: Home = Home {
    at: [-2969.53, 884.71, -130.3],
    floor: 48.98,
    coat: Coat {
        wall: C(0x7fa88a),
        boards: Some(0.14),
        base: C(0x8a4334),
        trim: C(0xf5f5f0),
        shutter: C(0x2a302e),
        roof: C(0x6b7075),
        door: C(0x2a2320),
    },
    parts: &[
        Part::new([4.6, 2.6, 13.0, 11.0], 7.0, 0.35, Crown::Deep(10.3)).brackets(),
        Part::new([0.9, 2.6, 4.6, 13.6], 4.15, 0.35, Crown::Hip(6.05)),
        Part::new([4.6, 11.0, 13.0, 16.2], 6.8, 0.35, Crown::Hip(9.0)).brackets(),
        Part::new([4.6, 16.2, 13.0, 29.8], 3.4, 0.35, Crown::Deep(5.8)),
        Part::new([-11.12, 26.92, -3.7, 37.06], 3.14, 0.35, Crown::Deep(4.99)),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15])]),
        (On::Back(11.0), &[sash(&[8.8], 0.36, [7.35, 8.45]).panes([3, 2])]),
        (
            On::Left(4.6),
            &[sash(&[4.0, 6.8, 9.6], 0.46, [4.25, 6.2]).panes([3, 2])],
        ),
        (
            On::Right(13.0),
            &[
                sash(&[4.0, 6.8, 9.6], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[4.0, 6.8, 9.6], 0.46, [4.25, 6.2]).panes([3, 2]),
            ],
        ),
        (On::Back(13.6), &[sash(&[2.75], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Left(0.9),
            &[sash(&[3.98, 6.72, 9.47, 12.22], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Back(16.2),
            &[sash(&[6.0, 8.8, 11.6], 0.46, [4.15, 5.9]).panes([3, 2])],
        ),
        (
            On::Left(4.6),
            &[
                sash(&[14.9], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[12.3, 14.9], 0.46, [4.15, 5.9]).panes([3, 2]),
            ],
        ),
        (
            On::Right(13.0),
            &[
                sash(&[12.3, 14.9], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[12.3, 14.9], 0.46, [4.15, 5.9]).panes([3, 2]),
            ],
        ),
        (
            On::Back(29.8),
            &[
                hole(Kind::Glazed, &[8.8], 0.45, [0.0, 2.1]),
                sash(&[6.0, 11.6], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[8.8], 0.36, [3.75, 4.72]).panes([3, 2]),
            ],
        ),
        (
            On::Left(4.6),
            &[sash(&[17.9, 21.3, 24.7, 28.1], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Right(13.0),
            &[sash(&[17.9, 21.3, 24.7, 28.1], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Front(26.92),
            &[
                hole(Kind::Garage, &[-9.26], 1.25, [-0.99, 1.16]),
                hole(Kind::Garage, &[-5.55], 1.25, [-0.99, 1.16]),
            ],
        ),
        (
            On::Front(2.6),
            &[
                sash(&[2.8], 0.6, [0.5, 2.6]).panes([4, 2]),
                sash(&[10.2], 0.95, [0.5, 2.6]).panes([4, 2]),
                sash(&[6.6, 8.8, 11.0], 0.42, [4.4, 6.1]).panes([3, 2]),
                sash(&[8.3, 9.3], 0.36, [7.4, 8.4]).panes([2, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 13.2, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Pier(0.24, 0.9),
            posts: &[
                [0.3, 0.3],
                [2.82, 0.3],
                [5.34, 0.3],
                [7.6, 0.3],
                [10.0, 0.3],
                [12.9, 0.3],
                [0.3, 2.5],
                [12.9, 2.5],
            ],
            steps: &[([8.8, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.0, 29.8, 9.6, 30.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.8, 30.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [12.6, 6.2],
        half: [0.5, 0.4],
        top: 12.0,
        ink: C(0x9a4c38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[
            (Mat::RedPaver, &[[8.8, -1.5], [8.8, -9.15]], 1.6),
            (Mat::RedPaver, &[[8.8, -1.0], [8.8, -7.2]], 1.5),
            (Mat::RedPaver, &[[-1.6, -6.8], [-1.6, 14.0]], 2.6),
            (Mat::Concrete, &[[-1.6, 14.0], [-1.6, 30.0]], 3.0),
        ],
        shrubs: &[
            ([1.4, -0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([2.8, -0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([4.2, -0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([5.6, -0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([10.8, -0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([12.2, -0.8], 0.6, 0.8, Mat::DarkLeaf),
        ],
        walls: &[(&[[-4.4, 11.5], [-4.0, -1.2]], 0.3, 0.6, Mat::Concrete)],
        coolers: &[[1.5, 15.2]],
        trees: &[
            [-3002.5, 904.5, 7.0, 24.6],
            [-2973.0, 872.0, 6.0, 21.6],
            [-2977.0, 898.0, 5.0, 11.2],
            [-2966.5, 888.5, 2.5, 7.6],
        ],
        lot: &[[-2959.7, 885.2], [-2972.4, 869.9], [-3008.9, 900.6], [-2995.6, 916.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "buford_pl_122",
    storeys: &[[0.0, 2.95], [3.3, 6.35]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.6, 2.6, 7.15, 11.0],
        }, // hall
        Section {
            level: 0,
            plan: [7.15, 2.6, 13.0, 7.47],
        }, // living
        Section {
            level: 0,
            plan: [7.15, 7.47, 13.0, 11.0],
        }, // dining
        Section {
            level: 0,
            plan: [4.6, 11.0, 13.0, 16.2],
        }, // study
        Section {
            level: 0,
            plan: [4.6, 16.2, 13.0, 27.4],
        }, // kitchen
        Section {
            level: 0,
            plan: [4.6, 27.4, 13.0, 29.8],
        }, // laundry
        Section {
            level: 0,
            plan: [0.9, 2.6, 4.6, 13.6],
        }, // family
        Section {
            level: 1,
            plan: [4.6, 2.6, 7.25, 8.8],
        }, // landing
        Section {
            level: 1,
            plan: [7.25, 2.6, 13.0, 5.89],
        }, // bed
        Section {
            level: 1,
            plan: [7.25, 5.89, 13.0, 8.94],
        }, // bed
        Section {
            level: 1,
            plan: [7.25, 8.94, 13.0, 11.0],
        }, // bath
        Section {
            level: 1,
            plan: [4.6, 11.0, 13.0, 16.2],
        }, // bed
        Section {
            level: 1,
            plan: [4.6, 8.8, 7.25, 11.0],
        }, // bath
    ],
};

//! 2437 Vineville Avenue: a wide house of 1914 of red brick with one tall storey under a grey roof with dormers and several corbelled chimneys, a deep porch on white columns and two wings behind round a yard paved with brick. It holds the office of lawyers.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P071-0320"],
    address: "2437 Vineville Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, white trim, columns, steps with iron rails, door under a fan light, dormers, chimneys, arched windows behind, brick yard with planters, wooden back door",
            known: Known::Seen,
            from: "Photos in a county packet of November 2023 and of a prize given in 2025, looked at only",
        },
        Evidence {
            what: "Outline of the walls",
            known: Known::Measured,
            from: "Site plan of the county packet of November 2023",
        },
        Evidence {
            what: "Grey roofs, garage, gravel for cars",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Entry with blue-grey panels, black door with a leaded fan light, ceiling with beams, brass lamp, grand piano, wood floor; kitchen with walnut cupboards, black counters and a hood edged with copper",
            known: Known::Seen,
            from: "Photos of a prize given in 2025, looked at only",
        },
        Evidence {
            what: "The rooms: the house is an office of lawyers, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-2841.4, 802.5)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-2824.6, 816.2));

pub static HOME: Home = Home {
    at: [-2829.06, 831.46, -31.7],
    floor: 45.98,
    coat: Coat {
        wall: C(0x9a4c3a),
        boards: None,
        base: C(0x8a4334),
        trim: C(0xf5f2ea),
        shutter: C(0x2a302e),
        roof: C(0x85898c),
        door: C(0x1e2024),
    },
    parts: &[
        Part::new([3.1, 3.4, 20.1, 18.5], 4.4, 0.35, Crown::Wide(9.0)),
        Part::new([0.0, 7.1, 3.1, 22.3], 4.4, 0.35, Crown::Hip(7.0)),
        Part::new([20.1, 7.2, 22.8, 23.0], 4.4, 0.35, Crown::Hip(7.0)),
        Part::new([14.4, 18.5, 20.1, 23.0], 4.4, 0.35, Crown::Deep(7.2)),
        Part::new([3.1, 18.5, 8.2, 22.3], 4.4, 0.35, Crown::Deep(7.0)),
        Part::new(
            [0.17, 28.75, 8.67, 35.43],
            3.03,
            0.35,
            Crown::Shed(On::Front(0.0), 4.81),
        ),
        Part::new([7.4, 4.6, 9.4, 8.4], 7.4, 0.3, Crown::Deep(8.4)).on(4.4),
        Part::new([13.8, 4.6, 15.8, 8.4], 7.4, 0.3, Crown::Deep(8.4)).on(4.4),
    ],
    walls: &[
        (On::Front(3.4), &[hole(Kind::Glazed, &[11.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(18.5),
            &[sash(&[9.65, 12.75], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Left(3.1),
            &[
                sash(&[5.2], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.95], 0.36, [4.75, 5.85]).panes([1, 1]),
            ],
        ),
        (
            On::Right(20.1),
            &[
                sash(&[5.2], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.95], 0.36, [4.75, 5.85]).panes([1, 1]),
            ],
        ),
        (On::Front(7.1), &[sash(&[1.55], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Back(22.3), &[sash(&[1.55], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(0.0),
            &[sash(&[8.62, 11.66, 14.7, 17.74, 20.78], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Front(7.2), &[sash(&[21.45], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Back(23.0), &[sash(&[21.45], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Right(22.8),
            &[sash(&[8.78, 11.94, 15.1, 18.26, 21.42], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Front(18.5), &[sash(&[17.25], 0.36, [4.75, 5.85]).panes([1, 1])]),
        (
            On::Back(23.0),
            &[
                hole(Kind::Glazed, &[18.68], 0.45, [0.0, 2.1]),
                sash(&[15.83], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[17.25], 0.36, [4.75, 5.85]).panes([1, 1]),
            ],
        ),
        (On::Left(14.4), &[sash(&[20.75], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(18.5), &[sash(&[5.65], 0.36, [4.75, 5.83]).panes([1, 1])]),
        (
            On::Back(22.3),
            &[
                sash(&[4.38, 6.92], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.65], 0.36, [4.75, 5.83]).panes([1, 1]),
            ],
        ),
        (On::Right(8.2), &[sash(&[20.4], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Front(28.75),
            &[
                hole(Kind::Garage, &[2.29], 1.25, [-0.81, 1.34]),
                hole(Kind::Garage, &[6.54], 1.25, [-0.81, 1.34]),
            ],
        ),
        (On::Front(3.4), &[sash(&[5.4, 8.2, 15.0, 17.8], 0.56, [0.4, 2.8])]),
        (On::Front(4.6), &[sash(&[8.4, 14.8], 0.5, [6.2, 7.2]).panes([3, 1])]),
    ],
    porches: &[
        Porch {
            deck: [4.4, 0.0, 18.8, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Doric(0.2),
            posts: &[
                [4.7, 0.3],
                [7.46, 0.3],
                [10.22, 0.3],
                [12.98, 0.3],
                [15.74, 0.3],
                [18.5, 0.3],
                [4.7, 3.3],
                [18.5, 3.3],
            ],
            steps: &[([11.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [17.88, 23.0, 19.48, 24.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([18.68, 24.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [5.2, 10.0],
            half: [0.5, 0.4],
            top: 10.8,
            ink: C(0x9a4c38),
        },
        Stack {
            at: [11.8, 9.6],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x9a4c38),
        },
        Stack {
            at: [19.0, 7.4],
            half: [0.5, 0.4],
            top: 10.8,
            ink: C(0x9a4c38),
        },
        Stack {
            at: [4.4, 13.2],
            half: [0.5, 0.4],
            top: 10.2,
            ink: C(0x9a4c38),
        },
        Stack {
            at: [11.6, 14.0],
            half: [0.5, 0.4],
            top: 10.6,
            ink: C(0x9a4c38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[11.6, -1.5], [11.6, -14.65]], 2.2)],
        shrubs: &[
            ([5.0, -0.8], 0.8, 1.0, Mat::DarkLeaf),
            ([6.6, -0.8], 0.8, 1.0, Mat::DarkLeaf),
            ([8.2, -0.8], 0.8, 1.0, Mat::DarkLeaf),
            ([15.0, -0.8], 0.8, 1.0, Mat::DarkLeaf),
            ([16.6, -0.8], 0.8, 1.0, Mat::DarkLeaf),
            ([18.2, -0.8], 0.8, 1.0, Mat::DarkLeaf),
            ([1.4, 5.8], 0.8, 1.1, Mat::DarkLeaf),
            ([21.4, 5.8], 0.8, 1.1, Mat::DarkLeaf),
        ],
        trees: &[
            [-2808.0, 836.5, 7.0, 19.3],
            [-2810.5, 807.0, 6.0, 19.3],
            [-2799.0, 831.5, 7.0, 18.5],
            [-2846.0, 811.0, 3.0, 16.5],
            [-2830.5, 778.0, 7.0, 16.9],
            [-2830.5, 805.5, 2.5, 15.7],
            [-2833.0, 773.0, 6.5, 14.9],
            [-2837.0, 828.5, 6.0, 14.6],
            [-2823.5, 782.5, 4.5, 14.9],
            [-2838.0, 792.5, 7.0, 13.6],
            [-2815.5, 798.0, 7.0, 13.5],
            [-2839.0, 777.0, 7.0, 10.7],
            [-2821.0, 789.0, 7.0, 8.9],
        ],
        lot: &[
            [-2818.9, 788.1],
            [-2830.4, 770.5],
            [-2863.8, 794.2],
            [-2826.4, 847.7],
            [-2795.3, 830.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "vineville_ave_2437",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [10.65, 3.4, 13.4, 18.5],
        }, // hall
        Section {
            level: 0,
            plan: [3.1, 3.4, 10.65, 7.04],
        }, // waiting
        Section {
            level: 0,
            plan: [3.1, 7.04, 10.65, 9.57],
        }, // office
        Section {
            level: 0,
            plan: [3.1, 9.57, 10.65, 12.11],
        }, // office
        Section {
            level: 0,
            plan: [3.1, 12.11, 10.65, 14.64],
        }, // office
        Section {
            level: 0,
            plan: [3.1, 14.64, 10.65, 17.17],
        }, // office
        Section {
            level: 0,
            plan: [3.1, 17.17, 10.65, 18.5],
        }, // half
        Section {
            level: 0,
            plan: [13.4, 3.4, 20.1, 7.17],
        }, // kitchen
        Section {
            level: 0,
            plan: [13.4, 7.17, 20.1, 11.12],
        }, // meeting
        Section {
            level: 0,
            plan: [13.4, 11.12, 20.1, 13.87],
        }, // office
        Section {
            level: 0,
            plan: [13.4, 13.87, 20.1, 16.61],
        }, // office
        Section {
            level: 0,
            plan: [13.4, 16.61, 20.1, 18.5],
        }, // bath
        Section {
            level: 0,
            plan: [0.0, 7.1, 3.1, 22.3],
        }, // family
        Section {
            level: 0,
            plan: [20.1, 7.2, 22.8, 23.0],
        }, // family
        Section {
            level: 0,
            plan: [14.4, 18.5, 20.1, 23.0],
        }, // kitchen
        Section {
            level: 0,
            plan: [3.1, 18.5, 8.2, 22.3],
        }, // family
    ],
};

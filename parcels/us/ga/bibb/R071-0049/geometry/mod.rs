//! 773 North Avenue: a house of about 1915 by Neel Reid in the Tudor style: red brick below, dark timber and cream panels above, and a tall gable at each side of the middle.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R071-0049"],
    address: "773 North Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, half timber, both gables, windows in groups with small panes, hood over the door, brick walk, clipped round shrubs",
            known: Known::Seen,
            from: "Photo of a prize of the Historic Macon Foundation of 2017, looked at only",
        },
        Evidence {
            what: "Dark grey roof, four chimneys, white-roofed porch at the right, deep lawn, row of clipped balls",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-518.9, -1630.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-514.3, -1596.7));

pub static HOME: Home = Home {
    at: [-525.26, -1600.11, 59.7],
    floor: 21.43,
    coat: Coat {
        wall: C(0x9a4c3a),
        boards: None,
        base: C(0x8a4334),
        trim: C(0xf1ede2),
        shutter: C(0x2a302e),
        roof: C(0x4c5055),
        door: C(0x3a2418),
    },
    parts: &[
        Part::new([0.0, 1.5, 5.4, 13.6], 6.0, 0.5, Crown::Deep(9.2)),
        Part::new([5.4, 3.2, 10.0, 13.6], 6.0, 0.5, Crown::Wide(9.2)),
        Part::new([10.0, 1.5, 14.8, 13.6], 6.0, 0.5, Crown::Deep(9.2)),
        Part::new([14.8, 1.4, 18.6, 9.6], 3.6, 0.12, Crown::Flat(0.0)),
        Part::new([-27.42, 16.96, -20.8, 22.97], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(1.5), [0.02, 5.38], [3.0, 5.98], 0.03, C(0xeae0c4)),
        Skin(On::Front(1.5), [10.02, 14.78], [3.0, 5.98], 0.03, C(0xeae0c4)),
        Skin(On::Front(1.5), [0.02, 0.16], [3.0, 5.98], 0.06, C(0x33241b)),
        Skin(On::Front(1.5), [0.88, 1.02], [3.0, 5.98], 0.06, C(0x33241b)),
        Skin(On::Front(1.5), [4.38, 4.52], [3.0, 5.98], 0.06, C(0x33241b)),
        Skin(On::Front(1.5), [5.24, 5.38], [3.0, 5.98], 0.06, C(0x33241b)),
        Skin(On::Front(1.5), [10.02, 10.16], [3.0, 5.98], 0.06, C(0x33241b)),
        Skin(On::Front(1.5), [10.63, 10.77], [3.0, 5.98], 0.06, C(0x33241b)),
        Skin(On::Front(1.5), [14.03, 14.17], [3.0, 5.98], 0.06, C(0x33241b)),
        Skin(On::Front(1.5), [14.64, 14.78], [3.0, 5.98], 0.06, C(0x33241b)),
        Skin(On::Front(1.5), [0.02, 5.38], [2.98, 3.14], 0.07, C(0x33241b)),
        Skin(On::Front(1.5), [0.02, 5.38], [3.60, 3.76], 0.07, C(0x33241b)),
        Skin(On::Front(1.5), [0.02, 5.38], [5.60, 5.76], 0.07, C(0x33241b)),
        Skin(On::Front(1.5), [10.02, 14.78], [2.98, 3.14], 0.07, C(0x33241b)),
        Skin(On::Front(1.5), [10.02, 14.78], [3.60, 3.76], 0.07, C(0x33241b)),
        Skin(On::Front(1.5), [10.02, 14.78], [5.60, 5.76], 0.07, C(0x33241b)),
    ],
    walls: &[
        (On::Front(1.5), &[sash(&[2.7], 0.36, [6.35, 7.45]).panes([2, 4])]),
        (
            On::Back(13.6),
            &[
                hole(Kind::Glazed, &[4.05], 0.45, [0.0, 2.1]),
                sash(&[1.35], 0.46, [0.65, 2.55]).panes([2, 4]),
                sash(&[1.35, 4.05], 0.46, [3.75, 5.5]).panes([2, 4]),
                sash(&[2.7], 0.36, [6.35, 7.45]).panes([2, 4]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.01, 6.04, 9.06, 12.09], 0.46, [0.65, 2.55]).panes([2, 4]),
                sash(&[3.01, 6.04, 9.06, 12.09], 0.46, [3.75, 5.5]).panes([2, 4]),
            ],
        ),
        (
            On::Right(5.4),
            &[
                sash(&[2.3], 0.46, [0.65, 2.55]).panes([2, 4]),
                sash(&[2.3], 0.46, [3.75, 5.5]).panes([2, 4]),
            ],
        ),
        (On::Front(3.2), &[hole(Kind::Glazed, &[7.7], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.6),
            &[
                sash(&[7.7], 0.46, [0.65, 2.55]).panes([2, 4]),
                sash(&[7.7], 0.46, [3.75, 5.5]).panes([2, 4]),
            ],
        ),
        (On::Left(5.4), &[sash(&[8.4], 0.36, [6.35, 7.45]).panes([2, 4])]),
        (On::Right(10.0), &[sash(&[8.4], 0.36, [6.35, 7.45]).panes([2, 4])]),
        (On::Front(1.5), &[sash(&[12.4], 0.36, [6.35, 7.45]).panes([2, 4])]),
        (
            On::Back(13.6),
            &[
                sash(&[11.2, 13.6], 0.46, [0.65, 2.55]).panes([2, 4]),
                sash(&[11.2, 13.6], 0.46, [3.75, 5.5]).panes([2, 4]),
                sash(&[12.4], 0.36, [6.35, 7.45]).panes([2, 4]),
            ],
        ),
        (
            On::Left(10.0),
            &[
                sash(&[2.3], 0.46, [0.65, 2.55]).panes([2, 4]),
                sash(&[2.3], 0.46, [3.75, 5.5]).panes([2, 4]),
            ],
        ),
        (
            On::Right(14.8),
            &[
                sash(&[11.55], 0.46, [0.65, 2.55]).panes([2, 4]),
                sash(&[3.01, 6.04, 9.06, 12.09], 0.46, [3.75, 5.5]).panes([2, 4]),
            ],
        ),
        (On::Front(1.4), &[sash(&[16.7], 0.46, [0.65, 2.75]).panes([2, 4])]),
        (On::Back(9.6), &[sash(&[16.7], 0.46, [0.65, 2.75]).panes([2, 4])]),
        (
            On::Right(18.6),
            &[sash(&[2.77, 5.5, 8.23], 0.46, [0.65, 2.75]).panes([2, 4])],
        ),
        (
            On::Front(16.96),
            &[
                hole(Kind::Garage, &[-25.77], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[-22.46], 1.25, [-0.65, 1.5]),
            ],
        ),
        (
            On::Front(1.5),
            &[
                sash(&[1.5, 2.3, 3.1, 3.9, 11.2, 12.0, 12.8, 13.6], 0.36, [0.5, 2.5]).panes([2, 4]),
                sash(&[1.5, 2.3, 3.1, 3.9, 11.2, 12.0, 12.8, 13.6], 0.36, [3.9, 5.5]).panes([2, 3]),
            ],
        ),
        (
            On::Front(3.2),
            &[
                sash(&[6.4, 7.3, 8.1, 9.0], 0.38, [4.3, 5.5]).panes([2, 3]),
                sash(&[6.2, 9.2], 0.4, [0.5, 2.4]).panes([2, 4]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.25, 13.6, 4.85, 14.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.05, 14.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.4, 1.2, 10.0, 3.2],
            y: [-0.06, 2.6],
            beam: 0.25,
            over: 0.35,
            roof: Crown::Shed(On::Back(3.2), 3.5),
            post: Post::Square(0.12),
            posts: &[[5.8, 1.45], [9.6, 1.45]],
            steps: &[([7.7, 1.2], On::Front(0.0), 2.0, Mat::RedBrick)],
            floor: Mat::RedPaver,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [-0.5, 5.0],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x9a4c38),
        },
        Stack {
            at: [12.6, 5.4],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x9a4c38),
        },
        Stack {
            at: [12.6, 10.8],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x9a4c38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.7, 1.7], [7.7, -22.61]], 1.6)],
        shrubs: &[
            ([4.2, -1.4], 1.0, 1.5, Mat::DarkLeaf),
            ([11.2, -1.4], 1.0, 1.5, Mat::DarkLeaf),
            ([4.2, -4.0], 0.9, 1.2, Mat::DarkLeaf),
            ([11.2, -4.0], 0.9, 1.2, Mat::DarkLeaf),
            ([-3.0, -3.0], 0.7, 1.2, Mat::DarkLeaf),
            ([-5.0, -3.0], 0.7, 1.2, Mat::DarkLeaf),
            ([-7.0, -3.0], 0.7, 1.2, Mat::DarkLeaf),
            ([-9.0, -3.0], 0.7, 1.2, Mat::DarkLeaf),
            ([-11.0, -3.0], 0.7, 1.2, Mat::DarkLeaf),
        ],
        trees: &[
            [-461.0, -1662.0, 7.0, 26.8],
            [-463.0, -1614.5, 6.5, 26.9],
            [-479.5, -1663.5, 7.0, 24.7],
            [-453.5, -1609.0, 5.5, 25.0],
            [-452.5, -1613.0, 6.0, 25.2],
            [-440.5, -1620.0, 7.0, 25.2],
            [-469.5, -1611.0, 5.5, 22.8],
            [-498.0, -1596.0, 7.0, 21.6],
            [-504.5, -1609.0, 7.0, 21.6],
            [-537.5, -1625.5, 7.0, 20.4],
            [-448.5, -1621.0, 5.0, 20.7],
            [-496.0, -1602.0, 7.0, 19.3],
            [-457.0, -1633.0, 2.5, 20.2],
            [-497.0, -1648.0, 2.0, 20.4],
            [-528.0, -1566.0, 7.0, 18.0],
            [-480.0, -1607.5, 6.0, 17.5],
        ],
        lot: &[
            [-458.7, -1656.0],
            [-466.6, -1676.8],
            [-512.5, -1643.8],
            [-557.3, -1612.4],
            [-547.0, -1595.1],
            [-540.0, -1582.4],
            [-529.8, -1563.0],
            [-436.7, -1609.8],
            [-443.4, -1632.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

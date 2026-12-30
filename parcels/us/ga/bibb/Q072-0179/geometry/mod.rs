//! 264 College Street: a yellow house of 1890 with wide eaves and a one-storey porch, whose steps have a small gable over them.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0179"],
    address: "264 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, the walk and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The front: colours, porch, gable over the steps, door, windows, the band of casements upstairs, brackets and chimneys",
            known: Known::Seen,
            from: "Photos of 1986 and 2026 in a packet of the Macon-Bibb County Planning and Zoning Commission",
        },
        Evidence {
            what: "Windows and doors of the sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The building of concrete blocks at the alley was not finished in 2026 and is left out, and so are the insides",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1016.0, -51.5));

pub static HOME: Home = Home {
    at: [-1031.06, -55.26, 75.7],
    floor: 37.0,
    coat: Coat {
        wall: C(0xe6cd84),
        boards: Some(0.15),
        base: C(0x7c3f33),
        trim: C(0xf1ecdc),
        shutter: C(0x2a302e),
        roof: C(0x6c6e6f),
        door: C(0x2a2320),
    },
    parts: &[
        Part::new([2.1, 5.0, 14.4, 19.2], 7.45, 0.7, Crown::Hip(9.7)).brackets(),
        Part::new([0.9, 10.0, 2.1, 16.8], 7.45, 0.7, Crown::Bare),
        Part::new([1.1, 19.2, 6.3, 26.9], 3.0, 0.3, Crown::Deep(4.3)),
        Part::new([6.3, 19.2, 8.0, 25.8], 2.4, 0.15, Crown::Shed(On::Left(0.0), 2.9)),
        Part::new([8.0, 19.2, 13.5, 21.2], 2.9, 0.2, Crown::Shed(On::Front(0.0), 3.5)),
        Part::new([0.0, 17.8, 1.1, 22.7], 2.7, 0.15, Crown::Shed(On::Right(0.0), 3.1)),
    ],
    walls: &[
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[8.5], 0.5, [0.0, 2.15]),
                hole(Kind::Fixed([3, 1]), &[8.5], 0.5, [2.28, 2.62]),
                sash(&[4.1, 5.05, 6.0], 0.36, [0.45, 2.35]),
                sash(&[11.2, 12.4], 0.45, [0.45, 2.35]),
                sash(&[4.6], 0.5, [4.5, 6.5]),
                hole(Kind::Fixed([2, 4]), &[7.8, 9.0, 10.2, 11.4, 12.6], 0.48, [4.7, 6.35]),
            ],
        ),
        (
            On::Right(14.4),
            &[
                sash(&[7.4, 11.0, 14.6, 17.4], 0.5, [0.6, 2.4]),
                sash(&[7.4, 11.0, 14.6, 17.4], 0.5, [4.6, 6.4]),
            ],
        ),
        (
            On::Left(2.1),
            &[sash(&[7.4], 0.5, [0.6, 2.4]), sash(&[7.4], 0.5, [4.6, 6.4])],
        ),
        (
            On::Left(0.9),
            &[
                sash(&[11.6, 13.4, 15.2], 0.45, [0.6, 2.4]),
                sash(&[11.6, 13.4, 15.2], 0.45, [4.6, 6.4]),
            ],
        ),
        (On::Left(1.1), &[sash(&[24.8], 0.45, [0.8, 2.2])]),
        (On::Back(26.9), &[sash(&[2.6, 4.8], 0.45, [0.8, 2.2])]),
        (
            On::Back(21.2),
            &[
                hole(Kind::Glazed, &[9.4], 0.45, [0.0, 2.1]),
                sash(&[11.8], 0.45, [0.9, 2.2]),
            ],
        ),
        (On::Back(19.2), &[sash(&[3.6, 7.0, 10.0, 12.8], 0.5, [4.7, 6.4])]),
    ],
    porches: &[
        Porch {
            deck: [1.5, 1.1, 14.4, 5.0],
            y: [-0.06, 2.5],
            beam: 0.35,
            over: 0.6,
            roof: Crown::Shed(On::Back(0.0), 3.95),
            post: Post::Square(0.17),
            posts: &[[1.8, 1.4], [6.8, 1.4], [10.2, 1.4], [14.1, 1.4]],
            rails: &[&[[1.7, 4.9], [1.7, 1.4], [6.6, 1.4]], &[[10.4, 1.4], [13.9, 1.4]]],
            steps: &[([8.5, 1.1], On::Front(0.0), 3.0, Mat::PaintGrey)],
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.6, 0.8, 10.4, 2.6],
            y: [2.55, 2.55],
            beam: 0.33,
            over: 0.35,
            roof: Crown::Deep(4.1),
            floor: Mat::Trim,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.6, 21.2, 10.2, 22.4],
            y: [-0.06, 2.4],
            roof: Crown::Bare,
            steps: &[([9.4, 22.4], On::Back(0.0), 1.2, Mat::Concrete)],
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [11.2, 14.6],
            half: [0.6, 0.45],
            top: 10.7,
            ink: C(0x9a9388),
        },
        Stack {
            at: [4.9, 10.3],
            half: [0.55, 0.45],
            top: 10.9,
            ink: C(0x9a9388),
        },
    ],
    yard: Yard {
        beds: &[
            &[[1.6, 0.0], [6.8, 0.0], [6.8, 1.0], [1.6, 1.0]],
            &[[10.2, 0.0], [14.2, 0.0], [14.2, 1.0], [10.2, 1.0]],
        ],
        paved: &[(Mat::Concrete, &[[14.8, -6.0], [17.2, -6.0], [17.2, 24.0], [14.8, 24.0]])],
        paths: &[(Mat::RedPaver, &[[8.5, -0.6], [8.4, -7.0]], 1.7)],
        shrubs: &[
            ([2.4, 0.5], 0.5, 0.9, Mat::DarkLeaf),
            ([4.0, 0.5], 0.5, 0.9, Mat::DarkLeaf),
            ([5.6, 0.5], 0.5, 0.9, Mat::DarkLeaf),
            ([11.4, 0.5], 0.5, 0.9, Mat::DarkLeaf),
            ([13.0, 0.5], 0.5, 0.9, Mat::DarkLeaf),
            ([1.2, -1.6], 0.7, 1.6, Mat::DarkLeaf),
        ],
        trees: &[[-996.0, -58.5, 4.5, 9.9], [-988.0, -65.5, 2.5, 12.8]],
        lot: &[[-988.9, -73.0], [-1035.8, -58.4], [-1032.1, -43.3], [-985.0, -58.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

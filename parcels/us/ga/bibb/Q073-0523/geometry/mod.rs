//! 756 College Street: Trinity House of Mount de Sales Academy: a white house of about 1908 with black shutters under a gray hipped roof with three dormers, and a deep porch on white columns across its whole front, high above the street.
//!
//! Sources are in `notes/college-street-756-826.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0523"],
    address: "756 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White boards, black shutters, porch with columns in pairs, three dormers, double door between lights",
            known: Known::Seen,
            from: "Photo of the county assessor of 2020",
        },
        Evidence {
            what: "Brick steps between walls, bank, brick wall at the sidewalk, lamp posts",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Flat middle of the roof, chimneys, metal roof of the porch",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 46 feet, porch of 12 feet, low part behind",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-843.9, 960.1));

pub static HOME: Home = Home {
    at: [-853.96, 945.37, 116.1],
    floor: 39.56,
    coat: Coat {
        wall: C(0xf1f1ee),
        boards: Some(0.14),
        base: C(0x8a4a3c),
        trim: C(0xf7f7f4),
        shutter: C(0x1d2022),
        roof: C(0x686b70),
        door: C(0x5b4632),
    },
    parts: &[
        Part::new(
            [2.2, 5.4, 15.6, 18.0],
            8.5,
            0.35,
            Crown::Deck([6.4, 9.9, 11.3, 13.2], 11.8),
        ),
        Part::new([2.2, 18.0, 15.3, 26.3], 3.2, 0.35, Crown::Deep(4.7)),
        Part::new([15.3, 16.25, 17.5, 26.3], 3.1, 0.35, Crown::Shed(On::Left(0.0), 4.4)),
        Part::new([5.3, 26.3, 12.7, 29.3], 3.0, 0.35, Crown::Deep(4.3)),
        Part::new([0.0, 15.65, 2.2, 19.86], 3.2, 0.35, Crown::Shed(On::Right(0.0), 3.9)),
        Part::new([5.8, 5.9, 7.2, 9.6], 10.2, 0.2, Crown::Deep(11.0)).on(8.4),
        Part::new([8.15, 5.9, 9.55, 9.6], 10.2, 0.2, Crown::Deep(11.0)).on(8.4),
        Part::new([10.5, 5.9, 11.9, 9.6], 10.2, 0.2, Crown::Deep(11.0)).on(8.4),
    ],
    walls: &[
        (On::Front(5.4), &[hole(Kind::Glazed, &[8.8], 0.48, [0.0, 2.15])]),
        (
            On::Back(18.0),
            &[sash(&[3.88, 7.22, 10.57, 13.92], 0.46, [4.5, 6.45]).panes([3, 2])],
        ),
        (
            On::Left(2.2),
            &[
                sash(&[7.1, 10.5, 13.9], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[6.98, 10.12, 13.28, 16.43], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(15.6),
            &[
                sash(&[7.2, 10.8, 14.4], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[6.98, 10.12, 13.28, 16.43], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (On::Back(26.3), &[sash(&[3.7, 13.95], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (
            On::Left(2.2),
            &[sash(&[21.42, 24.67], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (
            On::Front(16.25),
            &[sash(&[16.5], 0.46, [0.65, 2.55]).panes([3, 2]).shutters()],
        ),
        (On::Back(26.3), &[sash(&[16.4], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (
            On::Right(17.5),
            &[sash(&[17.93, 21.27, 24.62], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (
            On::Back(29.3),
            &[
                hole(Kind::Glazed, &[10.85], 0.45, [0.0, 2.1]),
                sash(&[7.15], 0.46, [0.65, 2.55]).panes([3, 2]),
            ],
        ),
        (On::Left(5.3), &[sash(&[27.8], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (On::Right(12.7), &[sash(&[27.8], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (
            On::Front(15.65),
            &[sash(&[1.1], 0.46, [0.65, 2.55]).panes([3, 2]).shutters()],
        ),
        (On::Back(19.86), &[sash(&[1.1], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (On::Left(0.0), &[sash(&[17.75], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (
            On::Front(5.4),
            &[
                sash(&[7.75, 9.85], 0.25, [0.2, 2.3]).panes([1, 3]),
                sash(&[3.6, 5.5, 12.1, 14.1], 0.5, [0.5, 2.7]).panes([3, 2]).shutters(),
                sash(&[3.7, 5.8, 11.9, 14.0], 0.48, [4.9, 7.1]).panes([3, 2]).shutters(),
                sash(&[8.1, 9.5], 0.45, [4.9, 7.1]).panes([3, 2]),
            ],
        ),
        (
            On::Front(5.9),
            &[sash(&[6.5, 8.85, 11.2], 0.36, [9.0, 10.1]).panes([3, 2])],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.1, 0.6, 15.4, 5.4],
            y: [-0.06, 3.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.2),
            posts: &[
                [2.4, 0.9],
                [5.57, 0.9],
                [7.75, 0.9],
                [9.85, 0.9],
                [11.92, 0.9],
                [15.1, 0.9],
                [2.4, 5.3],
                [15.1, 5.3],
            ],
            rails: &[
                &[[2.6, 0.9], [5.37, 0.9]],
                &[[5.78, 0.9], [7.55, 0.9]],
                &[[10.05, 0.9], [11.72, 0.9]],
                &[[12.12, 0.9], [14.9, 0.9]],
                &[[2.4, 1.1], [2.4, 5.1]],
                &[[15.1, 1.1], [15.1, 5.1]],
            ],
            steps: &[([8.8, 0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.05, 29.3, 11.65, 30.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.85, 30.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.5, 11.4],
            half: [0.5, 0.4],
            top: 13.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.2, 9.4],
            half: [0.5, 0.4],
            top: 13.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.8, 14.0],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.8, -0.9], [8.8, -7.83]], 2.6)],
        shrubs: &[
            ([2.6, -0.6], 1.4, 2.6, Mat::DarkLeaf),
            ([4.6, -0.6], 1.4, 2.6, Mat::DarkLeaf),
            ([13.0, -0.6], 1.4, 2.6, Mat::DarkLeaf),
            ([15.0, -0.6], 1.4, 2.6, Mat::DarkLeaf),
        ],
        trees: &[
            [-825.0, 979.0, 5.0, 18.9],
            [-830.0, 979.5, 7.0, 18.3],
            [-823.0, 982.5, 4.5, 18.3],
            [-834.5, 976.5, 6.5, 16.6],
            [-867.0, 961.0, 5.0, 15.4],
            [-870.0, 963.0, 6.0, 15.6],
            [-855.0, 970.5, 5.0, 8.8],
            [-843.5, 949.5, 2.5, 7.0],
            [-810.0, 982.0, 2.0, 6.0],
            [-848.5, 947.5, 2.0, 4.2],
            [-806.0, 976.5, 1.5, 5.1],
            [-814.0, 972.0, 1.5, 3.8],
        ],
        lot: &[[-802.8, 972.7], [-859.1, 938.2], [-871.2, 962.4], [-817.3, 991.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

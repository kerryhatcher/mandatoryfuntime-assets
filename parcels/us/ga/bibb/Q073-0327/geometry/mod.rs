//! 647 College Street: a white house of 1925 with a porch of round arches across its front, three small windows over it, a hipped roof and an attic dormer with a louver in the shape of an arch.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0327"],
    address: "647 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White stucco, three arches, dark door at the right, brick steps, dormer, chimney, shrubs",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "White flat roof of the porch, dark lean-to at the back",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Main part, porches in front and behind",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "The arches between the piers are drawn as a deep beam. The small shed is left out: no source shows where it stands",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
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

crate::home_detail!(Vec2::new(-883.6, 703.6));

pub static HOME: Home = Home {
    at: [-872.97, 703.74, -105.0],
    floor: 40.04,
    coat: Coat {
        wall: C(0xf1f0ea),
        boards: None,
        base: C(0xe4e2da),
        trim: C(0xf8f7f3),
        shutter: C(0x2a302e),
        roof: C(0x63666b),
        door: C(0x2a2c2e),
    },
    parts: &[
        Part::new([-0.9, 3.6, 8.2, 20.7], 6.3, 0.35, Crown::Hip(8.9)).brackets(),
        Part::new([2.7, 4.9, 4.6, 8.0], 8.35, 0.4, Crown::Flat(0.0)).on(6.4),
    ],
    walls: &[
        (On::Front(3.6), &[hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(20.7),
            &[
                hole(Kind::Glazed, &[3.65], 0.45, [0.0, 2.1]),
                sash(&[0.62, 6.68], 0.46, [0.65, 2.55]).panes([3, 2]),
            ],
        ),
        (
            On::Left(-0.9),
            &[
                sash(&[5.03, 7.88, 10.72, 13.57, 16.42, 19.27], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[5.03, 7.88, 10.72, 13.57, 16.42, 19.27], 0.46, [3.9, 5.65]).panes([3, 2]),
            ],
        ),
        (
            On::Right(8.2),
            &[
                sash(&[5.03, 7.88, 10.72, 13.57, 16.42, 19.27], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[5.03, 7.88, 10.72, 13.57, 16.42, 19.27], 0.46, [3.9, 5.65]).panes([3, 2]),
            ],
        ),
        (
            On::Front(3.6),
            &[
                sash(&[0.9, 3.4], 0.5, [0.5, 2.5]).panes([3, 2]),
                sash(&[1.2, 3.7, 6.2], 0.4, [4.4, 5.8]).panes([3, 2]),
            ],
        ),
        (On::Front(4.9), &[hole(Kind::Louvre, &[3.65], 0.5, [7.35, 8.2])]),
    ],
    porches: &[
        Porch {
            deck: [-0.8, -0.8, 8.1, 3.6],
            y: [-0.06, 2.6],
            beam: 1.0,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.4),
            posts: &[
                [-0.5, -0.5],
                [2.27, -0.5],
                [5.03, -0.5],
                [7.8, -0.5],
                [-0.5, 3.5],
                [7.8, 3.5],
            ],
            steps: &[([6.4, -0.8], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.8, 20.7, 8.1, 25.9],
            y: [-0.06, 2.2],
            beam: 0.4,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.0),
            post: Post::Brick(0.4),
            posts: &[
                [-0.5, 21.0],
                [-0.5, 23.4],
                [-0.5, 25.8],
                [7.8, 21.0],
                [7.8, 23.4],
                [7.8, 25.8],
                [2.27, 25.6],
                [5.03, 25.6],
            ],
            steps: &[([3.65, 25.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [0.3, 8.0],
        half: [0.5, 0.4],
        top: 10.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.4, -2.3], [6.4, -17.08]], 1.6)],
        shrubs: &[
            ([-0.4, -1.6], 0.9, 1.4, Mat::DarkLeaf),
            ([1.2, -1.6], 0.9, 1.4, Mat::DarkLeaf),
            ([2.8, -1.6], 0.9, 1.4, Mat::DarkLeaf),
            ([4.4, -1.6], 0.9, 1.4, Mat::DarkLeaf),
            ([9.0, -1.2], 0.7, 1.2, Mat::DarkLeaf),
        ],
        trees: &[
            [-910.5, 714.0, 5.5, 12.9],
            [-868.1, 697.5, 5.0, 10.9],
            [-870.5, 704.5, 4.5, 10.6],
            [-900.5, 712.5, 5.0, 9.0],
            [-911.5, 707.0, 2.5, 9.3],
            [-878.1, 707.0, 1.5, 10.5],
            [-918.5, 709.0, 2.5, 6.9],
        ],
        lot: &[[-858.5, 691.2], [-923.6, 707.4], [-920.9, 718.3], [-855.5, 702.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

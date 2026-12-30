//! 753 College Street: the parish house of St. Paul's Church, of red brick under a hipped roof, with a white arched doorway up brick steps and arched windows beside it. It stands on a slope, one floor deeper at the back.
//!
//! Sources are in `notes/college-street-753.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "753 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, the flat middle of the roof, low parts and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Gray double door in its white arch, brick steps with black rails, arched windows, brick back with three rows of windows",
            known: Known::Seen,
            from: "Photos in the packets of Macon-Bibb County's planning commission of 2024 and 2025",
        },
        Evidence {
            what: "The sides, the upper floor of the front, and how many windows there are",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-862.2, 857.0));

pub static HOME: Home = Home {
    at: [-854.76, 863.98, -80.7],
    floor: 36.18,
    coat: Coat {
        wall: C(0xa8523c),
        boards: None,
        base: C(0x8c4334),
        trim: C(0xf0eee8),
        shutter: C(0xf0eee8),
        roof: C(0x63676c),
        door: C(0xa7a497),
    },
    parts: &[
        Part::new(
            [0.73, 2.2, 11.1, 13.4],
            6.7,
            0.5,
            Crown::Deck([4.2, 6.6, 7.6, 9.6], 9.8),
        ),
        Part::new([0.73, 0.0, 11.8, 2.2], 3.3, 0.25, Crown::Flat(0.0)),
        Part::new([0.73, 13.4, 11.3, 18.4], 3.5, 0.3, Crown::Shed(On::Front(0.0), 4.8)),
    ],
    stacks: &[
        Stack {
            at: [10.6, 5.4],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.1, 13.6],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.5, 5.2],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
    ],
    lumps: &[
        ([0.5, -0.2, 12.0, 2.2], 3.32, 3.42, C(0xecebe6)),
        ([4.4, 6.8, 7.4, 9.4], 9.8, 9.86, C(0xecebe6)),
        ([4.9, -0.35, 5.25, 0.0], -0.06, 2.95, C(0xf0eee8)),
        ([7.15, -0.35, 7.5, 0.0], -0.06, 2.95, C(0xf0eee8)),
        ([4.75, -0.42, 7.65, 0.0], 2.95, 3.3, C(0xf0eee8)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Door, &[6.2], 0.75, [0.0, 2.6]),
                hole(Kind::Arched(4), &[2.0, 3.7, 8.7, 10.4], 0.5, [0.7, 2.2]),
            ],
        ),
        (
            On::Front(2.2),
            &[sash(&[2.3, 4.6, 7.2, 9.6], 0.48, [4.0, 5.9]).panes([3, 2])],
        ),
        (
            On::Left(0.73),
            &[
                sash(&[4.2, 6.8, 9.4, 12.0], 0.48, [0.7, 2.6]).panes([3, 2]),
                sash(&[4.2, 6.8, 9.4, 12.0], 0.48, [4.0, 5.9]).panes([3, 2]),
                sash(&[15.9], 0.48, [0.8, 2.4]).panes([3, 2]),
            ],
        ),
        (
            On::Right(11.1),
            &[
                sash(&[4.2, 6.8, 9.4, 12.0], 0.48, [0.7, 2.6]).panes([3, 2]),
                sash(&[4.2, 6.8, 9.4, 12.0], 0.48, [4.0, 5.9]).panes([3, 2]),
                sash(&[9.4, 12.0], 0.45, [-2.1, -0.9]).panes([3, 2]),
            ],
        ),
        (
            On::Right(11.3),
            &[
                sash(&[15.9], 0.48, [0.8, 2.4]).panes([3, 2]),
                sash(&[15.9], 0.45, [-2.1, -0.9]).panes([3, 2]),
            ],
        ),
        (
            On::Back(18.4),
            &[
                sash(&[2.2, 5.2, 9.8], 0.5, [0.8, 2.4]).panes([2, 2]),
                sash(&[2.4], 0.5, [-1.9, -0.5]).panes([2, 2]),
            ],
        ),
        (
            On::Back(13.4),
            &[sash(&[2.6, 5.9, 9.2], 0.45, [5.2, 6.2]).panes([2, 1])],
        ),
    ],
    porches: &[Porch {
        deck: [4.7, -1.4, 7.7, 0.0],
        y: [-0.06, 2.4],
        beam: 0.4,
        over: 0.25,
        roof: Crown::Bare,
        steps: &[([6.2, -1.4], On::Front(0.0), 2.8, Mat::RedBrick)],
        rails: &[&[[4.75, -0.5], [4.75, -1.4]], &[[7.65, -0.5], [7.65, -1.4]]],
        floor: Mat::RedBrick,
        ..Porch::EMPTY
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.2, -2.4], [6.2, -4.6]], 1.6)],
        shrubs: &[
            ([3.2, -1.2], 1.0, 1.4, Mat::DarkLeaf),
            ([1.4, -1.2], 0.9, 1.2, Mat::DarkLeaf),
            ([9.1, -1.2], 1.0, 1.4, Mat::DarkLeaf),
            ([10.9, -1.2], 0.9, 1.2, Mat::DarkLeaf),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

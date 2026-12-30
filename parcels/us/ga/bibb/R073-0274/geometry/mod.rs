//! 487 Cherry St: a bank of 1971 in the Georgian way: red brick with a middle that stands out under a gable, a white cupola with a green dome, tall chimneys, and a second pavilion at Third Street and Mulberry Street Lane, joined by a lower part.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0274"],
    address: "487 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, gable with its round-headed window, balcony, door surround, blind arches, dormers, chimneys, cupola, white cornice, low part with an arch at the east",
            known: Known::Seen,
            from: "Street View of November 2021, looked at only; Planning and zoning packet of Macon-Bibb County of August and September 2024",
        },
        Evidence {
            what: "The windows of the pavilion behind, of the low part and at Third Street are placed evenly",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(240.0, 100.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(238.0, 122.0));

pub static HOME: Home = Home {
    at: [223.20, 129.60, 0.0],
    floor: -1.95,
    coat: Coat {
        wall: C(0x9d5543),
        boards: None,
        base: C(0x8f4a3a),
        trim: C(0xf2f0ea),
        shutter: C(0x2a302e),
        roof: C(0x5a5f63),
        door: C(0x2f3b35),
    },
    parts: &[
        Part::new(
            [0.0, 0.0, 24.9, 17.4],
            13.1,
            0.0,
            Crown::Deck([4.4, 4.0, 20.5, 13.4], 17.6),
        ),
        Part::new([7.6, -0.5, 17.3, 3.0], 13.1, 0.0, Crown::Deep(16.4)),
        Part::new(
            [0.0, 41.6, 24.9, 60.1],
            13.1,
            0.0,
            Crown::Deck([4.4, 45.6, 20.5, 56.1], 17.6),
        ),
        Part::new([1.3, 17.4, 33.6, 41.6], 9.35, 0.0, Crown::Flat(0.0)),
        Part::new([24.9, 0.0, 33.6, 17.4], 9.35, 0.0, Crown::Flat(0.0)),
        Part::new([24.9, 43.6, 32.2, 51.6], 13.3, 0.0, Crown::Flat(0.0)),
        Part::new([6.25, 1.2, 7.75, 5.0], 15.0, 0.0, Crown::Deep(15.9)).on(13.0),
        Part::new([17.15, 1.2, 18.65, 5.0], 15.0, 0.0, Crown::Deep(15.9)).on(13.0),
    ],
    lumps: &[
        ([-0.4, -0.45, 7.6, 0.0], 12.7, 13.1, C(0xf2f0ea)),
        ([17.3, -0.45, 25.3, 0.0], 12.7, 13.1, C(0xf2f0ea)),
        ([-0.45, 0.0, 0.0, 17.4], 12.7, 13.1, C(0xf2f0ea)),
        ([-0.45, 41.6, 0.0, 60.1], 12.7, 13.1, C(0xf2f0ea)),
        ([10.7, -1.5, 14.2, -0.5], 4.25, 4.45, C(0xf2f0ea)),
        ([10.7, -1.5, 14.2, -1.42], 4.45, 5.4, C(0xf2f0ea)),
        ([10.9, -0.75, 11.25, -0.5], 0.0, 3.3, C(0xf2f0ea)),
        ([13.65, -0.75, 14.0, -0.5], 0.0, 3.3, C(0xf2f0ea)),
        ([10.7, -0.95, 14.2, -0.5], 3.3, 3.75, C(0xf2f0ea)),
        ([10.7, 7.0, 14.2, 10.5], 17.5, 18.3, C(0xf2f0ea)),
        ([24.9, -0.06, 33.6, 0.0], 9.0, 9.4, C(0xf2f0ea)),
        ([24.9, -0.05, 33.6, 0.0], 4.3, 4.6, C(0xf2f0ea)),
    ],
    units: &[
        ([10.0, 26.0], 9.45),
        ([12.0, 26.0], 9.45),
        ([18.0, 30.0], 9.45),
        ([29.0, 31.0], 9.45),
    ],
    turrets: &[Turret {
        middle: [12.45, 8.75],
        r: 1.45,
        sides: 8,
        from: Some(18.3),
        eaves: 21.4,
        peak: 23.4,
        windows: &[
            (1, [19.0, 21.0]),
            (3, [19.0, 21.0]),
            (5, [19.0, 21.0]),
            (7, [19.0, 21.0]),
        ],
    }],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Arched(2), &[2.3, 6.0, 18.9, 22.6], 0.7, [0.5, 2.0]),
                sash(&[2.3, 6.0, 18.9, 22.6], 0.55, [4.9, 6.9]).panes([3, 2]),
                sash(&[2.3, 6.0, 18.9, 22.6], 0.55, [8.8, 10.5]).panes([3, 2]),
            ],
        ),
        (
            On::Front(-0.5),
            &[
                hole(Kind::Entrance, &[12.45], 0.95, [0.0, 2.5]).head(Head::Cornice),
                hole(Kind::Arched(3), &[12.45], 0.75, [8.2, 10.4]),
                sash(&[12.45], 0.75, [4.7, 7.0]).panes([3, 3]),
                sash(&[9.0, 15.9], 0.45, [0.9, 2.7]).panes([2, 3]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                hole(Kind::Arched(2), &[2.6, 6.6, 10.8, 14.8], 0.7, [0.5, 2.0]),
                sash(&[2.6, 6.6, 10.8, 14.8], 0.55, [4.9, 6.9]).panes([3, 2]),
                sash(&[2.6, 6.6, 10.8, 14.8], 0.55, [8.8, 10.5]).panes([3, 2]),
                hole(Kind::Arched(2), &[45.0, 49.0, 53.0, 57.0], 0.7, [0.5, 2.0]),
                sash(&[45.0, 49.0, 53.0, 57.0], 0.55, [4.9, 6.9]).panes([3, 2]),
                sash(&[45.0, 49.0, 53.0, 57.0], 0.55, [8.8, 10.5]).panes([3, 2]),
            ],
        ),
        (
            On::Left(1.3),
            &[
                sash(&[20.0, 24.0, 28.0, 32.0, 36.0, 40.0], 0.55, [1.0, 3.2]).panes([3, 3]),
                sash(&[20.0, 24.0, 28.0, 32.0, 36.0, 40.0], 0.55, [5.4, 7.2]).panes([3, 2]),
            ],
        ),
    ],
    stacks: &[
        Stack {
            at: [4.7, 11.2],
            half: [0.95, 0.6],
            top: 20.6,
            ink: C(0x9d5543),
        },
        Stack {
            at: [20.3, 11.2],
            half: [0.95, 0.6],
            top: 20.6,
            ink: C(0x9d5543),
        },
        Stack {
            at: [4.7, 47.5],
            half: [0.95, 0.6],
            top: 20.6,
            ink: C(0x9d5543),
        },
        Stack {
            at: [20.3, 47.5],
            half: [0.95, 0.6],
            top: 20.6,
            ink: C(0x9d5543),
        },
        Stack {
            at: [20.3, 54.0],
            half: [0.95, 0.6],
            top: 20.6,
            ink: C(0x9d5543),
        },
    ],
    yard: Yard {
        lot: &[[223.0, 64.5], [258.0, 65.0], [258.0, 129.8], [223.0, 129.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

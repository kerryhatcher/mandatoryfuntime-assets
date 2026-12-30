//! 382 Cherry St: a large block of red brick with bands of cream stone, five storeys high, with rough stone piers at the street: lofts over shops, and a lounge at 382B beside the pub.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0317"],
    address: "382 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, stone bands, twelve windows in a row, rough stone piers, grey-green shop fronts, doors of the lofts and of 382B",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The lounge at 382B: steps, hall, two sitting areas, bar along the back, toilets at the side; dark walls and ceiling, white square pillars with a red base, sofas of red and black",
            known: Known::Seen,
            from: "Plan and photos in a planning and zoning packet of Macon-Bibb County of August 2026",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which part of the ground floor the lounge takes and how deep it is; the white pillars are left out. The other shops are only walls and floor, and the lofts above stay shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(404.0, 175.0));

pub static HOME: Home = Home {
    at: [420.80, 164.00, 180.0],
    floor: -3.5,
    coat: Coat {
        wall: C(0x96493a),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xd8c8a4),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 32.6, 20.2], 22.9, 0.0, Crown::Flat(0.0)),
        Part::new([10.8, 17.0, 20.8, 20.1], 25.1, 0.0, Crown::Flat(0.0)).on(22.9),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.0, 32.6], [4.1, 5.2], 0.1, C(0xb8b7a8)),
        Skin(On::Front(0.0), [0.0, 32.6], [5.65, 5.9], 0.07, C(0xc9b48f)),
        Skin(On::Front(0.0), [0.0, 32.6], [10.15, 10.4], 0.07, C(0xc9b48f)),
        Skin(On::Front(0.0), [0.0, 32.6], [14.55, 14.8], 0.07, C(0xc9b48f)),
        Skin(On::Front(0.0), [0.0, 32.6], [18.65, 18.9], 0.07, C(0xc9b48f)),
        Skin(On::Front(0.0), [0.0, 32.6], [8.4, 8.7], 0.06, C(0xc9b48f)),
        Skin(On::Front(0.0), [0.0, 32.6], [12.8, 13.1], 0.06, C(0xc9b48f)),
        Skin(On::Front(0.0), [0.0, 32.6], [17.1, 17.4], 0.06, C(0xc9b48f)),
        Skin(On::Front(0.0), [0.0, 32.6], [21.0, 21.3], 0.06, C(0xc9b48f)),
        Skin(On::Front(0.0), [6.0, 26.8], [-0.3, 0.7], 0.05, C(0xe3e0d4)),
    ],
    lumps: &[
        ([-0.03, -0.5, 32.63, 0.0], 22.7, 23.2, C(0xc9b48f)),
        ([-0.02, -0.25, 32.62, 0.0], 22.45, 22.7, C(0xc9b48f)),
        ([0.0, -0.22, 0.95, 0.0], -0.3, 4.1, C(0xc9b48f)),
        ([5.9, -0.22, 6.5, 0.0], -0.3, 4.1, C(0xc9b48f)),
        ([26.4, -0.22, 27.1, 0.0], -0.3, 4.1, C(0xc9b48f)),
        ([31.7, -0.22, 32.6, 0.0], -0.3, 4.1, C(0xc9b48f)),
        ([3.31, -0.12, 3.59, 0.0], -0.2, 4.1, C(0x6c7a74)),
        ([8.71, -0.12, 8.99, 0.0], -0.2, 4.1, C(0x6c7a74)),
        ([11.21, -0.12, 11.49, 0.0], -0.2, 4.1, C(0x6c7a74)),
        ([13.71, -0.12, 13.99, 0.0], -0.2, 4.1, C(0x6c7a74)),
        ([16.21, -0.12, 16.49, 0.0], -0.2, 4.1, C(0x6c7a74)),
        ([18.71, -0.12, 18.99, 0.0], -0.2, 4.1, C(0x6c7a74)),
        ([21.21, -0.12, 21.49, 0.0], -0.2, 4.1, C(0x6c7a74)),
        ([23.71, -0.12, 23.99, 0.0], -0.2, 4.1, C(0x6c7a74)),
        ([29.06, -0.12, 29.34, 0.0], -0.2, 4.1, C(0x6c7a74)),
        ([0.0, -0.16, 0.45, 0.0], 5.2, 22.4, C(0x96493a)),
        ([5.9, -0.16, 6.35, 0.0], 5.2, 22.4, C(0x96493a)),
        ([26.4, -0.16, 26.85, 0.0], 5.2, 22.4, C(0x96493a)),
        ([32.15, -0.16, 32.6, 0.0], 5.2, 22.4, C(0x96493a)),
    ],
    units: &[
        ([6.0, 8.0], 22.95),
        ([8.0, 8.0], 22.95),
        ([24.0, 8.0], 22.95),
        ([26.0, 8.0], 22.95),
        ([26.0, 11.0], 22.95),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(
                    &[2.1, 4.6, 7.6, 10.1, 12.6, 15.1, 17.6, 20.1, 22.6, 25.1, 28.0, 30.5],
                    0.6,
                    [5.9, 8.4],
                )
                .panes([2, 2]),
                sash(
                    &[2.1, 4.6, 7.6, 10.1, 12.6, 15.1, 17.6, 20.1, 22.6, 25.1, 28.0, 30.5],
                    0.6,
                    [10.4, 12.8],
                )
                .panes([2, 2]),
                sash(
                    &[2.1, 4.6, 7.6, 10.1, 12.6, 15.1, 17.6, 20.1, 22.6, 25.1, 28.0, 30.5],
                    0.6,
                    [14.8, 17.1],
                )
                .panes([2, 2]),
                sash(
                    &[2.1, 4.6, 7.6, 10.1, 12.6, 15.1, 17.6, 20.1, 22.6, 25.1, 28.0, 30.5],
                    0.6,
                    [18.9, 21.0],
                )
                .panes([2, 2]),
                hole(Kind::Shop, &[2.2], 0.85, [0.0, 2.45]),
                hole(Kind::Shop, &[4.7], 0.85, [0.0, 2.45]),
                hole(Kind::Fixed([2, 1]), &[7.6], 1.02, [0.75, 2.9]),
                hole(Kind::Fixed([2, 1]), &[10.1], 1.02, [0.75, 2.9]),
                hole(Kind::Fixed([2, 1]), &[12.6], 1.02, [0.75, 2.9]),
                hole(Kind::Fixed([2, 1]), &[15.1], 1.02, [0.75, 2.9]),
                hole(Kind::Fixed([2, 1]), &[17.6], 1.02, [0.75, 2.9]),
                hole(Kind::Fixed([2, 1]), &[20.1], 1.02, [0.75, 2.9]),
                hole(Kind::Fixed([2, 1]), &[22.6], 1.02, [0.75, 2.9]),
                hole(Kind::Fixed([2, 1]), &[25.1], 1.02, [0.75, 2.9]),
                hole(Kind::Fixed([1, 1]), &[7.6], 1.02, [3.1, 3.9]),
                hole(Kind::Fixed([1, 1]), &[10.1], 1.02, [3.1, 3.9]),
                hole(Kind::Fixed([1, 1]), &[12.6], 1.02, [3.1, 3.9]),
                hole(Kind::Fixed([1, 1]), &[15.1], 1.02, [3.1, 3.9]),
                hole(Kind::Fixed([1, 1]), &[17.6], 1.02, [3.1, 3.9]),
                hole(Kind::Fixed([1, 1]), &[20.1], 1.02, [3.1, 3.9]),
                hole(Kind::Fixed([1, 1]), &[22.6], 1.02, [3.1, 3.9]),
                hole(Kind::Fixed([1, 1]), &[25.1], 1.02, [3.1, 3.9]),
                hole(Kind::Fixed([1, 1]), &[28.1], 0.8, [0.75, 2.9]),
                hole(Kind::Shop, &[30.6], 0.85, [0.0, 2.45]),
            ],
        ),
        (
            On::Right(32.6),
            &[
                sash(&[3.0, 6.4, 9.8, 13.2, 16.6], 0.55, [5.9, 8.4]).panes([2, 2]),
                sash(&[3.0, 6.4, 9.8, 13.2, 16.6], 0.55, [10.4, 12.8]).panes([2, 2]),
                sash(&[3.0, 6.4, 9.8, 13.2, 16.6], 0.55, [14.8, 17.1]).panes([2, 2]),
                sash(&[3.0, 6.4, 9.8, 13.2, 16.6], 0.55, [18.9, 21.0]).panes([2, 2]),
            ],
        ),
        (
            On::Back(20.2),
            &[
                sash(&[3.0, 6.6, 10.2, 13.8, 17.4, 21.0, 24.6, 28.2], 0.55, [10.4, 12.8]).panes([2, 2]),
                sash(&[3.0, 6.6, 10.2, 13.8, 17.4, 21.0, 24.6, 28.2], 0.55, [14.8, 17.1]).panes([2, 2]),
                sash(&[3.0, 6.6, 10.2, 13.8, 17.4, 21.0, 24.6, 28.2], 0.55, [18.9, 21.0]).panes([2, 2]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[[393.6, 164.8], [425.9, 164.8], [425.9, 185.8], [393.6, 185.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cherry_st_382",
    storeys: &[[0.0, 4.0]],
    trim: C(0x5a1f22),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 6.12, 3.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 3.0, 10.6, 17.2],
        }, // hall
        Section {
            level: 0,
            plan: [10.6, 3.0, 13.4, 17.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 17.2, 3.4, 20.2],
        }, // half
        Section {
            level: 0,
            plan: [3.4, 17.2, 6.8, 20.2],
        }, // half
        Section {
            level: 0,
            plan: [6.8, 17.2, 13.4, 20.2],
        }, // store
        Section {
            level: 0,
            plan: [6.12, 0.0, 32.6, 3.0],
        }, // empty
        Section {
            level: 0,
            plan: [13.4, 3.0, 32.6, 20.2],
        }, // empty
    ],
};

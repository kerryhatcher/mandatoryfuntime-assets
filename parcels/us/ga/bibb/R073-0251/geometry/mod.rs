//! 350 Second St: the Woodward, a hotel of nine rooms since 2023 in a brick shop building of the 19th century at the corner of Mulberry Street Lane, with its bar in the low part behind and a terrace under sails on the roof of that. The two shops next to it stand in the same row.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0251"],
    address: "350 Second St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Navy shop front, brown brick with low bands, windows, name board, planters, brick wall of the lane with its windows, door, signs and gooseneck lamps, terrace with rail and sails; orange brick and names of the shops beside it",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Rooms 1 to 5 on the ground floor and 6 to 9 upstairs with the steep stair, no lift, bar behind with a marble counter and a ceiling of wood",
            known: Known::Seen,
            from: "The hotel's own pages",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Rooms: grey-green, blue-grey and dark green walls, pale beds with tall curved head boards of blue, red and green velvet, curtains, lamps of many shades, painted mantels, black and white floors in the bathrooms with basins of pale marble",
            known: Known::Seen,
            from: "Photos and room list of the hotel's own pages, looked at only",
        },
        Evidence {
            what: "Where the walls, bathrooms, stair and doors are, as no plan of the hotel was found; the ground floor is given one low ceiling, though the rooms are higher; the terrace on the roof cannot be walked on",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(50.0, 76.0));

pub static HOME: Home = Home {
    at: [37.90, 66.20, 90.0],
    floor: 0.15,
    coat: Coat {
        wall: C(0x7d4a38),
        boards: None,
        base: C(0x6b4436),
        trim: C(0x39424f),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 9.2, 20.0], 10.2, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 20.0, 9.2, 29.7], 3.3, 0.0, Crown::Flat(0.0)),
        Part::new([9.2, 0.0, 20.9, 19.8], 9.9, 0.0, Crown::Flat(0.0)).ink(C(0xa4492f)),
        Part::new([14.6, 19.8, 20.9, 29.3], 4.1, 0.0, Crown::Flat(0.0)).ink(C(0xa4492f)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.0, 9.2], [-0.2, 3.95], 0.05, C(0x9e4d37)),
        Skin(On::Front(0.0), [0.0, 9.2], [3.3, 3.9], 0.1, C(0x9e4d37)),
        Skin(On::Front(0.0), [9.3, 15.9], [3.0, 3.9], 0.06, C(0x6f7780)),
        Skin(On::Front(0.0), [16.1, 20.8], [3.0, 3.9], 0.06, C(0x7e7a92)),
        Skin(On::Front(0.0), [9.3, 20.8], [-0.2, 0.62], 0.04, C(0x4e5257)),
        Skin(On::Front(0.0), [9.9, 14.4], [3.12, 3.75], 0.09, C(0x9e4d37)),
        Skin(On::Front(0.0), [16.6, 20.4], [3.12, 3.75], 0.09, C(0xd8d6de)),
        Skin(On::Left(0.0), [0.0, 20.0], [4.25, 4.4], 0.05, C(0x6d3f30)),
        Skin(On::Left(0.0), [0.0, 20.0], [-0.2, 0.75], 0.05, C(0x6d3f30)),
    ],

    lumps: &[
        ([-0.03, -0.28, 9.23, 0.0], 3.95, 4.12, C(0x9e4d37)),
        ([-0.05, -0.35, 20.92, 0.0], 8.75, 8.95, C(0xcfc8b8)),
        ([9.2, -0.4, 20.92, 0.0], 8.95, 9.25, C(0xe3ddcf)),
        ([0.0, -0.12, 9.2, 0.0], 4.5, 4.65, C(0xa39c8d)),
        ([0.0, -0.12, 20.9, 0.0], 7.75, 7.9, C(0x6d3f30)),
        ([9.3, -0.33, 9.5, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([9.85, -0.33, 10.05, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([10.4, -0.33, 10.6, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([10.95, -0.33, 11.15, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([11.5, -0.33, 11.7, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([12.05, -0.33, 12.25, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([12.6, -0.33, 12.8, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([13.15, -0.33, 13.35, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([13.7, -0.33, 13.9, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([14.25, -0.33, 14.45, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([14.8, -0.33, 15.0, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([15.35, -0.33, 15.55, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([15.9, -0.33, 16.1, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([16.45, -0.33, 16.65, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([17.0, -0.33, 17.2, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([17.55, -0.33, 17.75, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([18.1, -0.33, 18.3, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([18.65, -0.33, 18.85, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([19.2, -0.33, 19.4, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([19.75, -0.33, 19.95, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([20.3, -0.33, 20.5, -0.02], 8.6, 8.75, C(0xe3ddcf)),
        ([-0.72, 0.3, -0.08, 0.42], 4.6, 8.6, C(0x9e4d37)),
        ([0.9, -0.75, 3.5, -0.3], -0.1, 0.45, C(0x202428)),
        ([5.7, -0.75, 8.3, -0.3], -0.1, 0.45, C(0x202428)),
        ([1.0, -0.7, 3.4, -0.35], 0.45, 0.85, C(0x4c7a3a)),
        ([5.8, -0.7, 8.2, -0.35], 0.45, 0.85, C(0x4c7a3a)),
        ([-0.5, 12.3, -0.02, 12.75], 0.9, 1.7, C(0x8d9297)),
        ([-0.42, 12.8, -0.02, 13.1], 0.95, 1.6, C(0x9a9fa3)),
        ([-0.2, 20.0, -0.04, 20.2], -0.2, 3.5, C(0x3a2a24)),
        ([-0.45, 5.4, -0.05, 5.8], 4.35, 4.5, C(0x1b1c1f)),
        ([-0.45, 12.4, -0.05, 12.8], 4.35, 4.5, C(0x1b1c1f)),
        ([-0.45, 19.1, -0.05, 19.5], 4.35, 4.5, C(0x1b1c1f)),
        ([0.1, 20.2, 0.16, 29.6], 3.5, 3.55, C(0x1b1c1f)),
        ([0.1, 20.2, 0.16, 29.6], 4.35, 4.4, C(0x1b1c1f)),
        ([0.1, 29.55, 9.1, 29.6], 3.5, 3.55, C(0x1b1c1f)),
        ([0.1, 29.55, 9.1, 29.6], 4.35, 4.4, C(0x1b1c1f)),
        ([0.1, 20.2, 0.14, 20.24], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 20.5, 0.14, 20.54], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 20.8, 0.14, 20.84], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 21.1, 0.14, 21.14], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 21.4, 0.14, 21.44], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 21.7, 0.14, 21.74], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 22.0, 0.14, 22.04], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 22.3, 0.14, 22.34], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 22.6, 0.14, 22.64], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 22.9, 0.14, 22.94], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 23.2, 0.14, 23.24], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 23.5, 0.14, 23.54], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 23.8, 0.14, 23.84], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 24.1, 0.14, 24.14], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 24.4, 0.14, 24.44], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 24.7, 0.14, 24.74], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 25.0, 0.14, 25.04], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 25.3, 0.14, 25.34], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 25.6, 0.14, 25.64], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 25.9, 0.14, 25.94], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 26.2, 0.14, 26.24], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 26.5, 0.14, 26.54], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 26.8, 0.14, 26.84], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 27.1, 0.14, 27.14], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 27.4, 0.14, 27.44], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 27.7, 0.14, 27.74], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 28.0, 0.14, 28.04], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 28.3, 0.14, 28.34], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 28.6, 0.14, 28.64], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 28.9, 0.14, 28.94], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 29.2, 0.14, 29.24], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 29.5, 0.14, 29.54], 3.5, 4.35, C(0x1b1c1f)),
        ([0.1, 29.56, 0.14, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([0.4, 29.56, 0.44, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([0.7, 29.56, 0.74, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([1.0, 29.56, 1.04, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([1.3, 29.56, 1.34, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([1.6, 29.56, 1.64, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([1.9, 29.56, 1.94, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([2.2, 29.56, 2.24, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([2.5, 29.56, 2.54, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([2.8, 29.56, 2.84, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([3.1, 29.56, 3.14, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([3.4, 29.56, 3.44, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([3.7, 29.56, 3.74, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([4.0, 29.56, 4.04, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([4.3, 29.56, 4.34, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([4.6, 29.56, 4.64, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([4.9, 29.56, 4.94, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([5.2, 29.56, 5.24, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([5.5, 29.56, 5.54, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([5.8, 29.56, 5.84, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([6.1, 29.56, 6.14, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([6.4, 29.56, 6.44, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([6.7, 29.56, 6.74, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([7.0, 29.56, 7.04, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([7.3, 29.56, 7.34, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([7.6, 29.56, 7.64, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([7.9, 29.56, 7.94, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([8.2, 29.56, 8.24, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([8.5, 29.56, 8.54, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([8.8, 29.56, 8.84, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([9.1, 29.56, 9.14, 29.6], 3.5, 4.35, C(0x1b1c1f)),
        ([0.15, 21.0, 0.23, 21.08], 3.3, 6.6, C(0x3d4247)),
        ([0.15, 29.4, 0.23, 29.48], 3.3, 6.6, C(0x3d4247)),
        ([8.9, 21.0, 8.98, 21.08], 3.3, 6.6, C(0x3d4247)),
        ([8.9, 29.4, 8.98, 29.48], 3.3, 6.6, C(0x3d4247)),
        ([0.15, 25.2, 0.23, 25.28], 3.3, 6.6, C(0x3d4247)),
        ([8.9, 25.2, 8.98, 25.28], 3.3, 6.6, C(0x3d4247)),
        ([0.4, 21.3, 4.6, 25.0], 6.2, 6.24, C(0xe6e4de)),
        ([4.6, 25.3, 8.8, 29.2], 6.2, 6.24, C(0xe6e4de)),
        ([0.4, 25.4, 4.4, 29.2], 5.85, 5.89, C(0xdfddd6)),
        ([1.85, 22.85, 2.55, 23.55], 3.3, 4.02, C(0x2a3a30)),
        ([6.05, 23.05, 6.75, 23.75], 3.3, 4.02, C(0x2a3a30)),
        ([2.05, 27.05, 2.75, 27.75], 3.3, 4.02, C(0x2a3a30)),
        ([6.25, 27.05, 6.95, 27.75], 3.3, 4.02, C(0x2a3a30)),
    ],
    signs: &[
        Plate {
            on: On::Front(0.0),
            at: [12.15, 3.44],
            text: "CLAY CRICKET STUDIO",
            dot: 0.026,
            mat: Mat::Trim,
            board: Plank::None,
        },
        Plate {
            on: On::Front(0.0),
            at: [18.5, 3.44],
            text: "PEACH SKIP",
            dot: 0.026,
            mat: Mat::Purple,
            board: Plank::None,
        },
        Plate {
            on: On::Left(0.0),
            at: [10.0, 1.6],
            text: "CAFE",
            dot: 0.014,
            mat: Mat::Trim,
            board: Plank::Flat(0.5, 0.2, C(0x5a4632)),
        },
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[1.25, 3.45, 5.65, 7.85], 0.47, [4.95, 7.35]).panes([1, 1]),
                hole(
                    Kind::Fixed([1, 2]),
                    &[0.85, 1.9, 2.95, 6.35, 7.35, 8.35],
                    0.42,
                    [0.75, 3.15],
                ),
                hole(Kind::Glazed, &[4.6], 0.5, [0.0, 2.3]),
                hole(Kind::Fixed([1, 1]), &[4.6], 0.5, [2.45, 3.15]),
                sash(&[10.6, 12.8, 16.2, 18.6], 0.5, [4.95, 7.35]).panes([1, 1]),
                hole(Kind::Fixed([1, 1]), &[10.9, 13.2, 17.2, 19.4], 0.95, [0.7, 2.7]),
                hole(Kind::Shop, &[15.1], 0.5, [0.0, 2.2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[1.6, 4.0, 7.1, 9.4, 11.4, 13.9, 15.9, 18.2], 0.45, [4.95, 6.95]).panes([3, 2]),
                sash(&[3.0, 7.6, 15.15, 17.8], 0.48, [0.9, 2.95]).panes([1, 1]),
                hole(Kind::Door, &[13.55], 0.5, [0.0, 2.2]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[20.9, 23.4, 25.0, 26.6, 28.8], 0.36, [0.95, 2.35]).panes([2, 3])],
        ),
        (
            On::Back(29.7),
            &[
                hole(Kind::Glazed, &[2.4], 0.5, [0.0, 2.15]),
                hole(Kind::Door, &[6.8], 0.5, [0.0, 2.15]),
            ],
        ),
        (
            On::Back(20.0),
            &[
                hole(Kind::Glazed, &[2.2, 6.6], 0.5, [4.5, 6.75]),
                sash(&[5.25], 0.4, [4.95, 6.95]).panes([3, 2]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    porches: &[
        Porch {
            deck: [1.6, 29.7, 3.2, 30.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([2.4, 30.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.0, 29.7, 7.6, 30.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.8, 30.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[9.2, 19.8], [14.6, 19.8], [14.6, 29.3], [9.2, 29.3]])],
        lot: &[[37.0, 66.0], [67.6, 66.0], [67.6, 87.2], [37.0, 87.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "2nd_st_350",
    storeys: &[[0.0, 3.2], [4.5, 8.3]],
    trim: C(0x39424f),
    rooms: &[
        Section {
            level: 0,
            plan: [4.0, 0.0, 5.7, 13.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 0.0, 4.0, 4.6],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 4.6, 4.0, 6.4],
        }, // bath
        Section {
            level: 0,
            plan: [5.7, 0.0, 9.2, 6.0],
        }, // bed
        Section {
            level: 0,
            plan: [5.7, 6.0, 9.2, 8.2],
        }, // bath
        Section {
            level: 0,
            plan: [0.0, 6.4, 4.0, 8.9],
        }, // bed
        Section {
            level: 0,
            plan: [5.7, 8.2, 9.2, 10.2],
        }, // bath
        Section {
            level: 0,
            plan: [0.0, 8.9, 4.0, 14.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 15.9, 4.6, 20.0],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 14.4, 4.6, 15.9],
        }, // bath
        Section {
            level: 0,
            plan: [5.9, 13.0, 9.2, 18.4],
        }, // bed
        Section {
            level: 0,
            plan: [5.7, 10.2, 9.2, 13.0],
        }, // bath
        Section {
            level: 0,
            plan: [4.0, 13.0, 5.9, 14.4],
        }, // hall
        Section {
            level: 0,
            plan: [4.6, 14.4, 5.9, 20.0],
        }, // hall
        Section {
            level: 0,
            plan: [5.9, 18.4, 9.2, 20.0],
        }, // store
        Section {
            level: 0,
            plan: [0.0, 20.0, 9.2, 27.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 27.4, 1.6, 29.7],
        }, // half
        Section {
            level: 0,
            plan: [3.4, 27.4, 5.6, 29.7],
        }, // half
        Section {
            level: 0,
            plan: [1.6, 27.4, 3.4, 29.7],
        }, // hall
        Section {
            level: 0,
            plan: [5.6, 27.4, 9.2, 29.7],
        }, // store
        Section {
            level: 1,
            plan: [4.6, 9.0, 5.9, 20.0],
        }, // hall
        Section {
            level: 1,
            plan: [0.0, 7.9, 4.6, 13.0],
        }, // hall
        Section {
            level: 1,
            plan: [0.0, 0.0, 4.6, 6.3],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 6.3, 4.6, 7.9],
        }, // bath
        Section {
            level: 1,
            plan: [4.6, 0.0, 9.2, 5.0],
        }, // bed
        Section {
            level: 1,
            plan: [5.9, 5.0, 9.2, 9.0],
        }, // bath
        Section {
            level: 1,
            plan: [4.6, 5.0, 5.9, 9.0],
        }, // hall
        Section {
            level: 1,
            plan: [0.0, 14.8, 4.6, 20.0],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 13.0, 4.6, 14.8],
        }, // bath
        Section {
            level: 1,
            plan: [5.9, 14.0, 9.2, 20.0],
        }, // bed
        Section {
            level: 1,
            plan: [5.9, 11.6, 9.2, 14.0],
        }, // bath
        Section {
            level: 1,
            plan: [5.9, 9.0, 9.2, 11.6],
        }, // store
    ],
};

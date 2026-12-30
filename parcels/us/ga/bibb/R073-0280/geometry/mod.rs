//! 401 Cherry St: a narrow tower of tan brick on a cream stone base, seven storeys high, with flats above two shops with black awnings.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0280"],
    address: "401 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, cream base of two storeys, five pairs of windows on each floor, cornice, black awnings",
            known: Known::Seen,
            from: "Street View of November 2021, looked at only; photos of the letting agent",
        },
        Evidence {
            what: "A flat with one bedroom: living room with black leather, kitchen with dark cupboards and an island, bath, bedroom, window seats, wooden floors",
            known: Known::Seen,
            from: "Photos of the letting agent, looked at only",
        },
        Evidence {
            what: "Where the flat, the stair and the hall lie",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Where the flat lies in the building, the hall, the stair and the rooms on the ground floor. The lift is left out, and the other flats stay shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(341.0, 99.6), Vec2::new(341.0, 113.6)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(347.0, 122.0));

pub static HOME: Home = Home {
    at: [333.60, 132.30, 0.0],
    floor: -2.85,
    coat: Coat {
        wall: C(0xb39a6e),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xe9e2cf),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 19.9, 13.3], 27.3, 0.0, Crown::Flat(0.0)),
        Part::new([6.4, 13.3, 19.9, 33.7], 27.3, 0.0, Crown::Flat(0.0)),
        Part::new([6.4, 15.3, 12.6, 21.3], 30.2, 0.0, Crown::Flat(0.0)).on(27.3),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.0, 19.9], [-0.3, 8.7], 0.05, C(0xe6dcc4)),
        Skin(On::Right(19.9), [0.0, 33.7], [-0.3, 8.7], 0.05, C(0xe6dcc4)),
        Skin(On::Front(0.0), [0.0, 19.9], [8.7, 9.05], 0.12, C(0xe8dfc9)),
        Skin(On::Right(19.9), [0.0, 33.7], [8.7, 9.05], 0.12, C(0xe8dfc9)),
        Skin(On::Front(0.0), [0.0, 19.9], [23.2, 23.5], 0.1, C(0xe8dfc9)),
        Skin(On::Right(19.9), [0.0, 33.7], [23.2, 23.5], 0.1, C(0xe8dfc9)),
    ],
    lumps: &[
        ([-0.03, -0.45, 19.93, 0.0], 27.45, 27.9, C(0xe8dfc9)),
        ([-0.02, -0.23, 19.92, 0.0], 27.2, 27.45, C(0xe8dfc9)),
        ([19.9, 0.0, 20.35, 33.7], 27.45, 27.9, C(0xe8dfc9)),
        ([19.9, 0.0, 20.12, 33.7], 27.2, 27.45, C(0xe8dfc9)),
    ],
    awnings: &[
        Awning {
            on: On::Front(0.0),
            span: [0.4, 7.2],
            top: 4.3,
            down: 1.3,
            out: 1.5,
            edge: 0.22,
            ink: C(0x1b1c1f),
        },
        Awning {
            on: On::Front(0.0),
            span: [8.6, 11.3],
            top: 4.0,
            down: 1.0,
            out: 1.2,
            edge: 0.22,
            ink: C(0x1b1c1f),
        },
        Awning {
            on: On::Front(0.0),
            span: [12.6, 19.6],
            top: 4.3,
            down: 1.3,
            out: 1.5,
            edge: 0.22,
            ink: C(0x1b1c1f),
        },
    ],
    units: &[
        ([15.0, 18.0], 27.35),
        ([16.5, 18.0], 27.35),
        ([15.0, 24.0], 27.35),
        ([16.5, 24.0], 27.35),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(
                    &[1.7, 2.9, 5.53, 6.73, 9.36, 10.56, 13.19, 14.39, 17.02, 18.22],
                    0.5,
                    [5.95, 8.0],
                ),
                sash(
                    &[1.7, 2.9, 5.53, 6.73, 9.36, 10.56, 13.19, 14.39, 17.02, 18.22],
                    0.5,
                    [9.6, 11.65],
                ),
                sash(
                    &[1.7, 2.9, 5.53, 6.73, 9.36, 10.56, 13.19, 14.39, 17.02, 18.22],
                    0.5,
                    [13.25, 15.3],
                ),
                sash(
                    &[1.7, 2.9, 5.53, 6.73, 9.36, 10.56, 13.19, 14.39, 17.02, 18.22],
                    0.5,
                    [16.9, 18.95],
                ),
                sash(
                    &[1.7, 2.9, 5.53, 6.73, 9.36, 10.56, 13.19, 14.39, 17.02, 18.22],
                    0.5,
                    [20.55, 22.6],
                ),
                sash(
                    &[1.7, 2.9, 5.53, 6.73, 9.36, 10.56, 13.19, 14.39, 17.02, 18.22],
                    0.5,
                    [24.2, 26.25],
                ),
                hole(Kind::Shop, &[2.3], 0.9, [0.0, 2.4]),
                hole(Kind::Fixed([1, 1]), &[4.6], 0.9, [0.6, 3.2]),
                hole(Kind::Shop, &[9.95], 0.8, [0.0, 2.4]),
                hole(Kind::Fixed([1, 1]), &[14.3, 16.4], 0.9, [0.6, 3.2]),
                hole(Kind::Shop, &[18.4], 0.7, [0.0, 2.4]),
            ],
        ),
        (
            On::Right(19.9),
            &[
                sash(
                    &[
                        1.8, 3.0, 5.4, 6.6, 9.0, 10.2, 12.6, 13.8, 16.2, 17.4, 19.8, 21.0, 23.4, 24.6, 27.0, 28.2,
                        30.6, 31.8,
                    ],
                    0.5,
                    [5.95, 8.0],
                ),
                sash(
                    &[
                        1.8, 3.0, 5.4, 6.6, 9.0, 10.2, 12.6, 13.8, 16.2, 17.4, 19.8, 21.0, 23.4, 24.6, 27.0, 28.2,
                        30.6, 31.8,
                    ],
                    0.5,
                    [9.6, 11.65],
                ),
                sash(
                    &[
                        1.8, 3.0, 5.4, 6.6, 9.0, 10.2, 12.6, 13.8, 16.2, 17.4, 19.8, 21.0, 23.4, 24.6, 27.0, 28.2,
                        30.6, 31.8,
                    ],
                    0.5,
                    [13.25, 15.3],
                ),
                sash(
                    &[
                        1.8, 3.0, 5.4, 6.6, 9.0, 10.2, 12.6, 13.8, 16.2, 17.4, 19.8, 21.0, 23.4, 24.6, 27.0, 28.2,
                        30.6, 31.8,
                    ],
                    0.5,
                    [16.9, 18.95],
                ),
                sash(
                    &[
                        1.8, 3.0, 5.4, 6.6, 9.0, 10.2, 12.6, 13.8, 16.2, 17.4, 19.8, 21.0, 23.4, 24.6, 27.0, 28.2,
                        30.6, 31.8,
                    ],
                    0.5,
                    [20.55, 22.6],
                ),
                sash(
                    &[
                        1.8, 3.0, 5.4, 6.6, 9.0, 10.2, 12.6, 13.8, 16.2, 17.4, 19.8, 21.0, 23.4, 24.6, 27.0, 28.2,
                        30.6, 31.8,
                    ],
                    0.5,
                    [24.2, 26.25],
                ),
                hole(Kind::Fixed([2, 1]), &[4.0, 8.0, 12.0], 1.2, [0.7, 3.1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[2.4, 3.6, 7.9, 9.1], 0.5, [13.25, 15.3]),
                sash(&[2.4, 3.6, 7.9, 9.1], 0.5, [16.9, 18.95]),
                sash(&[2.4, 3.6, 7.9, 9.1], 0.5, [20.55, 22.6]),
                sash(&[2.4, 3.6, 7.9, 9.1], 0.5, [24.2, 26.25]),
            ],
        ),
        (
            On::Left(6.4),
            &[
                sash(&[24.5, 28.0, 31.5], 0.5, [5.95, 8.0]),
                sash(&[24.5, 28.0, 31.5], 0.5, [9.6, 11.65]),
                sash(&[24.5, 28.0, 31.5], 0.5, [13.25, 15.3]),
                sash(&[24.5, 28.0, 31.5], 0.5, [16.9, 18.95]),
                sash(&[24.5, 28.0, 31.5], 0.5, [20.55, 22.6]),
                sash(&[24.5, 28.0, 31.5], 0.5, [24.2, 26.25]),
            ],
        ),
        (
            On::Back(33.7),
            &[
                sash(&[8.9, 10.1, 12.6, 13.8, 16.3, 17.5], 0.5, [5.95, 8.0]),
                sash(&[8.9, 10.1, 12.6, 13.8, 16.3, 17.5], 0.5, [9.6, 11.65]),
                sash(&[8.9, 10.1, 12.6, 13.8, 16.3, 17.5], 0.5, [13.25, 15.3]),
                sash(&[8.9, 10.1, 12.6, 13.8, 16.3, 17.5], 0.5, [16.9, 18.95]),
                sash(&[8.9, 10.1, 12.6, 13.8, 16.3, 17.5], 0.5, [20.55, 22.6]),
                sash(&[8.9, 10.1, 12.6, 13.8, 16.3, 17.5], 0.5, [24.2, 26.25]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[[334.9, 97.7], [356.5, 97.7], [356.5, 130.1], [334.9, 130.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cherry_st_401",
    storeys: &[[0.0, 4.9], [5.3, 8.55]],
    trim: C(0xf0eee8),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 8.2, 13.3],
        }, // empty
        Section {
            level: 0,
            plan: [8.2, 0.0, 11.7, 13.3],
        }, // hall
        Section {
            level: 0,
            plan: [11.7, 0.0, 19.9, 13.3],
        }, // empty
        Section {
            level: 0,
            plan: [6.4, 13.3, 11.7, 24.0],
        }, // hall
        Section {
            level: 0,
            plan: [6.4, 24.0, 19.9, 33.7],
        }, // store
        Section {
            level: 0,
            plan: [11.7, 13.3, 19.9, 24.0],
        }, // office
        Section {
            level: 1,
            plan: [6.4, 13.3, 11.7, 24.0],
        }, // hall
        Section {
            level: 1,
            plan: [8.2, 9.6, 11.7, 13.3],
        }, // hall
        Section {
            level: 1,
            plan: [11.7, 0.0, 19.9, 6.0],
        }, // living
        Section {
            level: 1,
            plan: [11.7, 6.0, 19.9, 9.6],
        }, // kitchen
        Section {
            level: 1,
            plan: [11.7, 13.3, 19.9, 18.4],
        }, // bed
        Section {
            level: 1,
            plan: [11.7, 9.6, 14.0, 13.3],
        }, // hall
        Section {
            level: 1,
            plan: [14.0, 9.6, 19.9, 13.3],
        }, // bath
    ],
};

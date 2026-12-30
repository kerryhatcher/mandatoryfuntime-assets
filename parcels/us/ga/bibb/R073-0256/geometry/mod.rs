//! 396 Second St: a red brick block of three storeys with a rounded corner at Second and Cherry Streets, two blue-grey bays on its upper floors, a pale stone door between them and shops below.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0256"],
    address: "396 Second St",
    evidence: &[
        Evidence {
            what: "Plan, roof, rounded corner and machines on the roof",
            known: Known::Measured,
            from: "[(24.3, 1.75), (31.95, 1.75), (39.6, 1.75)]",
        },
        Evidence {
            what: "Brick, bays, cornice, windows, shop fronts, red band, dark green piers, door with its arched window above",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The bays have slanted sides, and are built with straight ones",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The front on Second Street and the inside of the bays' windows",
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
    also: &[Vec2::new(41.7, 120.3)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(55.0, 126.0));

pub static HOME: Home = Home {
    at: [37.70, 130.30, 0.0],
    floor: 0.04,
    coat: Coat {
        wall: C(0x9a4635),
        boards: None,
        base: C(0x6e3428),
        trim: C(0xeeeae0),
        shutter: C(0x2a302e),
        roof: C(0xe6e6e0),
        door: C(0x1e2224),
    },
    parts: &[
        Part::new([3.0, 0.0, 33.8, 11.0], 15.0, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 3.0, 3.0, 11.0], 15.0, 0.0, Crown::Flat(0.0)),
        Part::new([7.9, -0.95, 10.9, 0.2], 13.6, 0.12, Crown::Flat(0.0))
            .on(4.5)
            .ink(C(0xa9b8c8)),
        Part::new([27.4, -0.95, 30.4, 0.2], 13.6, 0.12, Crown::Flat(0.0))
            .on(4.5)
            .ink(C(0xa9b8c8)),
    ],
    skins: &[
        Skin(On::Front(0.0), [3.0, 33.8], [3.35, 4.05], 0.07, C(0xb23b2a)),
        Skin(On::Left(0.0), [3.0, 11.0], [3.35, 4.05], 0.07, C(0xb23b2a)),
        Skin(On::Front(0.0), [3.0, 33.8], [12.9, 13.1], 0.08, C(0xe6e0d2)),
        Skin(On::Left(0.0), [3.0, 11.0], [12.9, 13.1], 0.08, C(0xe6e0d2)),
    ],
    lumps: &[
        ([3.02, -0.1, 3.38, 0.0], -0.3, 3.35, C(0x26332d)),
        ([6.82, -0.1, 7.18, 0.0], -0.3, 3.35, C(0x26332d)),
        ([10.02, -0.1, 10.38, 0.0], -0.3, 3.35, C(0x26332d)),
        ([14.42, -0.1, 14.78, 0.0], -0.3, 3.35, C(0x26332d)),
        ([19.22, -0.1, 19.58, 0.0], -0.3, 3.35, C(0x26332d)),
        ([33.32, -0.1, 33.68, 0.0], -0.3, 3.35, C(0x26332d)),
        ([3.0, -0.45, 33.9, 0.0], 14.55, 15.0, C(0x9fb0ae)),
        ([3.0, -0.25, 33.85, 0.0], 14.1, 14.55, C(0xb9c4c0)),
        ([-0.45, 3.0, 0.0, 11.0], 14.55, 15.0, C(0x9fb0ae)),
        ([-0.25, 3.0, 0.0, 11.0], 14.1, 14.55, C(0xb9c4c0)),
        ([7.9, -0.99, 10.9, -0.95], 8.2, 9.1, C(0xf0eee6)),
        ([27.4, -0.99, 30.4, -0.95], 8.2, 9.1, C(0xf0eee6)),
    ],
    turrets: &[Turret {
        middle: [3.0, 3.0],
        r: 3.05,
        sides: 24,
        from: None,
        eaves: 15.0,
        peak: 15.0,
        windows: &[(20, [5.4, 7.5]), (22, [5.4, 7.5]), (20, [9.5, 11.6]), (22, [9.5, 11.6])],
    }],
    units: &[
        ([10.4, 8.6], 15.1),
        ([10.4, 7.2], 15.1),
        ([10.4, 5.8], 15.1),
        ([10.4, 4.4], 15.1),
        ([20.0, 8.6], 15.1),
        ([20.0, 7.2], 15.1),
        ([20.0, 5.8], 15.1),
        ([20.0, 4.4], 15.1),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[4.8, 13.4, 20.4, 24.4, 32.4], 0.52, [5.4, 7.5]),
                sash(&[4.8, 13.4, 20.4, 24.4, 32.4], 0.52, [9.5, 11.6]),
                hole(Kind::Arched(3), &[16.9], 0.85, [5.6, 7.6]),
                hole(Kind::Fixed([2, 1]), &[16.9], 0.7, [9.7, 11.5]),
                hole(Kind::Fixed([1, 1]), &[4.7, 12.3], 1.25, [0.75, 2.75]),
                hole(Kind::Fixed([1, 1]), &[8.5], 0.8, [0.75, 2.75]),
                hole(Kind::Entrance, &[16.9], 0.5, [0.0, 2.3]).head(Head::Pediment),
                hole(Kind::Fixed([2, 1]), &[22.0, 26.8, 31.4], 1.5, [0.6, 2.8]),
                hole(Kind::Shop, &[24.4], 0.75, [0.0, 2.35]),
                hole(Kind::Shop, &[29.1], 0.7, [0.0, 2.35]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.6, 8.2], 0.52, [5.4, 7.5]),
                sash(&[4.6, 8.2], 0.52, [9.5, 11.6]),
                hole(Kind::Fixed([2, 1]), &[8.4], 1.2, [0.6, 2.75]),
                hole(Kind::Shop, &[5.2], 0.8, [0.0, 2.35]),
            ],
        ),
        (
            On::Front(-0.95),
            &[
                hole(Kind::Fixed([1, 2]), &[9.4], 0.62, [5.3, 7.7]),
                hole(Kind::Fixed([1, 2]), &[9.4], 0.62, [9.4, 11.8]),
                hole(Kind::Fixed([1, 2]), &[28.9], 0.62, [5.3, 7.7]),
                hole(Kind::Fixed([1, 2]), &[28.9], 0.62, [9.4, 11.8]),
            ],
        ),
        (
            On::Left(7.9),
            &[
                hole(Kind::Fixed([1, 2]), &[-0.5], 0.27, [5.3, 7.7]),
                hole(Kind::Fixed([1, 2]), &[-0.5], 0.27, [9.4, 11.8]),
            ],
        ),
        (
            On::Right(10.9),
            &[
                hole(Kind::Fixed([1, 2]), &[-0.5], 0.27, [5.3, 7.7]),
                hole(Kind::Fixed([1, 2]), &[-0.5], 0.27, [9.4, 11.8]),
            ],
        ),
        (
            On::Left(27.4),
            &[
                hole(Kind::Fixed([1, 2]), &[-0.5], 0.27, [5.3, 7.7]),
                hole(Kind::Fixed([1, 2]), &[-0.5], 0.27, [9.4, 11.8]),
            ],
        ),
        (
            On::Right(30.4),
            &[
                hole(Kind::Fixed([1, 2]), &[-0.5], 0.27, [5.3, 7.7]),
                hole(Kind::Fixed([1, 2]), &[-0.5], 0.27, [9.4, 11.8]),
            ],
        ),
    ],
    yard: Yard {
        lot: &[[37.0, 119.9], [71.8, 119.9], [71.8, 130.6], [37.0, 130.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

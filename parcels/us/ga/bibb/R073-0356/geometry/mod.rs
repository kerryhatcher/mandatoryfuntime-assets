//! 532 and 544 Cherry St: the Apothecary Lofts at 532 and 544: two old shop buildings, long behind a metal front, joined to flats over shops with new brick fronts, a stone tablet, a gold awning, and a top storey that stands back.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0356", "R073-0355"],
    address: "532 and 544 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Both fronts and the wall on Second Street Lane: windows, tablet, awning, set-back storey",
            known: Known::Seen,
            from: "Drawings of 2024 in a county packet, of the work that was planned",
        },
        Evidence {
            what: "Shops at the front, lobby with its stair, hall along the east wall and six flats on the ground floor, each with kitchen, bath and bedroom",
            known: Known::Seen,
            from: "First floor plan of 2024 in a county packet",
        },
        Evidence {
            what: "That it was built as drawn: only the new white roof could be seen, in the county aerial photo of 2025",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The two stairs, the trash room and the flats above are left out, and flats 105 and 106 are drawn as one",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(118.0, 190.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(110.0, 190.0));

pub static HOME: Home = Home {
    at: [121.40, 165.60, 180.0],
    floor: -1.15,
    coat: Coat {
        wall: C(0x9a5a4c),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xd9cfc0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 7.2, 37.4], 11.1, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 37.4, 7.2, 52.0], 4.9, 0.0, Crown::Flat(0.0)),
        Part::new([7.2, 0.0, 15.6, 4.6], 12.35, 0.0, Crown::Flat(0.0)),
        Part::new([7.2, 4.6, 15.6, 52.0], 15.0, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [7.2, 15.6], [-0.3, 11.9], 0.04, C(0xb77f72)),
        Skin(On::Front(0.0), [0.3, 6.9], [4.1, 5.2], 0.08, C(0xc9a99c)),
        Skin(On::Front(0.0), [0.9, 6.3], [5.65, 8.85], 0.05, C(0x7d463b)),
        Skin(On::Front(4.6), [7.2, 15.6], [12.35, 15.0], 0.03, C(0x5b4440)),
    ],
    lumps: &[
        ([-0.02, -0.2, 7.2, 0.25], 11.1, 11.6, C(0x8a4e42)),
        ([-0.02, -0.28, 7.2, 0.0], 11.35, 11.6, C(0xd9cfc0)),
        ([2.9, -0.12, 4.3, 0.0], 9.6, 10.1, C(0xe3dccd)),
        ([7.2, -0.25, 15.62, 0.25], 12.35, 12.9, C(0xb77f72)),
        ([7.2, -0.35, 15.62, 0.0], 12.65, 12.9, C(0xd9cfc0)),
        ([7.2, 4.35, 15.62, 4.6], 14.7, 15.2, C(0xd9cfc0)),
        ([7.22, -0.14, 7.7, 0.0], -0.3, 12.3, C(0xb77f72)),
        ([15.1, -0.14, 15.6, 0.0], -0.3, 12.3, C(0xb77f72)),
    ],
    awnings: &[Awning {
        on: On::Front(0.0),
        span: [7.9, 14.9],
        top: 4.6,
        down: 0.9,
        out: 1.2,
        edge: 0.22,
        ink: C(0xc6a23c),
    }],
    units: &[
        ([3.0, 20.0], 11.2),
        ([5.0, 20.0], 11.2),
        ([10.0, 20.0], 15.1),
        ([12.0, 20.0], 15.1),
        ([10.0, 34.0], 15.1),
        ([12.0, 34.0], 15.1),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([2, 2]), &[2.0, 3.6, 5.2], 0.72, [5.9, 8.6]),
                hole(Kind::Glazed, &[1.4], 0.5, [0.0, 2.4]),
                hole(Kind::Fixed([2, 1]), &[5.8], 0.85, [0.5, 3.0]),
                hole(Kind::Shop, &[3.6], 0.9, [0.0, 2.5]),
                hole(Kind::Fixed([2, 1]), &[3.6], 0.9, [2.65, 3.0]),
                sash(&[9.2, 11.4, 13.6], 0.62, [5.9, 8.7]).panes([2, 2]),
                hole(Kind::Fixed([2, 1]), &[9.0, 13.8], 1.0, [0.5, 3.0]),
                hole(Kind::Shop, &[11.4], 0.9, [0.0, 2.5]),
            ],
        ),
        (
            On::Front(4.6),
            &[hole(Kind::Fixed([1, 1]), &[9.4, 11.4, 13.4], 0.6, [12.7, 14.3])],
        ),
        (
            On::Right(15.6),
            &[
                sash(&[9.0, 14.4, 18.0, 25.6, 31.0, 39.0], 0.52, [5.5, 7.6]).panes([1, 2]),
                sash(&[9.0, 14.4, 18.0, 25.6, 31.0, 39.0], 0.52, [9.6, 11.7]).panes([1, 2]),
                sash(&[9.0, 14.4, 18.0, 24.6, 31.0], 0.52, [1.1, 3.2]).panes([1, 2]),
                hole(Kind::Door, &[35.7], 0.48, [0.0, 2.15]),
                sash(&[39.6], 0.52, [1.1, 3.2]).panes([1, 2]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[[106.0, 166.0], [121.6, 166.0], [121.6, 217.6], [106.0, 217.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cherry_st_544",
    storeys: &[[0.0, 4.3]],
    trim: C(0xf0eee8),
    rooms: &[
        Section {
            level: 0,
            plan: [7.2, 0.0, 15.6, 11.6],
        }, // shop
        Section {
            level: 0,
            plan: [2.47, 0.0, 7.2, 11.6],
        }, // shop
        Section {
            level: 0,
            plan: [0.0, 0.0, 2.47, 6.2],
        }, // waiting
        Section {
            level: 0,
            plan: [0.0, 6.2, 2.47, 37.4],
        }, // hall
        Section {
            level: 0,
            plan: [2.47, 11.6, 7.2, 17.2],
        }, // living
        Section {
            level: 0,
            plan: [7.2, 11.6, 9.3, 17.2],
        }, // hall
        Section {
            level: 0,
            plan: [9.3, 11.6, 15.6, 15.15],
        }, // bed
        Section {
            level: 0,
            plan: [9.3, 15.15, 15.6, 17.2],
        }, // bath
        Section {
            level: 0,
            plan: [2.47, 17.2, 7.2, 22.8],
        }, // living
        Section {
            level: 0,
            plan: [7.2, 17.2, 9.3, 22.8],
        }, // hall
        Section {
            level: 0,
            plan: [9.3, 17.2, 15.6, 20.5],
        }, // bed
        Section {
            level: 0,
            plan: [9.3, 20.5, 15.6, 22.8],
        }, // bath
        Section {
            level: 0,
            plan: [2.47, 22.8, 7.2, 28.4],
        }, // living
        Section {
            level: 0,
            plan: [7.2, 22.8, 9.3, 28.4],
        }, // hall
        Section {
            level: 0,
            plan: [9.3, 22.8, 15.6, 26.1],
        }, // bed
        Section {
            level: 0,
            plan: [9.3, 26.1, 15.6, 28.4],
        }, // bath
        Section {
            level: 0,
            plan: [2.47, 28.4, 7.2, 34.0],
        }, // living
        Section {
            level: 0,
            plan: [7.2, 28.4, 9.3, 34.0],
        }, // hall
        Section {
            level: 0,
            plan: [9.3, 28.4, 15.6, 31.7],
        }, // bed
        Section {
            level: 0,
            plan: [9.3, 31.7, 15.6, 34.0],
        }, // bath
        Section {
            level: 0,
            plan: [2.47, 34.0, 7.2, 37.4],
        }, // hall
        Section {
            level: 0,
            plan: [7.2, 34.0, 15.6, 37.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 37.4, 7.2, 52.0],
        }, // living
        Section {
            level: 0,
            plan: [7.2, 37.4, 9.3, 52.0],
        }, // hall
        Section {
            level: 0,
            plan: [9.3, 37.4, 15.6, 42.4],
        }, // bed
        Section {
            level: 0,
            plan: [9.3, 42.4, 15.6, 45.0],
        }, // bath
        Section {
            level: 0,
            plan: [9.3, 45.0, 15.6, 52.0],
        }, // store
    ],
};

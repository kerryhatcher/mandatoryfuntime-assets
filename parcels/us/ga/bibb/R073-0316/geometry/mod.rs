//! 370 Cherry St: the I. Kessler building of 1919: four storeys of tan brick with a pub on the ground floor, its black and gold front, and an iron fire escape.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0316"],
    address: "370 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Black and gold shop front, yellow brick band with the name stone, tan brick, windows, fire escape, wooden tables on the pavement",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only; Planning and zoning packet of Macon-Bibb County of October 2026",
        },
        Evidence {
            what: "Stage in the front corner, bar in the shape of an L, tables on a raised floor, stair, toilets, kitchen and stores behind",
            known: Known::Seen,
            from: "Plan for the kitchen of 2019 in a county packet",
        },
        Evidence {
            what: "The door stands back between slanted windows; here it is flush",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The stair up, the floors above and the raised floor along the west wall are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(423.9, 167.6)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(427.0, 182.0));

pub static HOME: Home = Home {
    at: [432.00, 164.60, 180.0],
    floor: -3.55,
    coat: Coat {
        wall: C(0xb39d74),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xeeeae0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 11.1, 22.0], 16.85, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 22.0, 11.1, 35.6], 16.85, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.0, 11.1], [-0.3, 4.2], 0.04, C(0x1b1c1f)),
        Skin(On::Front(0.0), [0.35, 10.75], [4.35, 5.3], 0.05, C(0xc8a65a)),
    ],

    lumps: &[
        ([-0.03, -0.3, 11.13, 0.0], 16.6, 16.95, C(0xb39d74)),
        ([-0.02, -0.15, 11.12, 0.0], 16.35, 16.6, C(0xb39d74)),
        ([4.6, -0.07, 6.5, 0.0], 4.5, 5.15, C(0xd8d5cc)),
        ([1.05, -0.09, 1.19, 0.0], 0.0, 4.0, C(0xc99b2e)),
        ([2.55, -0.09, 2.69, 0.0], 0.0, 4.0, C(0xc99b2e)),
        ([4.33, -0.09, 4.47, 0.0], 0.0, 4.0, C(0xc99b2e)),
        ([6.63, -0.09, 6.77, 0.0], 0.0, 4.0, C(0xc99b2e)),
        ([8.4, -0.09, 8.54, 0.0], 0.0, 4.0, C(0xc99b2e)),
        ([9.91, -0.09, 10.05, 0.0], 0.0, 4.0, C(0xc99b2e)),
        ([1.05, -0.1, 10.05, 0.0], 3.0, 3.15, C(0xc99b2e)),
        ([1.05, -0.1, 10.05, 0.0], 3.95, 4.1, C(0xc99b2e)),
        ([0.5, -1.15, 3.5, -0.03], 6.3, 6.36, C(0x204e46)),
        ([0.5, -1.15, 3.5, -0.03], 9.9, 9.96, C(0x204e46)),
        ([0.5, -1.15, 3.5, -0.03], 13.4, 13.46, C(0x204e46)),
        ([0.5, -1.15, 3.5, -1.1], 6.36, 7.3, C(0x204e46)),
        ([0.5, -1.15, 3.5, -1.1], 9.96, 10.9, C(0x204e46)),
        ([0.5, -1.15, 3.5, -1.1], 13.46, 14.4, C(0x204e46)),
        ([0.9, -0.75, 1.0, -0.65], 6.3, 13.4, C(0x204e46)),
        ([1.5, -0.75, 1.6, -0.65], 6.3, 13.4, C(0x204e46)),
    ],
    // The stone stands 7 cm proud. The unframed plate adds 6 cm to its reference plane.
    signs: &[Plate {
        on: On::Front(-0.02),
        at: [5.55, 4.82],
        text: "KESSLER 1919",
        dot: 0.024,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    units: &[([5.0, 30.0], 16.95), ([7.0, 30.0], 16.95)],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[1.35, 2.6, 5.0, 6.2, 8.5, 9.7], 0.52, [6.6, 8.7]),
                sash(&[1.35, 2.6, 5.0, 6.2, 8.5, 9.7], 0.52, [10.2, 12.3]),
                sash(&[1.35, 2.6, 5.0, 6.2, 8.5, 9.7], 0.52, [13.7, 15.7]),
                hole(Kind::Fixed([1, 1]), &[1.9, 3.35, 7.75, 9.2], 0.66, [0.75, 2.95]),
                hole(Kind::Shop, &[5.55], 0.95, [0.0, 2.35]),
                hole(
                    Kind::Fixed([1, 1]),
                    &[1.9, 3.35, 4.85, 6.25, 7.75, 9.2],
                    0.62,
                    [3.2, 3.9],
                ),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[5.0, 9.5, 14.0, 18.5], 0.5, [10.2, 12.3]),
                sash(&[5.0, 9.5, 14.0, 18.5], 0.5, [13.7, 15.7]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[[425.7, 165.1], [436.5, 165.1], [436.5, 200.4], [425.7, 200.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cherry_st_370",
    storeys: &[[0.0, 4.4]],
    trim: C(0x2b2622),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 11.1, 11.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 11.6, 4.7, 15.6],
        }, // hall
        Section {
            level: 0,
            plan: [4.7, 11.6, 11.1, 19.4],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.0, 15.6, 3.2, 17.5],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 17.5, 3.2, 19.4],
        }, // half
        Section {
            level: 0,
            plan: [3.2, 15.6, 4.7, 19.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 19.4, 11.1, 22.0],
        }, // store
    ],
};

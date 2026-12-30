//! 360 First St: the Youth and Adult Education Building of First Presbyterian Church, of 1968: tan stucco with a gable, tall arched windows and a small rose window to First Street, and a passage over the lane to the church's hall.
//!
//! Sources are in `notes/first-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0172"],
    address: "360 First St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco front with its gable, arched and square windows, rose window, small arch; stone blocks on the lane, passage over it and the door under it",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The gates in the lane",
            known: Known::Seen,
            from: "Planning and zoning packet of Macon-Bibb County of September 2026",
        },
        Evidence {
            what: "How the windows go on along the lane, and the arch at the corner, which leads to a ramp and here is a window",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-115.0, 73.0), true);

pub static HOME: Home = Home {
    at: [-145.60, 65.00, 90.0],
    floor: 0.55,
    coat: Coat {
        wall: C(0xb7a48c),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xefece2),
        shutter: C(0x2a302e),
        roof: C(0x5e6062),
        door: C(0xd9d8d2),
    },
    parts: &[
        Part::new([0.0, 0.6, 15.9, 3.4], 12.3, 0.0, Crown::Flat(0.0)),
        Part::new([2.6, 0.0, 13.3, 3.4], 13.0, 0.0, Crown::Deep(15.6)),
        Part::new([6.9, 3.4, 15.9, 23.5], 15.5, 0.0, Crown::Flat(0.0)),
        Part::new([1.0, 3.4, 6.9, 23.5], 12.4, 0.0, Crown::Shed(On::Right(0.0), 15.1)),
        Part::new([-0.5, 23.5, 15.9, 57.6], 15.4, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[Skin(On::Left(-0.5), [23.5, 57.6], [-1.8, 2.9], 0.06, C(0xb9b1a4))],
    lumps: &[
        ([4.2, -0.14, 6.2, 0.0], 0.75, 0.97, C(0xc6b59e)),
        ([4.2, -0.14, 6.2, 0.0], 4.55, 4.77, C(0xc6b59e)),
        ([4.2, -0.14, 6.2, 0.0], 8.5, 8.72, C(0xc6b59e)),
        ([9.65, -0.14, 11.65, 0.0], 0.75, 0.97, C(0xc6b59e)),
        ([9.65, -0.14, 11.65, 0.0], 4.55, 4.77, C(0xc6b59e)),
        ([9.65, -0.14, 11.65, 0.0], 8.5, 8.72, C(0xc6b59e)),
        ([4.2, -0.1, 4.4, 0.0], 1.0, 10.0, C(0xc6b59e)),
        ([6.0, -0.1, 6.2, 0.0], 1.0, 10.0, C(0xc6b59e)),
        ([9.65, -0.1, 9.85, 0.0], 1.0, 10.0, C(0xc6b59e)),
        ([11.45, -0.1, 11.65, 0.0], 1.0, 10.0, C(0xc6b59e)),
        ([-4.2, 37.6, -0.5, 48.4], 3.6, 7.0, C(0xb7a48c)),
        ([-4.2, 37.3, -3.6, 37.6], -1.6, 3.6, C(0xb7a48c)),
        ([-0.12, 24.0, -0.5, 38.0], 2.9, 3.1, C(0xb7a48c)),
    ],
    units: &[
        ([2.4, 54.4], 15.45),
        ([12.4, 52.9], 15.45),
        ([12.4, 54.8], 15.45),
        ([6.8, 52.8], 15.45),
        ([12.6, 33.4], 15.45),
        ([12.6, 39.0], 15.45),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([2, 2]), &[5.2, 10.65], 0.78, [1.0, 3.2]),
                hole(Kind::Fixed([2, 2]), &[5.2, 10.65], 0.78, [4.8, 6.8]),
                hole(Kind::Arched(4), &[5.2, 10.65], 0.72, [8.75, 10.3]),
                hole(Kind::Fixed([2, 2]), &[7.95], 0.55, [13.1, 14.1]),
            ],
        ),
        (
            On::Front(0.6),
            &[
                sash(&[1.6, 14.6], 0.42, [4.8, 6.8]),
                sash(&[1.6, 14.6], 0.42, [8.7, 10.3]),
                sash(&[14.6], 0.42, [1.0, 3.2]),
                hole(Kind::Arched(0), &[1.5], 0.8, [0.0, 2.3]),
            ],
        ),
        (
            On::Left(1.0),
            &[
                hole(Kind::Fixed([2, 2]), &[6.0, 9.4, 12.8, 16.2, 19.6], 0.7, [4.8, 6.4]),
                hole(Kind::Fixed([2, 2]), &[6.0, 9.4, 12.8, 16.2, 19.6], 0.7, [8.7, 10.3]),
                hole(Kind::Fixed([2, 1]), &[7.0, 13.0, 19.0], 0.6, [1.0, 2.0]),
            ],
        ),
        (
            On::Left(-0.5),
            &[
                hole(Kind::Fixed([2, 2]), &[26.0, 29.4, 32.8, 51.0, 54.5], 0.7, [4.6, 6.2]),
                hole(
                    Kind::Fixed([2, 2]),
                    &[26.0, 29.4, 32.8, 36.2, 39.6, 43.0, 46.4, 49.8, 53.2],
                    0.7,
                    [8.5, 10.1],
                ),
                hole(
                    Kind::Fixed([2, 2]),
                    &[26.0, 29.4, 32.8, 36.2, 39.6, 43.0, 46.4, 49.8, 53.2],
                    0.7,
                    [12.0, 13.4],
                ),
                hole(Kind::Fixed([2, 1]), &[27.0, 31.0, 35.0, 50.0], 0.7, [0.6, 1.7]),
                hole(Kind::Shop, &[42.6], 0.95, [-1.3, 0.9]),
                hole(Kind::Garage, &[53.4], 1.3, [-1.6, 0.8]),
            ],
        ),
        (
            On::Back(57.6),
            &[
                hole(Kind::Fixed([2, 2]), &[2.0, 6.0, 10.0, 14.0], 0.7, [4.6, 6.2]),
                hole(Kind::Fixed([2, 2]), &[2.0, 6.0, 10.0, 14.0], 0.7, [8.5, 10.1]),
            ],
        ),
    ],
    yard: Yard {
        lot: &[[-146.5, 64.5], [-85.0, 64.5], [-85.0, 81.0], [-146.5, 81.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

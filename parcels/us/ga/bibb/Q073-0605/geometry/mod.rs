//! 1345 Hardeman Ave: four storeys of flats for students, built in 2015, in stretches of tan brick, grey boards, blue-grey and silver metal, with strips of orange beside the balconies, a tower of glass at the corner, a terrace on the roof and a deck for cars between the wings.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0605"],
    address: "1345 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cladding, orange strips, tower with its windows, canopies, brick wall with a fence of black metal, courtyard, terrace",
            known: Known::Seen,
            from: "Photos of a letting site, looked at only",
        },
        Evidence {
            what: "Roofs, machines, car deck, car court and entrances",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Corner silver-panel tower at Hardeman and Arlington, dark brick ground piers, cantilevered metal canopies, orange accent bays, blank marquee cabinet and monument plinth",
            known: Known::Seen,
            from: "Ground-level walk photos of December 2026",
        },
        Evidence {
            what: "Exact cladding breaks and window count on the west and north wings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The club room with a bar, the gym, plank floors, ceiling fans, open kitchens with dark cupboards and a laundry",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos and listings tell of a club room with a bar, a gym, study rooms, a laundry and flats with a bath to each bedroom, but no plan was found, so where they lie is our own. Only a part of the ground floor is built",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1177.8, 488.1), Vec2::new(-1106.2, 424.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1099.4, 481.0));

pub static HOME: Home = Home {
    at: [-1154.29, 515.26, -16.0],
    floor: 28.59,
    coat: Coat {
        wall: C(0x8a8f93),
        boards: Some(0.2),
        base: C(0xb1906f),
        trim: C(0xf0f0ee),
        shutter: C(0x2a302e),
        roof: C(0xe6e6e3),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 0.0, 36.0, 18.4], 11.6, 0.12, Crown::Flat(0.0)),
        Part::new([36.0, 0.0, 96.2, 18.4], 14.8, 0.12, Crown::Flat(0.0)),
        Part::new([78.0, 18.4, 95.0, 82.0], 14.76, 0.12, Crown::Flat(0.0)),
        Part::new([-26.6, -1.3, -10.3, 54.6], 11.0, 0.12, Crown::Flat(0.0)),
        Part::new([-10.3, 46.3, 5.0, 61.5], 10.96, 0.12, Crown::Flat(0.0)),
    ],
    // Strips of orange beside the balconies, the Hardeman/Arlington silver-panel corner tower,
    // cantilevered steel storefront canopies, blank marquee sign housing and blank monument plinth
    // (commercial brand lettering lives in the private appearance layer).
    lumps: &[
        // Orange vertical accent bays along Hardeman Ave.
        ([0.4, -0.35, 3.2, 0.0], -0.7, 12.2, C(0xd8662c)),
        ([33.4, -0.35, 36.0, 0.0], -0.7, 12.2, C(0xd8662c)),
        ([60.0, -0.35, 62.6, 0.0], -0.7, 15.4, C(0xd8662c)),
        ([85.6, -0.35, 89.0, 0.0], -0.7, 15.4, C(0xd8662c)),
        ([-26.9, -1.65, -21.5, -1.3], -3.0, 12.4, C(0xd9dcde)),
        ([-20.6, -1.6, -18.4, -1.3], -3.0, 11.8, C(0xd8662c)),
        // Silver-white paneled corner tower cladding at Hardeman & Arlington (u = 89.4..96.4, v = -0.15..6.4).
        ([89.4, -0.15, 96.35, 0.05], 3.3, 15.35, C(0xe2e5e8)),
        ([96.15, -0.15, 96.38, 6.4], 3.3, 15.35, C(0xe2e5e8)),
        // Dark-grey corrugated metal spandrel bands wrapping the corner tower between curtain-window tiers.
        ([89.8, -0.22, 96.42, 0.02], 3.35, 4.15, C(0xb8bec4)),
        ([89.8, -0.22, 96.42, 0.02], 6.85, 7.65, C(0xb8bec4)),
        ([89.8, -0.22, 96.42, 0.02], 10.45, 11.25, C(0xb8bec4)),
        ([96.18, -0.22, 96.44, 6.1], 3.35, 4.15, C(0xb8bec4)),
        ([96.18, -0.22, 96.44, 6.1], 6.85, 7.65, C(0xb8bec4)),
        ([96.18, -0.22, 96.44, 6.1], 10.45, 11.25, C(0xb8bec4)),
        // Corner tower ground-floor silver corner pilasters and dark charcoal storefront mullion bays.
        ([89.4, -0.18, 90.6, 0.05], -0.4, 3.3, C(0xe0e3e6)),
        ([95.2, -0.18, 96.38, 1.0], -0.4, 3.3, C(0xe0e3e6)),
        ([96.18, 5.2, 96.40, 6.4], -0.4, 3.3, C(0xe0e3e6)),
        // Dark red-brown brick ground-floor piers along the east retail frontage.
        ([96.18, 6.4, 96.36, 24.5], -0.4, 3.35, C(0x6e3a2d)),
        // Cantilevered dark-grey steel corner canopy wrapping the corner storefront and east retail entry.
        ([89.3, -2.05, 98.25, 0.15], 3.22, 3.56, C(0x52575e)),
        ([96.15, 0.15, 98.35, 6.4], 3.22, 3.56, C(0x52575e)),
        // Long east-side retail canopy supported on steel pipe posts along the driveway walk.
        ([96.15, 6.8, 98.35, 22.8], 3.18, 3.46, C(0x5a5f66)),
        ([98.05, 11.2, 98.20, 11.35], -0.3, 3.2, C(0xa5abb2)),
        ([98.05, 16.8, 98.20, 16.95], -0.3, 3.2, C(0xa5abb2)),
        ([98.05, 22.4, 98.20, 22.55], -0.3, 3.2, C(0xa5abb2)),
        // Blank architectural marquee sign cabinet projecting from the east corner pilaster (unbranded in public).
        ([96.35, 5.72, 96.90, 5.82], 4.15, 4.24, C(0x7e838a)),
        ([96.35, 5.72, 96.90, 5.82], 5.85, 5.94, C(0x7e838a)),
        ([96.88, 5.62, 97.68, 5.92], 3.92, 6.18, C(0x232528)),
        ([96.94, 5.59, 97.62, 5.95], 3.98, 6.12, C(0xedeae2)),
        // Blank architectural monument pylon plinth at the Hardeman & Arlington entrance (unbranded in public).
        ([98.5, -4.3, 100.9, -2.9], -0.8, 0.35, C(0x9a7554)),
        ([98.7, -4.15, 99.45, -3.15], 0.35, 3.15, C(0xcfd1d2)),
        ([98.7, -4.15, 100.65, -3.15], 2.25, 3.15, C(0xcfd1d2)),
        ([99.45, -4.02, 100.55, -3.28], 0.35, 2.25, C(0xaeb2b6)),
        ([98.48, -4.22, 99.32, -3.08], 0.95, 2.05, C(0xdadcd8)),
        ([99.42, -4.08, 100.68, -3.22], 1.62, 2.12, C(0xe5e6e3)),
        ([99.42, -4.08, 100.68, -3.22], 0.65, 1.48, C(0xd6d8d5)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(
                    &[2.0, 6.0, 10.0, 14.0, 18.0, 22.0, 26.0, 30.0, 34.0],
                    0.46,
                    [0.65, 2.52],
                )
                .panes([2, 1]),
                sash(&[2.0, 6.0, 10.0, 14.0, 18.0, 22.0, 26.0, 30.0, 34.0], 0.46, [3.67, 5.4]).panes([2, 1]),
                sash(
                    &[2.0, 6.0, 10.0, 14.0, 18.0, 22.0, 26.0, 30.0, 34.0],
                    0.46,
                    [6.55, 8.28],
                )
                .panes([2, 1]),
                sash(
                    &[2.0, 6.0, 10.0, 14.0, 18.0, 22.0, 26.0, 30.0, 34.0],
                    0.46,
                    [9.43, 11.15],
                )
                .panes([2, 1]),
            ],
        ),
        (
            On::Back(18.4),
            &[
                sash(&[3.0, 9.0, 15.0, 21.0, 27.0, 33.0], 0.46, [0.65, 2.52]).panes([2, 1]),
                sash(&[3.0, 9.0, 15.0, 21.0, 27.0, 33.0], 0.46, [3.67, 5.4]).panes([2, 1]),
                sash(&[3.0, 9.0, 15.0, 21.0, 27.0, 33.0], 0.46, [6.55, 8.28]).panes([2, 1]),
                sash(&[3.0, 9.0, 15.0, 21.0, 27.0, 33.0], 0.46, [9.43, 11.15]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[2.3, 6.9, 11.5, 16.1], 0.46, [0.65, 2.52]).panes([2, 1]),
                sash(&[2.3, 6.9, 11.5, 16.1], 0.46, [3.67, 5.4]).panes([2, 1]),
                sash(&[2.3, 6.9, 11.5, 16.1], 0.46, [6.55, 8.28]).panes([2, 1]),
                sash(&[2.3, 6.9, 11.5, 16.1], 0.46, [9.43, 11.15]).panes([2, 1]),
            ],
        ),
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[44.0], 0.48, [0.0, 2.15]),
                sash(
                    &[39.34, 46.03, 52.72, 59.41, 66.1, 72.79, 79.48, 86.17, 92.86],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([2, 1]),
                sash(
                    &[39.34, 46.03, 52.72, 59.41, 66.1, 72.79, 79.48, 86.17, 92.86],
                    0.46,
                    [4.48, 6.43],
                )
                .panes([2, 1]),
                sash(
                    &[39.34, 46.03, 52.72, 59.41, 66.1, 72.79, 79.48, 86.17, 92.86],
                    0.46,
                    [8.15, 10.1],
                )
                .panes([2, 1]),
                sash(
                    &[39.34, 46.03, 52.72, 59.41, 66.1, 72.79, 79.48, 86.17, 92.86],
                    0.46,
                    [11.83, 13.78],
                )
                .panes([2, 1]),
            ],
        ),
        (
            On::Back(18.4),
            &[
                sash(&[39.48, 46.45, 53.42, 60.38, 67.35, 74.32], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[39.48, 46.45, 53.42, 60.38, 67.35, 74.32], 0.46, [4.48, 6.43]).panes([2, 1]),
                sash(&[39.48, 46.45, 53.42, 60.38, 67.35, 74.32], 0.46, [8.15, 10.1]).panes([2, 1]),
                sash(&[39.48, 46.45, 53.42, 60.38, 67.35, 74.32], 0.46, [11.83, 13.78]).panes([2, 1]),
            ],
        ),
        (
            On::Left(36.0),
            &[sash(&[1.53, 4.6, 7.67, 10.73, 13.8, 16.87], 0.46, [11.83, 13.78]).panes([2, 1])],
        ),
        (
            On::Right(96.2),
            &[
                hole(Kind::Shop, &[2.9, 8.6], 1.45, [0.0, 3.05]),
                sash(&[13.4, 16.4], 0.68, [0.65, 2.75]).panes([2, 1]),
                sash(&[2.3, 6.9, 11.5, 16.1], 0.72, [4.35, 6.65]).panes([2, 1]),
                sash(&[2.3, 6.9, 11.5, 16.1], 0.72, [7.95, 10.25]).panes([2, 1]),
                sash(&[2.3, 6.9, 11.5, 16.1], 0.72, [11.65, 13.85]).panes([2, 1]),
            ],
        ),
        (
            On::Back(82.0),
            &[
                hole(Kind::Glazed, &[88.62], 0.45, [0.0, 2.1]),
                sash(&[80.12, 84.38, 92.88], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[80.12, 84.38, 88.62, 92.88], 0.46, [4.46, 6.42]).panes([2, 1]),
                sash(&[80.12, 84.38, 88.62, 92.88], 0.46, [8.13, 10.08]).panes([2, 1]),
                sash(&[80.12, 84.38, 88.62, 92.88], 0.46, [11.8, 13.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(78.0),
            &[
                sash(
                    &[
                        21.05, 26.35, 31.65, 36.95, 42.25, 47.55, 52.85, 58.15, 63.45, 68.75, 74.05, 79.35,
                    ],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([2, 1]),
                sash(
                    &[
                        21.05, 26.35, 31.65, 36.95, 42.25, 47.55, 52.85, 58.15, 63.45, 68.75, 74.05, 79.35,
                    ],
                    0.46,
                    [4.46, 6.42],
                )
                .panes([2, 1]),
                sash(
                    &[
                        21.05, 26.35, 31.65, 36.95, 42.25, 47.55, 52.85, 58.15, 63.45, 68.75, 74.05, 79.35,
                    ],
                    0.46,
                    [8.13, 10.08],
                )
                .panes([2, 1]),
                sash(
                    &[
                        21.05, 26.35, 31.65, 36.95, 42.25, 47.55, 52.85, 58.15, 63.45, 68.75, 74.05, 79.35,
                    ],
                    0.46,
                    [11.8, 13.75],
                )
                .panes([2, 1]),
            ],
        ),
        (
            On::Right(95.0),
            &[
                sash(
                    &[
                        20.85, 25.74, 30.63, 35.52, 40.42, 45.31, 50.2, 55.09, 59.98, 64.88, 69.77, 74.66, 79.55,
                    ],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([2, 1]),
                sash(
                    &[
                        20.85, 25.74, 30.63, 35.52, 40.42, 45.31, 50.2, 55.09, 59.98, 64.88, 69.77, 74.66, 79.55,
                    ],
                    0.46,
                    [4.46, 6.42],
                )
                .panes([2, 1]),
                sash(
                    &[
                        20.85, 25.74, 30.63, 35.52, 40.42, 45.31, 50.2, 55.09, 59.98, 64.88, 69.77, 74.66, 79.55,
                    ],
                    0.46,
                    [8.13, 10.08],
                )
                .panes([2, 1]),
                sash(
                    &[
                        20.85, 25.74, 30.63, 35.52, 40.42, 45.31, 50.2, 55.09, 59.98, 64.88, 69.77, 74.66, 79.55,
                    ],
                    0.46,
                    [11.8, 13.75],
                )
                .panes([2, 1]),
            ],
        ),
        (
            On::Front(-1.3),
            &[
                sash(&[-24.56, -20.49, -16.41, -12.34], 0.46, [0.65, 2.38]).panes([2, 1]),
                sash(&[-24.56, -20.49, -16.41, -12.34], 0.46, [3.53, 5.1]).panes([2, 1]),
                sash(&[-24.56, -20.49, -16.41, -12.34], 0.46, [6.25, 7.83]).panes([2, 1]),
                sash(&[-24.56, -20.49, -16.41, -12.34], 0.46, [8.98, 10.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(54.6),
            &[
                sash(&[-24.56, -20.49, -16.41, -12.34], 0.46, [0.65, 2.38]).panes([2, 1]),
                sash(&[-24.56, -20.49, -16.41, -12.34], 0.46, [3.53, 5.1]).panes([2, 1]),
                sash(&[-24.56, -20.49, -16.41, -12.34], 0.46, [6.25, 7.83]).panes([2, 1]),
                sash(&[-24.56, -20.49, -16.41, -12.34], 0.46, [8.98, 10.55]).panes([2, 1]),
            ],
        ),
        (
            On::Left(-26.6),
            &[
                sash(
                    &[1.24, 6.32, 11.4, 16.49, 21.57, 26.65, 31.73, 36.81, 41.9, 46.98, 52.06],
                    0.46,
                    [0.65, 2.38],
                )
                .panes([2, 1]),
                sash(
                    &[1.24, 6.32, 11.4, 16.49, 21.57, 26.65, 31.73, 36.81, 41.9, 46.98, 52.06],
                    0.46,
                    [3.53, 5.1],
                )
                .panes([2, 1]),
                sash(
                    &[1.24, 6.32, 11.4, 16.49, 21.57, 26.65, 31.73, 36.81, 41.9, 46.98, 52.06],
                    0.46,
                    [6.25, 7.83],
                )
                .panes([2, 1]),
                sash(
                    &[1.24, 6.32, 11.4, 16.49, 21.57, 26.65, 31.73, 36.81, 41.9, 46.98, 52.06],
                    0.46,
                    [8.98, 10.55],
                )
                .panes([2, 1]),
            ],
        ),
        (
            On::Right(-10.3),
            &[
                sash(
                    &[1.66, 7.59, 13.51, 19.44, 25.36, 31.29, 37.21, 43.14],
                    0.46,
                    [0.65, 2.38],
                )
                .panes([2, 1]),
                sash(
                    &[1.66, 7.59, 13.51, 19.44, 25.36, 31.29, 37.21, 43.14],
                    0.46,
                    [3.53, 5.1],
                )
                .panes([2, 1]),
                sash(
                    &[1.66, 7.59, 13.51, 19.44, 25.36, 31.29, 37.21, 43.14],
                    0.46,
                    [6.25, 7.83],
                )
                .panes([2, 1]),
                sash(
                    &[1.66, 7.59, 13.51, 19.44, 25.36, 31.29, 37.21, 43.14],
                    0.46,
                    [8.98, 10.55],
                )
                .panes([2, 1]),
            ],
        ),
        (
            On::Front(46.3),
            &[
                sash(&[-8.77, -5.71, -2.65, 0.41, 3.47], 0.46, [0.65, 2.37]).panes([2, 1]),
                sash(&[-8.77, -5.71, -2.65, 0.41, 3.47], 0.46, [3.52, 5.08]).panes([2, 1]),
                sash(&[-8.77, -5.71, -2.65, 0.41, 3.47], 0.46, [6.23, 7.8]).panes([2, 1]),
                sash(&[-8.77, -5.71, -2.65, 0.41, 3.47], 0.46, [8.95, 10.51]).panes([2, 1]),
            ],
        ),
        (
            On::Back(61.5),
            &[
                sash(&[-8.39, -4.56, -0.74, 3.09], 0.46, [0.65, 2.37]).panes([2, 1]),
                sash(&[-8.39, -4.56, -0.74, 3.09], 0.46, [3.52, 5.08]).panes([2, 1]),
                sash(&[-8.39, -4.56, -0.74, 3.09], 0.46, [6.23, 7.8]).panes([2, 1]),
                sash(&[-8.39, -4.56, -0.74, 3.09], 0.46, [8.95, 10.51]).panes([2, 1]),
            ],
        ),
        (
            On::Left(-10.3),
            &[
                sash(&[56.25, 59.75], 0.46, [0.65, 2.37]).panes([2, 1]),
                sash(&[56.25, 59.75], 0.46, [3.52, 5.08]).panes([2, 1]),
                sash(&[56.25, 59.75], 0.46, [6.23, 7.8]).panes([2, 1]),
                sash(&[56.25, 59.75], 0.46, [8.95, 10.51]).panes([2, 1]),
            ],
        ),
        (
            On::Right(5.0),
            &[
                sash(&[47.82, 50.86, 53.9, 56.94, 59.98], 0.46, [0.65, 2.37]).panes([2, 1]),
                sash(&[47.82, 50.86, 53.9, 56.94, 59.98], 0.46, [3.52, 5.08]).panes([2, 1]),
                sash(&[47.82, 50.86, 53.9, 56.94, 59.98], 0.46, [6.23, 7.8]).panes([2, 1]),
                sash(&[47.82, 50.86, 53.9, 56.94, 59.98], 0.46, [8.95, 10.51]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [43.2, -1.1, 44.8, 0.0],
        y: [-0.06, 2.4],
        beam: 0.4,
        over: 0.25,
        roof: Crown::Bare,
        steps: &[([44.0, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[
            (Mat::Concrete, &[[36.4, 24.0], [77.0, 24.0], [77.0, 78.0], [36.4, 78.0]]),
            (Mat::Asphalt, &[[6.0, 24.0], [35.6, 24.0], [35.6, 44.0], [6.0, 44.0]]),
        ],
        paths: &[(Mat::Concrete, &[[44.0, -1.5], [44.0, -4.65]], 1.4)],
        shrubs: &[([0.0, -2.2], 0.5, 1.45, Mat::DarkLeaf)],
        fences: &[(&[[53.9, -1.5], [89.3, -3.2]], 1.6, Fence::Iron)],
        walls: &[(&[[53.9, -1.5], [89.3, -3.2]], 0.3, 0.6, Mat::RedBrick)],
        trees: &[
            [-1066.5, 395.0, 4.5, 9.8],
            [-1066.0, 370.0, 5.5, 9.5],
            [-1146.0, 454.0, 2.5, 9.1],
            [-1164.5, 492.0, 2.5, 8.8],
            [-1210.5, 479.5, 1.5, 11.2],
            [-1197.0, 527.0, 2.5, 7.6],
            [-1058.5, 492.5, 2.0, 8.7],
            [-1092.0, 387.5, 2.5, 6.8],
            [-1128.9, 474.0, 3.0, 6.7],
            [-1140.0, 426.0, 3.0, 6.6],
            [-1057.5, 440.0, 2.0, 7.7],
            [-1196.0, 482.5, 2.0, 7.7],
            [-1067.0, 462.0, 2.0, 6.9],
            [-1108.0, 400.5, 2.5, 6.6],
            [-1188.0, 509.5, 2.0, 7.2],
            [-1083.0, 406.0, 2.5, 6.3],
        ],
        lot: &[[-1066.0, 363.1], [-1216.1, 483.5], [-1202.8, 533.2], [-1042.4, 488.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "hardeman_ave_1345",
    storeys: &[[0.0, 3.4]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [40.0, 0.0, 48.0, 8.4],
        }, // waiting
        Section {
            level: 0,
            plan: [36.0, 0.0, 40.0, 8.4],
        }, // office
        Section {
            level: 0,
            plan: [48.0, 0.0, 62.0, 8.4],
        }, // cafe
        Section {
            level: 0,
            plan: [62.0, 0.0, 74.0, 8.4],
        }, // empty
        Section {
            level: 0,
            plan: [74.0, 0.0, 84.0, 8.4],
        }, // study
        Section {
            level: 0,
            plan: [84.0, 0.0, 90.0, 8.4],
        }, // laundry
        Section {
            level: 0,
            plan: [90.0, 0.0, 96.2, 8.4],
        }, // store
        Section {
            level: 0,
            plan: [36.0, 8.4, 96.2, 10.4],
        }, // hall
        Section {
            level: 0,
            plan: [36.0, 10.4, 42.0, 13.4],
        }, // kitchen
        Section {
            level: 0,
            plan: [36.0, 13.4, 42.0, 18.4],
        }, // living
        Section {
            level: 0,
            plan: [42.0, 13.4, 48.0, 18.4],
        }, // bed
        Section {
            level: 0,
            plan: [42.0, 10.4, 48.0, 13.4],
        }, // bath
        Section {
            level: 0,
            plan: [48.0, 10.4, 54.1, 13.4],
        }, // kitchen
        Section {
            level: 0,
            plan: [48.0, 13.4, 54.1, 18.4],
        }, // living
        Section {
            level: 0,
            plan: [54.1, 13.4, 59.7, 18.4],
        }, // bed
        Section {
            level: 0,
            plan: [54.1, 10.4, 59.7, 13.4],
        }, // bath
        Section {
            level: 0,
            plan: [59.7, 10.4, 66.0, 13.4],
        }, // kitchen
        Section {
            level: 0,
            plan: [59.7, 13.4, 66.0, 18.4],
        }, // living
        Section {
            level: 0,
            plan: [66.0, 13.4, 72.0, 18.4],
        }, // bed
        Section {
            level: 0,
            plan: [66.0, 10.4, 72.0, 13.4],
        }, // bath
        Section {
            level: 0,
            plan: [72.0, 10.4, 78.0, 13.4],
        }, // kitchen
        Section {
            level: 0,
            plan: [72.0, 13.4, 78.0, 18.4],
        }, // living
        Section {
            level: 0,
            plan: [78.0, 13.4, 84.0, 18.4],
        }, // bed
        Section {
            level: 0,
            plan: [78.0, 10.4, 84.0, 13.4],
        }, // bath
        Section {
            level: 0,
            plan: [84.0, 10.4, 90.1, 13.4],
        }, // kitchen
        Section {
            level: 0,
            plan: [84.0, 13.4, 90.1, 18.4],
        }, // living
        Section {
            level: 0,
            plan: [90.1, 13.4, 96.2, 18.4],
        }, // bed
        Section {
            level: 0,
            plan: [90.1, 10.4, 96.2, 13.4],
        }, // bath
    ],
};

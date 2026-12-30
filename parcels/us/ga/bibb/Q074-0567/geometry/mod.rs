//! 818 Forsyth St: a two-story concrete office building with a deep entrance canopy on two square piers.
//!
//! Sources are in `notes/forsyth-818-860.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0567"],
    address: "818 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream walls, rows of windows and glazed entry",
            known: Known::Seen,
            from: "Street View of 2022, looked at only",
        },
        Evidence {
            what: "New Street rail, brick drive, clipped shrubs and bin",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Six vents, four ground units, parking and lawn",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Opening positions and hidden walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Room layout unknown",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-363.6, 598.5));

pub static HOME: Home = Home {
    at: [-343.39, 581.41, -179.4],
    floor: 16.87,
    coat: Coat {
        wall: C(0xd4ccb6),
        boards: None,
        base: C(0xacaa9f),
        trim: C(0xf3ebdc),
        shutter: C(0x2a302e),
        roof: C(0x81847e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([5.02, 8.54, 36.79, 25.78], 8.55, 0.09, Crown::Flat(0.0)),
        Part::new([0.5, 11.84, 5.02, 17.92], 8.6, 0.09, Crown::Flat(0.0)),
        Part::new([36.79, 15.76, 39.4, 21.97], 8.2, 0.09, Crown::Flat(0.0)),
    ],
    // The north drive passes under the canopy at grade.
    lumps: &[
        // Lower cover over the recessed New Street entrance (2019-20 lidar).
        ([0.0, 8.54, 5.02, 11.84], 3.68, 3.98, C(0xd4ccb6)),
        ([13.56, 0.0, 20.51, 8.54], 4.05, 4.4, C(0xd4ccb6)),
        ([13.65, 0.10, 14.35, 0.80], -1.2, 4.05, C(0xc5baa3)),
        ([19.65, 0.10, 20.35, 0.80], -1.2, 4.05, C(0xc5baa3)),
        ([33.61, 12.01, 33.99, 12.39], 8.51, 9.0, C(0x797b78)),
        ([8.51, 11.91, 8.89, 12.29], 8.51, 9.0, C(0x797b78)),
        ([23.11, 17.61, 23.49, 17.99], 8.51, 9.0, C(0x797b78)),
        ([19.51, 17.61, 19.89, 17.99], 8.51, 9.0, C(0x797b78)),
        ([33.61, 22.71, 33.99, 23.09], 8.51, 9.0, C(0x797b78)),
        ([8.41, 22.51, 8.79, 22.89], 8.51, 9.0, C(0x797b78)),
    ],
    walls: &[
        (
            On::Front(8.54),
            &[
                hole(Kind::Glazed, &[16.43, 17.65], 0.59, [-0.72, 1.85]),
                sash(
                    &[6.61, 9.79, 12.96, 19.32, 22.49, 25.67, 28.85, 32.02, 35.2],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([1, 1]),
                sash(
                    &[6.61, 9.79, 12.96, 16.14, 19.32, 22.49, 25.67, 28.85, 32.02, 35.2],
                    0.46,
                    [4.5, 6.45],
                )
                .panes([1, 1]),
            ],
        ),
        (
            On::Back(25.78),
            &[
                hole(Kind::Glazed, &[22.49], 0.45, [0.0, 2.1]),
                sash(
                    &[6.61, 9.79, 12.96, 16.14, 19.32, 25.67, 28.85, 32.02, 35.2],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([1, 1]),
                sash(
                    &[6.61, 9.79, 12.96, 16.14, 19.32, 22.49, 25.67, 28.85, 32.02, 35.2],
                    0.46,
                    [4.5, 6.45],
                )
                .panes([1, 1]),
            ],
        ),
        (
            On::Left(5.02),
            &[
                sash(&[10.14, 19.25, 21.86, 24.47], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.14, 19.25, 21.86, 24.47], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(36.79),
            &[
                sash(&[10.29, 13.79, 23.86], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.29, 13.79, 23.86], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(11.84),
            &[
                sash(&[2.76], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.76], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(17.92),
            &[
                sash(&[2.76], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.76], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.5),
            &[
                sash(&[13.36, 16.4], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[13.36, 16.4], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(15.76),
            &[
                sash(&[38.09], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[38.09], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(21.97),
            &[
                sash(&[38.09], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[38.09], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(39.4),
            &[
                sash(&[17.31, 20.42], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[17.31, 20.42], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [21.69, 25.78, 23.29, 26.88],
        y: [-0.06, 2.4],
        beam: 0.4,
        over: 0.25,
        roof: Crown::Bare,
        steps: &[([22.49, 26.88], On::Back(0.0), 1.4, Mat::Concrete)],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    yard: Yard {
        fences: &[(&[[2.0, 9.6], [1.9, 22.6]], 1.0, Fence::Iron)],
        paved: &[
            (Mat::Asphalt, &[[1.0, -20.0], [24.0, -1.0], [24.0, 3.0], [1.0, 3.0]]),
            (Mat::RedPaver, &[[-3.0, -13.0], [3.0, -13.0], [3.0, -8.0], [-3.0, -8.0]]),
            (Mat::Concrete, &[[0.3, 9.0], [5.0, 9.0], [5.0, 22.0], [0.3, 22.0]]),
        ],
        paths: &[(Mat::RedPaver, &[[17.04, 8.54], [17.04, -12.8]], 2.2)],
        shrubs: &[
            ([3.0, -1.0], 0.6, 0.92, Mat::DarkLeaf),
            ([5.0, -1.0], 0.6, 0.92, Mat::DarkLeaf),
            ([7.0, -1.0], 0.6, 0.92, Mat::DarkLeaf),
            ([9.0, -1.0], 0.6, 0.92, Mat::DarkLeaf),
            ([11.0, -1.0], 0.6, 0.92, Mat::DarkLeaf),
            ([13.0, -1.0], 0.6, 0.92, Mat::DarkLeaf),
            ([21.0, -1.0], 0.6, 0.92, Mat::DarkLeaf),
            ([23.0, -1.0], 0.6, 0.92, Mat::DarkLeaf),
        ],
        coolers: &[[39.2, 25.9], [38.4, 25.9], [39.2, 23.0], [38.2, 23.0]],
        trees: &[
            [-346.0, 584.7, 4.5, 6.3],
            [-343.5, 579.5, 3.5, 6.3],
            [-375.0, 581.0, 3.0, 6.0],
            [-344.0, 564.0, 2.5, 4.4],
            [-341.5, 566.0, 2.5, 4.3],
            [-341.5, 574.0, 2.0, 3.3],
        ],
        lot: &[
            [-340.5, 557.0],
            [-343.3, 554.9],
            [-392.0, 592.5],
            [-382.7, 592.2],
            [-382.5, 610.0],
            [-342.6, 609.3],
            [-343.0, 588.9],
            [-340.3, 588.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

#[test]
fn the_north_drive_leads_under_the_canopy_to_the_doors() {
    use crate::city::world::walking::reach;
    let site = HOME.site();
    let entry = site.at(17.04, 7.8);
    let drive = reach(site.at(17.04, -3.0), site.at(17.04, 3.0), 10.0);
    assert!(drive.places().any(|(p, _)| p.distance(entry) < 0.5));
}

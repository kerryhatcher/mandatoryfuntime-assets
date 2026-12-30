//! 860 Forsyth St: a drive-through restaurant with orange side panels and four tables on a brick patio.
//!
//! Sources are in `notes/forsyth-818-860.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0560"],
    address: "860 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White roof, units, vents, dark walls, orange panels, order canopy, drive, sign, enclosure and patio",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Window and door positions, street elevations, furniture dimensions and canopy detail",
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

crate::home_detail!(Vec2::new(-435.5, 654.4));

pub static HOME: Home = Home {
    at: [-425.45, 643.55, 179.7],
    floor: 19.88,
    coat: Coat {
        wall: C(0x534941),
        boards: None,
        base: C(0x736657),
        trim: C(0xd1bf9c),
        shutter: C(0x2a302e),
        roof: C(0xe9e7dc),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 0.0, 16.5, 20.4], 4.0, 0.1, Crown::Flat(0.0)),
        Part::new([16.5, 1.9, 18.5, 20.4], 4.18, 0.1, Crown::Flat(0.0)),
    ],
    lumps: &[
        ([16.22, 22.57, 16.38, 22.73], -0.78, 0.18, C(0x393735)),
        ([15.81, 22.16, 16.79, 23.14], 0.18, 0.25, C(0x8c8280)),
        ([10.82, 23.02, 10.98, 23.18], -0.78, 0.18, C(0x393735)),
        ([10.41, 22.61, 11.39, 23.59], 0.18, 0.25, C(0x8c8280)),
        ([10.86, 23.06, 10.94, 23.14], 0.25, 1.86, C(0x524942)),
        ([9.88, 22.08, 11.92, 24.12], 1.86, 2.02, C(0xe67d2e)),
        ([5.82, 23.22, 5.98, 23.38], -0.78, 0.18, C(0x393735)),
        ([5.41, 22.81, 6.39, 23.79], 0.18, 0.25, C(0x8c8280)),
        ([5.86, 23.26, 5.94, 23.34], 0.25, 1.86, C(0x524942)),
        ([4.88, 22.28, 6.92, 24.32], 1.86, 2.02, C(0xe67d2e)),
        ([1.42, 23.72, 1.58, 23.88], -0.78, 0.18, C(0x393735)),
        ([1.01, 23.31, 1.99, 24.29], 0.18, 0.25, C(0x8c8280)),
        ([15.71, 7.01, 16.09, 7.39], 3.96, 4.45, C(0x797b78)),
        ([11.31, 7.51, 11.69, 7.89], 3.96, 4.45, C(0x797b78)),
        ([6.01, 7.01, 6.39, 7.39], 3.96, 4.45, C(0x797b78)),
        ([4.21, 11.91, 4.59, 12.29], 3.96, 4.45, C(0x797b78)),
        ([7.2, -3.1, 8.5, -1.2], 2.0, 2.22, C(0xe8a087)),
        ([7.74, -1.48, 7.96, -1.26], -1.1, 2.0, C(0x67574e)),
        ([8.1, -22.2, 9.8, -21.65], -1.4, 1.2, C(0x954c30)),
    ],
    skins: &[
        Skin(On::Left(0.0), [6.0, 11.0], [2.9, 3.55], 0.04, C(0xe88731)),
        Skin(On::Right(18.5), [7.0, 12.0], [2.9, 3.55], 0.04, C(0xe88731)),
    ],
    units: &[
        ([13.2, 3.7], 4.0),
        ([5.9, 3.7], 4.0),
        ([13.7, 14.3], 4.0),
        ([13.7, 16.7], 4.0),
        ([5.9, 16.7], 4.0),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[8.25], 0.48, [0.0, 2.15]),
                sash(&[1.65, 4.95, 11.55, 14.85], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (
            On::Back(20.4),
            &[
                hole(Kind::Glazed, &[8.25], 0.45, [0.0, 2.1]),
                sash(&[1.65, 4.95, 11.55, 14.85], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[1.46, 4.37, 7.29, 10.2, 13.11, 16.03, 18.94], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Right(16.5), &[sash(&[0.9], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(1.9), &[sash(&[17.5], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Back(20.4), &[sash(&[17.5], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Right(18.5),
            &[sash(&[3.44, 6.53, 9.61, 12.69, 15.78, 18.86], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [7.45, -1.1, 9.05, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.25, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.45, 20.4, 9.05, 21.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.25, 21.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        walls: &[(
            &[[0.0, -28.6], [-3.0, -31.8], [-5.8, -29.6], [-2.8, -26.8]],
            0.2,
            1.8,
            Mat::RedBrick,
        )],
        paved: &[
            (
                Mat::Asphalt,
                &[[-9.0, -31.0], [14.8, -13.8], [14.8, -0.1], [-9.0, -0.1]],
            ),
            (Mat::Asphalt, &[[-9.3, -0.1], [0.0, -0.1], [0.0, 22.0], [-9.3, 22.0]]),
            (Mat::Asphalt, &[[18.5, -4.0], [22.0, -4.0], [22.0, 22.0], [18.5, 22.0]]),
            (Mat::RedPaver, &[[0.2, 20.4], [18.8, 20.4], [18.8, 24.1], [0.2, 24.1]]),
        ],
        lot: &[
            [-416.1, 611.0],
            [-440.6, 629.8],
            [-440.4, 639.8],
            [-447.5, 639.5],
            [-447.4, 668.0],
            [-415.4, 667.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

#[test]
fn the_drive_is_open_under_the_canopy() {
    use crate::city::world::walking::reach_indoors;
    let site = HOME.site();
    let start = site.at(5.5, -2.65);
    let middle = site.at(8.0, -2.65);
    let route = reach_indoors(start, middle, 8.0);
    for p in [middle, site.at(10.5, -2.65)] {
        assert!(route.stood(p, crate::map::ground(p)), "blocked at {p}");
    }
}

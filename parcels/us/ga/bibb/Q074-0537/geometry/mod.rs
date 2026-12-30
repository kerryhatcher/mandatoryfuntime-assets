//! Steward Chapel AME Church, 887 Forsyth Street. Local measurements and photo
//! inventory are in notes/steward-chapel.md in the shared research cache.
mod details;
mod sanctuary;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, kit::Model, parcel::*},
};
use glam::Vec2;
use std::sync::LazyLock;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0537"],
    address: "887 Forsyth St",
    evidence: &[
        Evidence {
            what: "Outline, nave ridge, bay roof and ground",
            known: Known::Measured,
            from: "County footprint of 2022 and winter 2019-20 lidar",
        },
        Evidence {
            what: "Entrance tower, arches, stone courses, pinnacles, slate spire, turret, awnings, rails and sign",
            known: Known::Seen,
            from: "Wikimedia Commons front views of 2021",
        },
        Evidence {
            what: "West walk, air conditioners, two accessible bays and east yard",
            known: Known::Measured,
            from: "County aerial of 2025",
        },
        Evidence {
            what: "Organ and arch, white walls and altar rail, red carpet, chairs, lectern and plants",
            known: Known::Seen,
            from: "Macon Magazine sanctuary photograph of March 2022",
        },
        Evidence {
            what: "Spire height, openings, unseen elevations, gallery and stair layout, room sizes and seating arrangement",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());
static DETAIL: Detail = Detail {
    at: Vec2::new(-474.0, 610.0),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || HOME.tops(),

    contents: |s| {
        HOME.draw(s, &MODEL);
        details::draw(s);
    },
    ground: |s, tile| HOME.ground(s, tile),
};

const TOWER: &[Hole] = &[
    hole(Kind::Fixed([1, 3]), &[1.65, 2.72, 3.79, 4.86], 0.24, [5.1, 6.75]),
    hole(Kind::Arched(2), &[1.74, 3.25, 4.76], 0.48, [8.3, 11.55]),
    hole(Kind::Louvre, &[2.14, 4.36], 0.72, [14.1, 16.55]),
];

pub static HOME: Home = Home {
    at: [-483.8, 625.45, -2.106],
    floor: 22.01,
    coat: Coat {
        wall: C(0x994f41),
        boards: None,
        base: C(0x795144),
        trim: C(0xe3d6b8),
        shutter: C(0x332f2e),
        roof: C(0x9e3833),
        door: C(0xf1eee3),
    },
    parts: &[
        Part::new([1.0, 6.25, 19.62, 29.2], 10.1, 0.15, Crown::Deep(15.0)),
        Part::new([6.51, 1.98, 16.46, 6.25], 8.8, 0.09, Crown::Shed(On::Back(0.0), 12.2)),
        Part::new([0.0, 0.0, 6.51, 6.25], 18.3, 0.04, Crown::Bare),
    ],
    turrets: &[Turret {
        middle: [18.08, 6.14],
        r: 1.55,
        sides: 16,
        from: None,
        eaves: 10.95,
        peak: 10.95,
        windows: &[(0, [1.25, 2.8]), (0, [5.3, 7.6]), (3, [5.3, 7.6])],
    }],
    walls: &[
        (On::Front(0.0), TOWER),
        (On::Left(0.0), TOWER),
        (On::Front(0.0), &[hole(Kind::Door, &[2.78, 3.74], 0.46, [0.0, 2.36])]),
        (
            On::Front(1.98),
            &[
                hole(Kind::Door, &[7.61, 8.57], 0.46, [0.0, 2.27]),
                hole(Kind::Arched(1), &[8.1], 0.31, [4.32, 7.15]),
                hole(Kind::Arched(5), &[12.35], 2.1, [4.42, 6.05]),
                hole(Kind::Arched(1), &[11.0], 0.22, [0.65, 1.28]),
                hole(Kind::Arched(1), &[12.3], 0.22, [1.35, 1.98]),
                hole(Kind::Arched(1), &[13.6], 0.22, [2.05, 2.68]),
                hole(Kind::Arched(1), &[14.9], 0.22, [2.75, 3.38]),
            ],
        ),
        (
            On::Left(1.0),
            &[
                hole(Kind::Arched(3), &[9.2, 13.72, 18.24, 22.76], 0.92, [4.24, 8.0]),
                hole(Kind::Door, &[27.6], 0.52, [0.0, 2.2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.46, -1.14, 5.06, 0.0],
            y: [-0.06, 2.7],
            roof: Crown::Bare,
            steps: &[([3.26, -1.14], On::Front(0.0), 2.55, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.57, 0.55, 9.62, 1.98],
            y: [-0.06, 2.7],
            roof: Crown::Bare,
            steps: &[([8.09, 0.55], On::Front(0.0), 2.35, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.42, 26.88, 1.0, 28.45],
            y: [-0.06, 2.6],
            roof: Crown::Bare,
            steps: &[([-0.42, 27.6], On::Left(0.0), 1.25, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    awnings: &[Awning {
        on: On::Left(1.0),
        span: [26.75, 28.6],
        top: 2.65,
        down: 0.12,
        out: 1.56,
        edge: 0.17,
        ink: C(0xf7f7f1),
    }],
    stacks: &[Stack {
        at: [18.78, 13.23],
        half: [0.19, 0.22],
        top: 11.37,
        ink: C(0x705354),
    }],
    lumps: &[
        ([-1.65, -5.6, 0.45, -5.06], -2.35, -1.02, C(0xc7b397)),
        ([-1.56, -5.54, 0.36, -5.12], -1.02, 0.36, C(0x924b39)),
        ([7.4, 27.85, 13.2, 28.95], 0.0, 2.25, C(0x654332)),
        ([9.99, 22.93, 10.67, 23.52], 0.0, 1.17, C(0x865337)),
    ],
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[
                    [-14.77, 31.11],
                    [-15.27, -12.5],
                    [-0.76, -1.63],
                    [0.0, 0.0],
                    [1.0, 29.2],
                    [-2.0, 30.7],
                ],
            ),
            (
                Mat::Asphalt,
                &[
                    [21.67, 9.55],
                    [25.0, 13.55],
                    [32.7, 19.1],
                    [41.0, 25.1],
                    [51.71, 29.36],
                    [22.13, 30.45],
                ],
            ),
        ],
        paths: &[
            (Mat::Concrete, &[[20.52, 6.6], [20.52, 29.55]], 1.15),
            (Mat::Concrete, &[[3.26, -1.1], [3.26, -6.1]], 2.55),
            (Mat::Concrete, &[[8.09, 0.55], [8.09, -2.6]], 2.35),
            (Mat::BlueCloth, &[[-4.34, -3.81], [-3.54, -3.81]], 0.82),
            (Mat::BlueCloth, &[[-8.37, -7.26], [-7.57, -7.26]], 0.82),
            (Mat::YellowPaint, &[[-3.59, -16.69], [7.1, -8.32]], 0.15),
        ],
        walls: &[(&[[-15.27, -12.5], [-0.76, -1.63]], 0.18, 0.27, Mat::Concrete)],
        shrubs: &[
            ([-1.74, -2.95], 0.61, 0.81, Mat::DarkLeaf),
            ([-3.33, -4.19], 0.68, 0.89, Mat::DarkLeaf),
            ([-5.14, -5.52], 0.62, 0.82, Mat::DarkLeaf),
        ],
        coolers: &[[0.38, 26.34], [0.32, 12.73], [0.32, 10.23], [0.32, 7.73]],
        trees: &[
            [-455.1, 612.8, 3.5, 5.8],
            [-446.6, 606.1, 3.5, 6.4],
            [-440.1, 601.0, 4.8, 6.2],
        ],
        lot: &[[-430.0, 593.25], [-490.05, 594.25], [-489.77, 639.98]],
        ..Yard::EMPTY
    },
    envelope: Some(&sanctuary::INSIDE),
    ..Home::EMPTY
};

#[test]
fn from_the_front_steps_to_the_aisle_and_gallery() {
    use crate::city::world::walking::reach_indoors;
    let site = HOME.site();
    let visit = reach_indoors(site.at(3.26, -5.0), site.at(10.0, 12.0), 22.0);
    for (u, v, h) in [(3.3, 3.0, 0.0), (10.3, 15.0, 0.0), (10.3, 24.5, 0.0), (10.3, 9.0, 3.94)] {
        assert!(
            visit.stood(site.at(u, v), HOME.floor + h),
            "cannot reach {u}, {v} on level {h}"
        );
    }
}

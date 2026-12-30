//! 420 Cotton Ave: the Otis Redding Center for the Arts of 2025: an old brick shop building joined to a new hall of dark glass with a blue pierced screen, a white recording studio, a stage that opens to the Zelma Redding Amphitheater, and the statue of the singer in its basin.
//!
//! Sources are in `notes/cotton-avenue.md` in the research cache.

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, kit::Model, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0385"],
    address: "420 Cotton Ave",
    evidence: &[
        Evidence {
            what: "Plan of the building with its rooms and doors, ramps, planters, basin and parking",
            known: Known::Measured,
            from: "Site plan with the ground floor in a county packet of July 2024",
        },
        Evidence {
            what: "Heights of the old half",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Glass, blue screen with small holes, white walls, stage with folding glass, old brick front with its new shop windows, trees, lawn, lamps, low wall with its name, statue on tree stumps",
            known: Known::Seen,
            from: "A photo of 2025 at Wikimedia Commons; photos of the tourist office and of newspapers, looked at only",
        },
        Evidence {
            what: "Heights of the glass hall and the screen",
            known: Known::Seen,
            from: "A photo of 2025 at Wikimedia Commons; photos of the tourist office and of newspapers, looked at only",
        },
        Evidence {
            what: "Where the lamps stand, to about 3 m",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The wall behind the stage curtains, and all of the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The furniture and colours of the rooms: no photo of them was found but one of a class room's white tables. The slanted walls are drawn square, small rooms are put together, and the stair, the lift and the floor above in the old half are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(-116.6, 222.1),
        Vec2::new(-97.8, 222.2),
        Vec2::new(-87.8, 222.2),
    ],
    ..Parcel::EMPTY
};

mod grounds;
pub use grounds::level;

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = HOME.model();
    grounds::signs(&mut m);
    m
});
static DETAIL: Detail = Detail {
    at: Vec2::new(-95.0, 212.0),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || HOME.tops(),

    contents: |s| {
        HOME.draw(s, &MODEL);
        grounds::draw(s);
    },
    ground: |s, tile| {
        HOME.ground(s, tile);
        grounds::paint(s, tile);
    },
};

pub static HOME: Home = Home {
    at: [-101.05, 197.01, 123.0],
    floor: 4.94,
    coat: Coat {
        wall: C(0xa5583f),
        boards: None,
        base: C(0x8d8880),
        trim: C(0x23252a),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x23252a),
    },
    parts: &[
        Part::new([0.0, 0.0, 12.2, 26.7], 10.0, 0.0, Crown::Flat(0.0)).ink(C(0x33475c)),
        Part::new([0.0, 26.7, 8.1, 31.3], 5.2, 0.0, Crown::Flat(0.0)).ink(C(0xf0efec)),
        Part::new([12.2, 0.0, 21.6, 27.9], 9.7, 0.0, Crown::Flat(0.0)),
        Part::new([21.6, 0.0, 30.4, 15.6], 9.7, 0.0, Crown::Flat(0.0)),
        Part::new([21.6, 15.6, 25.7, 21.9], 9.7, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Left(0.0), [9.6, 26.7], [-0.3, 5.2], 0.06, C(0xf0efec)),
        Skin(On::Front(0.0), [8.6, 12.2], [2.6, 5.3], 0.05, C(0x2b2f36)),
        Skin(On::Front(0.0), [12.15, 12.6], [-0.3, 9.6], 0.1, C(0xd9d6cf)),
    ],
    lumps: &[
        ([-0.7, 9.7, 0.0, 10.2], -0.9, 5.2, C(0xf0efec)),
        ([-0.7, 17.0, 0.0, 17.9], -0.9, 5.2, C(0xf0efec)),
        ([-0.7, 10.2, 0.0, 17.0], 3.9, 5.2, C(0xf0efec)),
        ([-0.12, -0.12, 12.2, 0.0], 9.8, 10.05, C(0x2b2f36)),
        ([-0.12, 0.0, 0.0, 26.7], 9.8, 10.05, C(0x2b2f36)),
        ([12.2, -0.2, 30.4, 0.0], 9.35, 9.75, C(0xa5583f)),
        ([12.4, -0.26, 12.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([12.9, -0.26, 13.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([13.4, -0.26, 13.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([13.9, -0.26, 14.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([14.4, -0.26, 14.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([14.9, -0.26, 15.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([15.4, -0.26, 15.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([15.9, -0.26, 16.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([16.4, -0.26, 16.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([16.9, -0.26, 17.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([17.4, -0.26, 17.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([17.9, -0.26, 18.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([18.4, -0.26, 18.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([18.9, -0.26, 19.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([19.4, -0.26, 19.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([19.9, -0.26, 20.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([20.4, -0.26, 20.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([20.9, -0.26, 21.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([21.4, -0.26, 21.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([21.9, -0.26, 22.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([22.4, -0.26, 22.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([22.9, -0.26, 23.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([23.4, -0.26, 23.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([23.9, -0.26, 24.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([24.4, -0.26, 24.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([24.9, -0.26, 25.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([25.4, -0.26, 25.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([25.9, -0.26, 26.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([26.4, -0.26, 26.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([26.9, -0.26, 27.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([27.4, -0.26, 27.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([27.9, -0.26, 28.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([28.4, -0.26, 28.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([28.9, -0.26, 29.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([29.4, -0.26, 29.62, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([29.9, -0.26, 30.12, 0.0], 9.15, 9.35, C(0xa5583f)),
        ([12.6, -0.12, 18.2, 0.0], 3.4, 3.75, C(0x5a4a40)),
        ([22.7, -0.12, 29.5, 0.0], 3.4, 3.75, C(0x5a4a40)),
        ([12.9, -0.07, 14.1, 0.0], 7.5, 7.7, C(0xa5583f)),
        ([15.5, -0.07, 16.7, 0.0], 7.5, 7.7, C(0xa5583f)),
        ([18.1, -0.07, 19.3, 0.0], 7.5, 7.7, C(0xa5583f)),
        ([22.7, -0.07, 23.9, 0.0], 7.5, 7.7, C(0xa5583f)),
        ([25.1, -0.07, 26.3, 0.0], 7.5, 7.7, C(0xa5583f)),
        ([27.6, -0.07, 28.8, 0.0], 7.5, 7.7, C(0xa5583f)),
        ([16.0, -0.05, 16.4, 0.0], 8.2, 8.6, C(0x23252a)),
        ([20.9, -0.05, 21.3, 0.0], 8.2, 8.6, C(0x23252a)),
        ([25.6, -0.05, 26.0, 0.0], 8.2, 8.6, C(0x23252a)),
    ],
    units: &[
        ([16.0, 10.0], 9.75),
        ([16.0, 15.0], 9.75),
        ([25.0, 8.0], 9.75),
        ([4.0, 29.0], 5.25),
    ],
    wedges: &[
        (&[[25.7, 15.6], [30.4, 15.6], [25.7, 21.9]], 9.7, C(0xa5583f)),
        (
            &[[0.0, 17.8], [0.0, 31.25], [-4.75, 27.8], [-1.3, 20.0]],
            5.2,
            C(0xf0efec),
        ),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[13.5, 16.1, 18.7, 23.3, 25.7, 28.2], 0.5, [5.3, 7.5]).panes([1, 2]),
                hole(Kind::Fixed([3, 3]), &[14.0, 16.8], 1.3, [0.45, 3.1]),
                hole(Kind::Glazed, &[20.3], 0.5, [0.0, 2.4]),
                hole(Kind::Fixed([4, 3]), &[24.4, 27.8], 1.55, [0.45, 3.1]),
                hole(Kind::Glazed, &[10.4], 0.48, [0.0, 2.4]),
                hole(Kind::Glazed, &[11.4], 0.48, [0.0, 2.4]),
                hole(Kind::Fixed([10, 4]), &[6.1], 6.0, [5.35, 9.75]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                hole(Kind::Fixed([6, 1]), &[13.6], 3.3, [0.12, 3.1]),
                hole(Kind::Fixed([8, 4]), &[4.45, 13.35, 22.2], 4.4, [5.35, 9.75]),
            ],
        ),
        (
            On::Back(26.7),
            &[
                hole(Kind::Glazed, &[9.7], 0.48, [0.0, 2.4]),
                hole(Kind::Glazed, &[10.7], 0.48, [0.0, 2.4]),
                hole(Kind::Fixed([10, 4]), &[6.1], 6.0, [5.35, 9.75]),
            ],
        ),
        (
            On::Back(27.9),
            &[sash(&[14.0, 17.0, 20.0], 0.45, [5.3, 7.2]).panes([1, 2])],
        ),
        (On::Right(30.4), &[]),
    ],
    porches: &[
        Porch {
            deck: [9.0, 26.7, 11.4, 27.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.2, 27.8], On::Back(0.0), 2.2, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.3, -2.0, 30.3, 0.0],
            y: [0.0, 0.0],
            beam: 0.0,
            over: 0.0,
            roof: Crown::Bare,
            rails: &[&[[12.3, -1.95], [30.25, -1.95]], &[[8.35, -1.95], [9.0, -1.95]]],
            steps: &[([10.6, -2.0], On::Front(0.0), 3.0, Mat::RedPaver)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard { ..Yard::EMPTY },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cotton_ave_420",
    storeys: &[[0.0, 4.6]],
    trim: C(0x2a2c30),
    rooms: &[
        Section {
            level: 0,
            plan: [8.1, 0.0, 12.2, 21.2],
        }, // hall
        Section {
            level: 0,
            plan: [8.1, 21.2, 12.2, 26.7],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 9.9, 8.1, 17.7],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 0.0, 8.1, 3.9],
        }, // empty
        Section {
            level: 0,
            plan: [3.9, 3.9, 8.1, 5.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 3.9, 3.9, 6.5],
        }, // empty
        Section {
            level: 0,
            plan: [0.0, 6.5, 3.9, 9.9],
        }, // empty
        Section {
            level: 0,
            plan: [3.9, 5.2, 8.1, 7.4],
        }, // empty
        Section {
            level: 0,
            plan: [3.9, 7.4, 8.1, 9.9],
        }, // empty
        Section {
            level: 0,
            plan: [6.5, 17.7, 8.1, 21.3],
        }, // store
        Section {
            level: 0,
            plan: [0.0, 17.7, 6.5, 23.5],
        }, // empty
        Section {
            level: 0,
            plan: [6.5, 21.3, 8.1, 26.7],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 23.5, 6.5, 26.7],
        }, // empty
        Section {
            level: 0,
            plan: [0.0, 26.7, 6.5, 31.3],
        }, // empty
        Section {
            level: 0,
            plan: [6.5, 26.7, 8.1, 31.3],
        }, // store
        Section {
            level: 0,
            plan: [12.2, 0.0, 18.3, 10.7],
        }, // empty
        Section {
            level: 0,
            plan: [18.3, 0.0, 21.6, 8.0],
        }, // hall
        Section {
            level: 0,
            plan: [18.3, 8.0, 21.6, 18.9],
        }, // hall
        Section {
            level: 0,
            plan: [12.2, 10.7, 18.3, 12.3],
        }, // store
        Section {
            level: 0,
            plan: [12.2, 12.3, 18.3, 15.0],
        }, // hall
        Section {
            level: 0,
            plan: [16.0, 15.0, 18.3, 18.9],
        }, // office
        Section {
            level: 0,
            plan: [12.2, 15.0, 16.0, 22.0],
        }, // empty
        Section {
            level: 0,
            plan: [16.0, 18.9, 21.6, 22.0],
        }, // empty
        Section {
            level: 0,
            plan: [12.2, 22.0, 18.3, 24.1],
        }, // hall
        Section {
            level: 0,
            plan: [18.3, 22.0, 21.6, 24.1],
        }, // store
        Section {
            level: 0,
            plan: [16.9, 24.1, 21.6, 27.9],
        }, // half
        Section {
            level: 0,
            plan: [12.2, 24.1, 16.9, 27.9],
        }, // half
        Section {
            level: 0,
            plan: [21.6, 0.0, 30.4, 4.9],
        }, // empty
        Section {
            level: 0,
            plan: [21.6, 4.9, 24.8, 7.5],
        }, // store
        Section {
            level: 0,
            plan: [24.8, 4.9, 28.1, 7.5],
        }, // hall
        Section {
            level: 0,
            plan: [21.6, 7.5, 28.1, 9.8],
        }, // hall
        Section {
            level: 0,
            plan: [28.1, 4.9, 30.4, 7.3],
        }, // half
        Section {
            level: 0,
            plan: [28.1, 7.3, 30.4, 9.8],
        }, // store
        Section {
            level: 0,
            plan: [25.3, 9.8, 30.4, 13.5],
        }, // office
        Section {
            level: 0,
            plan: [21.6, 9.8, 25.3, 13.5],
        }, // office
        Section {
            level: 0,
            plan: [21.6, 13.5, 26.3, 15.6],
        }, // office
        Section {
            level: 0,
            plan: [26.3, 13.5, 30.4, 15.6],
        }, // office
        Section {
            level: 0,
            plan: [21.6, 15.6, 25.7, 21.9],
        }, // office
    ],
};

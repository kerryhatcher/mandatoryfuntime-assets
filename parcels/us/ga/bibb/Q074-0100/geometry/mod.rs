//! 178 Spring Street: a low white-roofed block of offices and medical suites of 1967, with cars parked round it.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level. The medical
//! suite behind the glass front can be walked into. Sources are in `notes/walnut-street.md` in the research cache.

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    Mat, Scene,
    world::{
        campus::{self, Block, Look},
        home::*,
        kit::Model,
        parcel::*,
    },
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0100"],
    address: "178 Spring Street",
    evidence: &[
        Evidence {
            what: "Outline, heights of the roofs, machines on the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The front: tan-red brick, a deep band of grey upright panels all round, and in the middle a long dark-framed shop front with a double glass door",
            known: Known::Seen,
            from: "Street View of December 2026",
        },
        Evidence {
            what: "The backs, and the walls of the building on the south of the lot",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The car parks and the canopy at the north",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms of Suite B, their sizes, doors, counters and basins",
            known: Known::Seen,
            from: "Hand sketch in the planning packet of July 2025, not to scale",
        },
        Evidence {
            what: "Where in the building Suite B lies, here behind the glass front; its colours and furniture; the way into the reception",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-465.0, -236.0)],
    ..Parcel::EMPTY
};

const TAN: Ink = C(0xc9bda6);
const PANEL: Ink = C(0x8f9294);

const P1: [[f32; 2]; 4] = [[-458.6, -273.1], [-453.0, -273.1], [-453.0, -260.9], [-458.6, -260.9]];
const P2: [[f32; 2]; 4] = [[-480.2, -244.6], [-451.6, -244.6], [-451.6, -228.6], [-480.2, -228.6]];

static BLOCKS: [Block; 2] = [
    Block {
        plan: Cow::Borrowed(&P1),
        foot: -0.7,
        top: 5.7,
        wall: TAN,
        look: Look::Blank,
    },
    Block {
        plan: Cow::Borrowed(&P2),
        foot: -0.7,
        top: 5.8,
        wall: TAN,
        look: Look::Blank,
    },
];

/// The machines on the roof: place, size and the height of the roof there.
const MACHINES: [([f32; 2], [f32; 3], f32); 4] = [
    ([-463.0, -270.0], [2.4, 1.2, 1.6], 6.4),
    ([-466.0, -278.0], [1.8, 1.1, 1.4], 6.4),
    ([-464.5, -272.5], [1.8, 1.1, 1.4], 6.4),
    ([-468.0, -279.5], [1.4, 0.9, 1.2], 6.4),
];

static MODEL: LazyLock<Model> = LazyLock::new(|| HOME.model());

static DETAIL: Detail = Detail {
    at: Vec2::new(-475.0, -272.0),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || HOME.tops().into_iter().chain(campus::tops(&BLOCKS)).collect(),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0xe2e1dc));
        machines(s);
        HOME.draw(s, &MODEL);
    },
    ground: |s, tile| HOME.ground(s, tile),
};

fn machines(s: &mut Scene) {
    for (p, size, roof) in MACHINES {
        block(
            s,
            C(0x9a9d9e),
            Vec3::new(p[0], roof + size[1] / 2.0 - 0.02, p[1]),
            Vec3::X,
            size.into(),
        );
        drum(
            s,
            M(Mat::Charcoal),
            p,
            (roof + size[1] - 0.02, size[2] * 0.3),
            (roof + size[1] + 0.03, size[2] * 0.3),
            10,
            0.0,
        );
    }
}

/// What stands on the walls and the ground round it.
pub static HOME: Home = Home {
    at: [-492.0, -258.0, 0.0],
    floor: 2.4,
    coat: Coat {
        wall: C(0xa8745c),
        boards: None,
        base: C(0x8d5a48),
        trim: C(0x3a3d3f),
        shutter: C(0x2a302e),
        roof: C(0xe2e1dc),
        door: C(0x2b2e30),
    },
    // The suite, between the two ends of the block that are not known inside.
    parts: &[
        Part::new([3.0, 2.2, 18.1, 10.7], 4.0, 0.0, Crown::Flat(0.0)),
        Part::new([3.0, 10.7, 18.1, 17.7], 4.0, 0.0, Crown::Flat(0.0)),
        Part::new([3.0, 17.7, 18.1, 26.2], 4.0, 0.0, Crown::Flat(0.0)),
        Part::new([18.1, 2.2, 33.4, 26.2], 4.0, 0.0, Crown::Flat(0.0)),
    ],
    walls: &[(
        On::Left(3.0),
        &[
            hole(Kind::Glazed, &[14.35], 0.5, [0.0, 2.3]),
            hole(Kind::Fixed([2, 1]), &[12.3, 16.3], 1.2, [0.35, 2.4]),
        ],
    )],
    skins: &[
        Skin(On::Left(3.0), [2.2, 26.2], [2.75, 3.95], 0.09, PANEL),
        Skin(On::Front(2.2), [3.0, 33.4], [2.75, 3.95], 0.09, PANEL),
        Skin(On::Back(26.2), [3.0, 33.4], [2.75, 3.95], 0.09, PANEL),
        Skin(On::Right(33.4), [2.2, 26.2], [2.75, 3.95], 0.09, PANEL),
    ],
    envelope: Some(&INSIDE),
    lumps: &[
        ([23.0, 26.2, 29.1, 28.7], 2.6, 2.85, C(0xd9d9d4)),
        ([23.1, 28.4, 23.3, 28.6], -0.8, 2.6, C(0xd9d9d4)),
        ([28.8, 28.4, 29.0, 28.6], -0.8, 2.6, C(0xd9d9d4)),
    ],
    yard: Yard {
        paved: &[
            (Mat::Asphalt, &[[0.4, 34.0], [42.0, 34.6], [41.7, 29.2], [0.4, 29.2]]),
            (Mat::Asphalt, &[[0.4, 1.6], [41.6, 1.6], [41.8, -10.6], [0.4, -10.6]]),
        ],
        paths: &[
            (Mat::WhitePaint, &[[3.0, 34.0], [3.0, 29.6]], 0.1),
            (Mat::WhitePaint, &[[5.77, 34.0], [5.77, 29.6]], 0.1),
            (Mat::WhitePaint, &[[8.54, 34.0], [8.54, 29.6]], 0.1),
            (Mat::WhitePaint, &[[11.31, 34.0], [11.31, 29.6]], 0.1),
            (Mat::WhitePaint, &[[14.08, 34.0], [14.08, 29.6]], 0.1),
            (Mat::WhitePaint, &[[16.85, 34.0], [16.85, 29.6]], 0.1),
            (Mat::WhitePaint, &[[19.62, 34.0], [19.62, 29.6]], 0.1),
            (Mat::WhitePaint, &[[22.38, 34.0], [22.38, 29.6]], 0.1),
            (Mat::WhitePaint, &[[25.15, 34.0], [25.15, 29.6]], 0.1),
            (Mat::WhitePaint, &[[27.92, 34.0], [27.92, 29.6]], 0.1),
            (Mat::WhitePaint, &[[30.69, 34.0], [30.69, 29.6]], 0.1),
            (Mat::WhitePaint, &[[33.46, 34.0], [33.46, 29.6]], 0.1),
            (Mat::WhitePaint, &[[36.23, 34.0], [36.23, 29.6]], 0.1),
            (Mat::WhitePaint, &[[39.0, 34.0], [39.0, 29.6]], 0.1),
            (Mat::WhitePaint, &[[3.0, -6.2], [3.0, -10.4]], 0.1),
            (Mat::WhitePaint, &[[5.77, -6.2], [5.77, -10.4]], 0.1),
            (Mat::WhitePaint, &[[8.54, -6.2], [8.54, -10.4]], 0.1),
            (Mat::WhitePaint, &[[11.31, -6.2], [11.31, -10.4]], 0.1),
            (Mat::WhitePaint, &[[14.08, -6.2], [14.08, -10.4]], 0.1),
            (Mat::WhitePaint, &[[16.85, -6.2], [16.85, -10.4]], 0.1),
            (Mat::WhitePaint, &[[19.62, -6.2], [19.62, -10.4]], 0.1),
            (Mat::WhitePaint, &[[22.38, -6.2], [22.38, -10.4]], 0.1),
            (Mat::WhitePaint, &[[25.15, -6.2], [25.15, -10.4]], 0.1),
            (Mat::WhitePaint, &[[27.92, -6.2], [27.92, -10.4]], 0.1),
            (Mat::WhitePaint, &[[30.69, -6.2], [30.69, -10.4]], 0.1),
            (Mat::WhitePaint, &[[33.46, -6.2], [33.46, -10.4]], 0.1),
            (Mat::WhitePaint, &[[36.23, -6.2], [36.23, -10.4]], 0.1),
            (Mat::WhitePaint, &[[39.0, -6.2], [39.0, -10.4]], 0.1),
        ],
        trees: &[[-479.0, -246.5, 1.5, 9.0]],
        lot: &[
            [-449.33, -293.23],
            [-491.91, -292.32],
            [-492.55, -247.25],
            [-480.25, -247.91],
            [-480.78, -224.36],
            [-450.02, -223.95],
            [-450.63, -232.47],
            [-449.95, -246.82],
            [-449.85, -267.55],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "spring_st_178",
    storeys: &[[0.0, 2.7]],
    trim: C(0xeae8e0),
    rooms: &[
        Section {
            level: 0,
            plan: [3.0, 13.45, 6.95, 17.7],
        }, // waiting
        Section {
            level: 0,
            plan: [3.0, 10.7, 5.75, 13.45],
        }, // lab
        Section {
            level: 0,
            plan: [6.95, 14.95, 9.7, 17.7],
        }, // reception
        Section {
            level: 0,
            plan: [6.95, 13.45, 18.1, 14.95],
        }, // corridor
        Section {
            level: 0,
            plan: [5.75, 10.7, 8.0, 13.45],
        }, // patients' bath
        Section {
            level: 0,
            plan: [8.0, 10.7, 10.9, 13.45],
        }, // exam
        Section {
            level: 0,
            plan: [10.9, 10.7, 13.8, 13.45],
        }, // exam
        Section {
            level: 0,
            plan: [13.8, 10.7, 14.95, 13.45],
        }, // closet and laundry
        Section {
            level: 0,
            plan: [14.95, 10.7, 18.1, 13.45],
        }, // break room
        Section {
            level: 0,
            plan: [9.7, 14.95, 12.75, 17.7],
        }, // exam
        Section {
            level: 0,
            plan: [12.75, 14.95, 14.15, 16.3],
        }, // store
        Section {
            level: 0,
            plan: [12.75, 16.3, 14.15, 17.7],
        }, // private bath
        Section {
            level: 0,
            plan: [14.15, 14.95, 18.1, 17.7],
        }, // doctor
    ],
};

//! 971 High Street: a wooden Italianate house of about 1900 with its main gable to the street, a gable to each side, a wide flat
//! porch roof in front and a long wing behind. Street View blurs the house, so nothing here is taken from a picture of its front:
//! the shape is measured from above, and the walls, windows and colours are guessed. Its inside stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, and `v` in from it. Heights
//! are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-971.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::{
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
    washington_ave_1004::house::climb,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, entrance, flight, siding, window},
            kit::Model,
            outdoors::shrub,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0513"],
    address: "971 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the house, its gables, flat roofs, wing, porch and chimneys, and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m",
        },
        Evidence {
            what: "White flat roofs, white eaves, grey shingles, the brown low roof behind, front steps with their side blocks, walk",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "That the house is Italianate",
            known: Known::Seen,
            from: "Walking tour of the Macon Intown district",
        },
        Evidence {
            what: "Boards, colours, windows, door, columns, rails and brackets",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out, as nothing shows it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-654.0, 487.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        let mut all = vec![
            (SITE.plan(MAIN), 45.1),
            (SITE.plan(WEST), 43.9),
            (SITE.plan(EAST), 44.25),
            (SITE.plan(WING), 44.5),
            (SITE.plan(NOOK), 43.4),
            (SITE.plan(LEAN), 42.05),
        ];
        all.extend(DECKS.map(|part| (SITE.plan(part), 39.27)));
        all
    },

    contents: draw,
    ground: |s, tile: IVec2| {
        for part in WALKS {
            s.lay(tile, Mat::Paver, &SITE.plan(part), 1);
        }
    },
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-654.44, 498.84, -24.2));

const TRIM: Ink = C(0xefeee9);
const SHADE: Ink = C(0xc4c3bd);
const ROOF: Ink = C(0x6b706b);
const DECK: Ink = C(0xe6e2d8);
const RUST: Ink = C(0x75695c);
const BRICK: Ink = M(Mat::RedBrick);
const BOARDS: [Ink; 4] = [C(0xe5e3da), C(0xc6c4ba), TRIM, SHADE];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SHADE,
};
const TALL: Sash = Sash {
    panes: [2, 1],
    shutters: false,
    cornice: true,
};
const SMALL: Sash = Sash {
    panes: [1, 1],
    shutters: false,
    cornice: false,
};
const DARK: [Ink; 2] = [C(0x3b2a20), C(0x281b14)];

/// The part with its gable to the street, and the ones that stand out to the west and to the east.
const MAIN: [f32; 4] = [0.5, 1.6, 9.3, 14.0];
const WEST: [f32; 4] = [-0.65, 2.6, 0.51, 6.4];
const EAST: [f32; 4] = [9.29, 1.6, 11.7, 10.0];
/// The long wing behind, its forward corner at the east, and the low part along its western side.
const WING: [f32; 4] = [3.35, 13.99, 10.2, 23.1];
const NOOK: [f32; 4] = [9.29, 12.1, 10.2, 14.0];
const LEAN: [f32; 4] = [0.8, 13.99, 3.36, 22.4];
/// The floor of the porch, and its roof: the wide front, the wider part at the wall, and the end along the western side.
const PORCH: [[f32; 4]; 3] = [
    [0.6, -2.1, 10.7, -0.7],
    [-0.5, -0.7, 11.6, 1.61],
    [-0.5, 1.6, 0.51, 2.61],
];
const DECKS: [[f32; 4]; 3] = [
    [0.35, -2.35, 10.95, -1.0],
    [-0.75, -1.0, 11.9, 1.6],
    [-0.75, 1.6, 0.5, 2.6],
];
const FOOT: f32 = 33.6;
const FLOOR: f32 = 35.15;
const EAVES: f32 = 42.75;
const BEAM: f32 = 38.6;
const COLUMNS: [[f32; 2]; 6] = [
    [0.9, -1.8],
    [3.8, -1.8],
    [7.1, -1.8],
    [10.4, -1.8],
    [-0.2, -0.4],
    [11.3, -0.4],
];
const MIDDLE: f32 = 2.35;
const STEPS: [f32; 2] = [-3.5, -2.1];
/// The brick steps in the bank at the pavement.
const CLIMB: [[f32; 2]; 2] = [[-15.2, 32.55], [-12.5, 33.55]];
const WALKS: [[f32; 4]; 2] = [[1.35, -12.5, 3.5, -3.5], [1.35, -16.3, 3.5, -15.2]];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for (part, top) in [
        (MAIN, EAVES - 0.05),
        (WEST, EAVES - 0.05),
        (EAST, EAVES - 0.05),
        (WING, EAVES - 0.05),
        (NOOK, EAVES - 0.05),
        (LEAN, 41.25),
    ] {
        let [u0, v0, u1, v1] = part;
        m.solid(
            Mat::RedBrick,
            SITE.plan([u0 + 0.03, v0 + 0.03, u1 - 0.03, v1 - 0.03]),
            FOOT,
            FLOOR - 0.2,
        );
        m.solid(Mat::Trim, SITE.plan(part), FLOOR - 0.2, top);
    }
    for part in PORCH {
        let [u0, v0, u1, v1] = part;
        m.floor(SITE.plan(part), FLOOR, 0.16, Mat::PaintGrey, Mat::Pine);
        m.solid(
            Mat::RedBrick,
            SITE.plan([u0 + 0.07, v0 + 0.07, u1 - 0.07, v1]),
            FOOT,
            FLOOR - 0.15,
        );
    }
    let (foot, head) = (SITE.at(MIDDLE, STEPS[0]), SITE.at(MIDDLE, STEPS[1]));
    let ground = map::ground(foot);
    flight(&mut m, foot, head, 2.1, [ground, FLOOR], Mat::Slate);
    for u in [MIDDLE - 1.3, MIDDLE + 1.3] {
        m.solid(
            Mat::Slate,
            SITE.plan([u - 0.24, STEPS[0], u + 0.24, STEPS[1]]),
            ground - 0.3,
            FLOOR - 0.12,
        );
    }
    climb(&mut m, &SITE, MIDDLE + 0.07, 2.1, CLIMB, Mat::RedBrick);
    m
});

/// The rails: from the steps round the eastern end, and round the western end to the steps.
fn rails() -> [Vec<[f32; 2]>; 2] {
    [
        vec![[3.95, -1.8], [10.4, -1.8], [10.4, -0.4], [11.3, -0.4], [11.3, EAST[1]]],
        vec![[-0.2, WEST[1]], [-0.2, -0.4], [0.9, -0.4], [0.9, -1.65]],
    ]
}

/// `[u, v, size]` of each shrub before the porch.
const SHRUBS: [[f32; 3]; 4] = [[5.0, -2.9, 0.4], [6.5, -2.9, 0.42], [8.0, -2.9, 0.4], [9.6, -2.9, 0.42]];

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    walls(s);
    porch(s);
    roofs(s);
    for [u, v, size] in SHRUBS {
        shrub(s, SITE.at(u, v), size, Mat::DarkLeaf);
    }
}

fn walls(s: &mut Scene) {
    let (upper, lower) = ([39.95, 41.95], [FLOOR + 0.5, FLOOR + 2.8]);
    let y = [FLOOR - 0.19, FLOOR, EAVES - 0.3];
    let f = SITE.facing(MAIN[1]);
    siding(s, BOARDS, f, [MAIN[0], EAST[2]], y);
    entrance(s, &PAINT, f, MIDDLE, [FLOOR, FLOOR + 2.8], DARK);
    for u in [5.0, 7.6, 10.5] {
        window(s, &PAINT, f, [u, 0.45], lower, TALL);
    }
    for u in [MIDDLE, 4.9, 7.45, 10.5] {
        window(s, &PAINT, f, [u, 0.42], upper, TALL);
    }
    siding(s, BOARDS, SITE.facing(WEST[1]), [WEST[0], WEST[2]], y);
    let west = SITE.left(WEST[0]);
    siding(s, BOARDS, west, [-WEST[3], -WEST[1]], y);
    siding(s, BOARDS, SITE.behind(WEST[3]), [-WEST[2], -WEST[0]], y);
    let side = SITE.left(MAIN[0]);
    siding(s, BOARDS, side, [-MAIN[3], -WEST[3]], y);
    let east = SITE.right(EAST[2]);
    siding(s, BOARDS, east, [EAST[1], EAST[3]], y);
    siding(s, BOARDS, SITE.behind(EAST[3]), [-EAST[2], -EAST[0]], y);
    let wing = SITE.right(WING[2]);
    siding(s, BOARDS, wing, [NOOK[1], WING[3]], y);
    for y in [upper, lower] {
        for v in [3.55, 5.45] {
            window(s, &PAINT, west, [-v, 0.38], y, TALL);
        }
        for v in [8.6, 11.8] {
            window(s, &PAINT, side, [-v, 0.42], y, TALL);
        }
        for v in [3.6, 7.5] {
            window(s, &PAINT, east, [v, 0.42], y, TALL);
        }
        for v in [15.6, 18.4, 21.2] {
            window(s, &PAINT, wing, [v, 0.42], y, TALL);
        }
    }
    let back = SITE.behind(WING[3]);
    siding(s, BOARDS, back, [-WING[2], -WING[0]], y);
    for u in [5.0, 8.5] {
        window(s, &PAINT, back, [-u, 0.42], upper, TALL);
        window(s, &PAINT, back, [-u, 0.42], lower, TALL);
    }
    // The low part along the wing.
    let y = [FLOOR - 0.19, FLOOR, 41.15];
    let west = SITE.left(LEAN[0]);
    siding(s, BOARDS, west, [-LEAN[3], -LEAN[1]], y);
    siding(s, BOARDS, SITE.behind(LEAN[3]), [-WING[0], -LEAN[0]], y);
    for v in [15.8, 18.4, 21.0] {
        window(s, &PAINT, west, [-v, 0.4], lower, TALL);
        window(s, &PAINT, west, [-v, 0.38], [39.5, 40.8], SMALL);
    }
}

fn porch(s: &mut Scene) {
    for [u, v] in COLUMNS {
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.16, u + 0.16],
            [FLOOR, FLOOR + 0.3],
            [v - 0.16, v + 0.16],
        );
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.115, u + 0.115],
            [FLOOR + 0.3, BEAM - 0.24],
            [v - 0.115, v + 0.115],
        );
        SITE.cuboid(s, TRIM, [u - 0.16, u + 0.16], [BEAM - 0.24, BEAM], [v - 0.16, v + 0.16]);
    }
    for line in rails() {
        balusters(s, TRIM, &SITE, &line, FLOOR);
    }
    let beam = [
        [-0.2, WEST[1]],
        [-0.2, -0.4],
        [0.9, -0.4],
        [0.9, -1.8],
        [10.4, -1.8],
        [10.4, -0.4],
        [11.3, -0.4],
        [11.3, EAST[1]],
    ];
    SITE.run(s, TRIM, &beam, [-0.12, 0.12], [BEAM, 38.96]);
    let edge = [
        [-0.75, WEST[1]],
        [-0.75, -1.0],
        [0.35, -1.0],
        [0.35, -2.35],
        [10.95, -2.35],
        [10.95, -1.0],
        [11.9, -1.0],
        [11.9, EAST[1]],
    ];
    SITE.run(s, TRIM, &edge, [-0.44, 0.0], [38.96, 39.12]);
    SITE.run(s, TRIM, &edge, [-0.2, 0.06], [39.12, 39.26]);
    for [u0, v0, u1, v1] in DECKS {
        let corners = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
        SITE.level(s, TRIM, &corners, 38.955, false);
        SITE.level(s, DECK, &corners, 39.2, true);
    }
}

/// A white frieze under the eaves with small brackets.
fn frieze(s: &mut Scene, f: Face, across: [f32; 2]) {
    slab(s, TRIM, f, across, [EAVES - 0.36, EAVES - 0.02], [0.0, 0.05]);
    let count = ((across[1] - across[0]) / 0.9).max(1.0) as usize;
    for i in 0..count {
        let u = across[0] + (across[1] - across[0]) * (i as f32 + 0.5) / count as f32;
        slab(
            s,
            TRIM,
            f,
            [u - 0.05, u + 0.05],
            [EAVES - 0.28, EAVES - 0.025],
            [0.05, 0.28],
        );
    }
}

fn roofs(s: &mut Scene) {
    let paint = [ROOF, TRIM, BOARDS[0]];
    let low = EAVES + 0.02;
    SITE.gable(s, paint, [0.1, 1.15, 9.7, 14.4], true, [low, 45.08], 0.45);
    SITE.gable(s, paint, [-1.05, 2.2, 2.7, 6.8], false, [low + 0.01, 43.88], 0.4);
    SITE.gable(s, paint, [6.6, 4.95, 12.1, 10.4], false, [low + 0.015, 44.22], 0.4);
    SITE.gable(s, paint, [3.0, 11.8, 10.6, 23.5], true, [low + 0.005, 44.48], 0.4);
    // The flat roof between the front and the eastern gable.
    SITE.level(
        s,
        DECK,
        &[[8.7, 1.15], [12.1, 1.15], [12.1, 5.1], [8.7, 5.1]],
        42.89,
        true,
    );
    SITE.level(
        s,
        TRIM,
        &[[MAIN[2], 1.15], [12.1, 1.15], [12.1, 10.3], [MAIN[2], 10.3]],
        EAVES - 0.01,
        false,
    );
    SITE.run(
        s,
        TRIM,
        &[[9.72, 1.15], [12.1, 1.15], [12.1, 4.95]],
        [-0.12, 0.03],
        [EAVES - 0.1, 42.93],
    );
    // The low brown roof along the wing.
    SITE.slope(
        s,
        [RUST, TRIM],
        &[
            [0.4, 41.33, 14.0],
            [0.4, 41.33, 22.8],
            [3.36, 42.0, 22.8],
            [3.36, 42.0, 14.0],
        ],
    );
    // White gutters along the western eaves, and boards along the gables.
    SITE.run(
        s,
        TRIM,
        &[[0.1, 14.4], [0.1, 6.8]],
        [-0.1, 0.03],
        [EAVES - 0.1, low + 0.02],
    );
    for (f, middle, half, tip, over) in [
        (SITE.facing(MAIN[1]), 4.9, 4.8, 45.08, 0.45),
        (SITE.left(WEST[0]), -4.5, 2.3, 43.88, 0.4),
        (SITE.right(EAST[2]), 7.675, 2.725, 44.22, 0.4),
        (SITE.behind(WING[3]), -6.8, 3.8, 44.48, 0.4),
    ] {
        for way in [-1.0, 1.0] {
            bar(
                s,
                TRIM,
                f,
                [middle + way * half, low - 0.02],
                [middle, tip - 0.12],
                0.2,
                [over - 0.07, over],
            );
            slab(
                s,
                TRIM,
                f,
                [middle + way * (half - 0.4) - 0.4, middle + way * (half - 0.4) + 0.4],
                [EAVES - 0.2, EAVES - 0.015],
                [0.05, over - 0.02],
            );
        }
    }
    window(s, &PAINT, SITE.facing(MAIN[1]), [4.9, 0.3], [43.1, 44.0], SMALL);
    for (f, across) in [
        (SITE.facing(MAIN[1]), [MAIN[0], EAST[2]]),
        (SITE.left(WEST[0]), [-WEST[3], -WEST[1]]),
        (SITE.left(MAIN[0]), [-MAIN[3], -WEST[3]]),
        (SITE.right(EAST[2]), [EAST[1], EAST[3]]),
        (SITE.right(WING[2]), [NOOK[1], WING[3]]),
        (SITE.behind(WING[3]), [-WING[2], -WING[0]]),
    ] {
        frieze(s, f, across);
    }
    SITE.chimney(s, BRICK, [5.85, 7.1], [0.42, 0.36], [44.2, 46.5]);
    SITE.chimney(s, BRICK, [5.85, 19.3], [0.55, 0.42], [43.7, 46.3]);
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [MIDDLE, -16.0],
        [-2.4, -16.5, 13.6, 24.6],
        &[
            ("the door", [MIDDLE, 0.9], FLOOR),
            ("the eastern end of the porch", [10.6, 0.8], FLOOR),
            ("the back", [6.8, 23.9], map::ground(SITE.at(6.8, 23.9))),
        ],
    );
}

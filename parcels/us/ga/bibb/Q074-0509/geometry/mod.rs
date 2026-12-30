//! 1044 to 1090 Washington Avenue, "College Hill Commons": a brick corner building with battlements, number 1090, whose
//! front room can be walked into, and a long low row of offices that is cut into the hill beside it.
//!
//! Both use the axes of the corner building: `u` runs to the west along Washington Avenue from its north-eastern corner,
//! and `v` to the south, in from the street. So the low row has a negative `u`. Heights are above the lab's floor, 103.0 m
//! above sea level. Sources are in `docs/research/washington-ave-901-1044-1083.md`.

mod corner;
mod grounds;
mod room;
mod row;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            facade::{Gap, brickwork, cloth, wall_lantern},
            house::Site,
            kit::Model,
            outdoors,
            parcel::*,
            yard,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0509"],
    address: "1044 Washington Ave",
    also: &[Vec2::new(-722.0, 450.0)],
    evidence: &[
        Evidence {
            what: "Outlines and heights of both buildings. The corner building is about 2 m deeper than on the map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, to about 0.3 m",
        },
        Evidence {
            what: "Corner building, front and western side: plaster, arches, door, cornice with gilt letters, brick, windows, battlements, round windows, hanging sign, awning",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Terrace with its iron fence, benches and flower tubs, brick box, lids",
            known: Known::Seen,
            from: "Google Street View, June 2023, and the county aerial photo of 2025",
        },
        Evidence {
            what: "Low row: walls, letters, awnings, doors, windows, porch on a square column, lanterns, downpipes",
            known: Known::Seen,
            from: "Photo of the county's blight survey of 2017, and Google Street View, June 2023",
        },
        Evidence {
            what: "Machines on the roofs",
            known: Known::Measured,
            from: "County aerial photo of 2025, set back by the lidar, to about 0.7 m",
        },
        Evidence {
            what: "Car park, its lines, islands, planted square",
            known: Known::Measured,
            from: "County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front room of 1090: mosaic floor, counter, niche with shelves, steel cooler, old brick, dark window frames, chandelier, stools",
            known: Known::Seen,
            from: "News photos of 2017 in The Mercer Cluster and GPB News",
        },
        Evidence {
            what: "Size of that room, the room east of it, and the exact places of windows and doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows over the eastern end of the front, back walls. The other rooms are left out, as nothing shows them",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-757.5, 444.0),
    open_ground: false,

    cellars: || vec![(SITE.plan([PARTY[0], 0.02, WIDE - 0.05, BACK]), FLOOR)],
    doors: room::doors,

    tops: || {
        let mut all = vec![(SITE.plan([-0.1, -0.3, WIDE + 0.3, DEEP]), 42.7)];
        all.extend(
            row::PARTS
                .iter()
                .map(|(outline, top)| (SITE.outline(outline), top + 1.5)),
        );
        all
    },

    contents: |s| {
        MODEL.draw(s);
        corner::draw(s);

        row::draw(s);
        grounds::draw(s);
    },
    ground: |s, tile| grounds::LOT.lay(s, tile),
};

const PLASTER: Ink = C(0xcfcfcd);
const BRICK: Ink = M(Mat::RedBrick);
const BLACK: Ink = C(0x1e2023);
const DARK: Ink = C(0x54595e);
const GILT: Ink = C(0xc09a55);
const LINTEL: Ink = C(0xb9ad97);
const CLEAR: Ink = M(Mat::ClearGlass);

const WIDE: f32 = 16.55;
const DEEP: f32 = 16.9;
const FOOT: f32 = 30.6;
/// The floor inside 1090, and its ceiling.
const FLOOR: f32 = 31.42;

/// The cornice over the ground floor, from its foot to its top, and the top of the plaster band over it.
const CORNICE: [f32; 2] = [35.3, 36.2];
const BAND: f32 = 36.95;
const ROOF: f32 = 40.7;
/// The top of the brick between the battlements, and of that of the tower.
const WALL: f32 = 41.0;
const TOWER_WALL: f32 = 41.9;
/// How far the tower runs from the corner along each street.
const TOWER: f32 = 4.6;
/// The middle of the door of 1090, and half its bay.
const DOOR: f32 = 10.9;
const BAY: f32 = 1.3;
/// The arched windows: two in the front, one in the west. Each has its middle and half its width.
const ARCHES: [[f32; 2]; 2] = [[7.3, 1.2], [14.3, 1.2]];
const WEST_ARCH: [f32; 2] = [1.95, 0.85];
/// The wide opening to the terrace, and the window at the counter, from and to along `v`.
const OPENING: [f32; 2] = [3.4, 7.6];
const WINDOW: [f32; 2] = [9.3, 10.6];
/// The glass begins here in the front, at the terrace and at the counter, and ends here.
const SILL: f32 = FLOOR + 0.65;
const TERRACE: f32 = 32.42;
const HIGH_SILL: f32 = 32.6;
const HEAD: f32 = 35.1;
/// The walls east of the two rooms and between them, and the wall behind them: the near and the far side of each.
const PARTY: [f32; 2] = [4.95, 5.1];

const BACK: f32 = 11.2;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-751.47, 434.84, 168.9));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let m = Model::default();

    m
});

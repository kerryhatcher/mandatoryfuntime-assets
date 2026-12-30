//! Centenary United Methodist Church, 1290 College Street, at the corner of Ash Street: red brick with two white
//! Ionic porches, and a bell tower between them.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level.
//! The front faces `-x`. Sources are in `docs/research/centenary-united-methodist-church.md`.

mod front;
mod inside;
mod sides;

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            kit::Model,
            outdoors::{handrail, rect, shrub, steps},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "1290 College Street",
    evidence: &[
        Evidence {
            what: "Outline, parapets, hipped roof with its eight-sided end, and the tower's size and height",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front: tower with its louvred bell arches, pediment and name panel, porches with paired Ionic columns, white panelled doors under a round light, stained glass in the bay, sign on the lawn",
            known: Known::Seen,
            from: "Photo of 2010 on housesofworship.blogspot.com, and two of 2025 on maconreligiouscommunities.com",
        },
        Evidence {
            what: "Walks from the sidewalk to the two porches, beds and clipped shrubs",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Heights of the porch floor, columns, windows and bands",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Both long sides and the back: number and shape of the windows, and the doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sanctuary: cream walls, white columns, ribbed white ceiling, chancel recess with a gabled panel and cross, doors and round-headed windows beside it, banners, flower stands, dark pews with racks, wooden floor",
            known: Known::Seen,
            from: "Photo of 2025 on maconreligiouscommunities.com",
        },
        Evidence {
            what: "Four columns of pews about six rows deep, the far left one small and for families; chandelier; children's table; piano on the right; podium on a small stage; quilt of the seasons on the right wall; seats upstairs; stained glass with ovals",
            known: Known::Seen,
            from: "Text and photos of a visit, 19 November 2025, maconreligiouscommunities.com",
        },
        Evidence {
            what: "All sizes inside, the narthex, the stair, the shape of the gallery, the vestries, and the glass of the great windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The basement and the buildings next door are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-970.0, 1557.5),
    open_ground: false,

    cellars: Vec::new,
    doors: inside::doors,

    tops: || {
        masses()
            .into_iter()
            .map(|m| (m.0, m.2))
            .chain(PORCHES.map(|p| (rect(p), PARAPET)))
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
        sides::draw(s);
    },
    ground: |s, tile| {
        for z in DOORS {
            s.lay(
                tile,
                Mat::Concrete,
                &rect([-993.0, z - 1.7, FOOT_OF_STEPS + 0.3, z + 1.7]),
                2,
            );
        }
        for bed in [
            [-989.4, 1553.0, -986.2, 1561.8],
            [-989.4, 1566.4, -985.6, 1569.6],
            [-985.6, 1568.2, -961.0, 1569.8],
        ] {
            s.lay(tile, Mat::Mulch, &rect(bed), 1);
        }
    },
};

const BRICK_RED: Ink = M(Mat::RedBrick);
const WHITE: Ink = C(0xe9e8e2);
/// The weathered stone of the tower.
const STONE: Ink = C(0xa59a80);
const RED_TILE: Ink = C(0x9a4a3a);

/// The line that the front is the same on both sides of.
const MIDDLE: f32 = 1557.5;
/// The middles of the two doorways.
const DOORS: [f32; 2] = [1550.7, 1564.3];
const BODY: [f32; 4] = [-981.2, 1547.1, -955.5, 1567.8];
/// The half of an octagon at the back.
const BACK: [[f32; 2]; 4] = [[-955.5, 1547.1], [-955.5, 1567.8], [-949.9, 1562.5], [-949.9, 1553.0]];
const PORCHES: [[f32; 4]; 2] = [[-985.4, 1547.1, -981.2, 1554.4], [-985.4, 1560.6, -981.2, 1567.8]];
const TOWER: [f32; 4] = [-985.6, 1554.4, -979.9, 1560.6];
const PORCH_FLOOR: f32 = 29.2;
const FOOT_OF_STEPS: f32 = -988.4;
/// The underside of the white band over the columns, its top, and the top of the brick wall above.
const ARCHITRAVE: f32 = 35.0;
const CORNICE: f32 = 36.9;
const PARAPET: f32 = 38.0;
const DECK: f32 = 37.4;
const EAVES: f32 = 39.0;
const RIDGE: f32 = 43.9;
const TOWER_TOP: f32 = 52.0;
const SPIRE: f32 = 56.8;

/// Each part that stands on the ground, with its foot and its highest point.
fn masses() -> [(Vec<[f32; 2]>, f32, f32); 3] {
    [
        (rect(BODY), 23.5, RIDGE),
        (BACK.to_vec(), 23.5, DECK + 0.4),
        (rect(TOWER), 26.0, SPIRE),
    ]
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();

    for (porch, z) in PORCHES.into_iter().zip(DOORS) {
        m.floor(rect(porch), PORCH_FLOOR, 2.4, Mat::Concrete, Mat::RedBrick);
        let (foot, head) = (Vec2::new(FOOT_OF_STEPS, z), Vec2::new(porch[0], z));
        let rise = [map::ground(foot), PORCH_FLOOR];
        steps(&mut m, foot, head, 3.2, rise, Mat::Concrete);
        for side in [-1.75, 1.75] {
            m.solid(
                Mat::RedBrick,
                rect([foot.x + 0.4, z + side - 0.16, head.x, z + side + 0.16]),
                26.0,
                PORCH_FLOOR + 0.02,
            );
            let aside = Vec2::new(0.0, side);
            handrail(&mut m, foot + aside, head + aside, rise, Mat::Metal);
        }
    }
    m
});

/// The corners of the roof: its eaves from the north-west corner round by the back, and the ends of its ridge.
const EDGE: [[f32; 2]; 8] = [
    [-980.6, 1549.0],
    [-960.0, 1549.0],
    [-955.4, 1551.0],
    [-951.5, 1555.0],
    [-951.5, 1560.4],
    [-955.4, 1564.2],
    [-960.0, 1566.0],
    [-980.6, 1566.0],
];
const RIDGE_ENDS: [f32; 2] = [-972.2, -957.5];

/// The sheets of the roof.
fn sheets() -> Vec<Vec<Vec3>> {
    let low = |i: usize| Vec3::new(EDGE[i % 8][0], EAVES, EDGE[i % 8][1]);
    let [front, back] = RIDGE_ENDS.map(|x| Vec3::new(x, RIDGE, MIDDLE));
    let mut all = vec![
        vec![low(0), low(1), back, front],
        vec![low(6), low(7), front, back],
        vec![low(7), low(0), front],
    ];
    all.extend((1..6).map(|i| vec![low(i), low(i + 1), back]));
    all
}

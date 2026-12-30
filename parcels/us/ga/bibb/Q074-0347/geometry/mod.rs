//! 853 Washington Avenue: a large white house of boards on a high lower floor, with a porch round its corner.
//!
//! Its own axes have `u` to the east from its western side, and `v` in to the north from the front of its western wing. Heights
//! are above the lab's floor, 103.0 m above sea level. The porch, the deck behind, the living room at
//! the side door and a room on the lower floor can be walked into, the other rooms are closed. Sources are in `docs/research/washington-ave-853.md`.

mod front;
mod grounds;
mod lower;
mod porch;
mod room;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            house::{Site, balusters},
            kit::Model,
            outdoors::{self, handrail, shrub, steps},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0347"],
    address: "853 Washington Ave",
    evidence: &[
        Evidence {
            what: "Outline, eaves, roofs, chimneys, porch and the low part behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Front and east side: boards, bay, porch, windows, doors, trim and colours",
            known: Known::Seen,
            from: "A street picture from the owner of the game",
        },
        Evidence {
            what: "Living room: white walls, fireplace, shelves, windows with grey curtains, grey floor, fan",
            known: Known::Seen,
            from: "A small picture from a cached copy of a listing of the house for sale",
        },
        Evidence {
            what: "That this room is in the eastern wing: the chimney and windows fit there. The other rooms are left out",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sizes of windows, doors, posts and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Western side: windows on three floors, the dark tall one, the door of the lower floor with its lamp, and the lamp on the pavement",
            known: Known::Seen,
            from: "The owner's photos IMG_7499 and 7505 of 28 December 2026. Places worked out from the corners of the house, to about 0.2 m; the lamp on the pavement to about 1 m",
        },
        Evidence {
            what: "The back, but for the deck",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Room on the lower floor: dark grey walls, white boards and frames, two windows, grey floor",
            known: Known::Seen,
            from: "A news photo of 2018, sent by the owner of the game",
        },
        Evidence {
            what: "That the lower room is in the western wing, its size and its floor",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Deck behind and its stair, the concrete yard, the pole in front",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Lamps, bins, stone post, marker, letter box, porch swing, air conditioner, brick wall at the drive, bushes",
            known: Known::Seen,
            from: "A street picture from the owner of the game, placed by working out where its camera stood",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-430.0, 290.0),
    open_ground: false,

    cellars: || vec![lower::cellar()],
    doors: || room::doors().into_iter().chain(lower::doors()).collect(),

    tops: || {
        campus::tops(&BLOCKS)
            .into_iter()
            .chain([
                (SITE.plan([7.2, 7.5, 16.5, 13.6]), EAVES),
                (SITE.plan([0.0, 0.0, 5.5, 9.9]), EAVES),
            ])
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
        porch::draw(s);

        grounds::draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &SITE.plan([1.6, -5.6, 16.6, 0.0]), 1);
        s.lay(
            tile,
            Mat::Concrete,
            &SITE.plan([porch::STEPS - 0.8, -6.0, porch::STEPS + 0.8, porch::FOOT_OF_STEPS + 0.1]),
            2,
        );
        s.lay(tile, Mat::Mulch, &SITE.plan(grounds::BEDS), 1);
        for plan in [grounds::PARKING, grounds::DRIVE] {
            s.lay(tile, Mat::Concrete, &SITE.plan(plan), 1);
        }
    },
};

const WHITE: Ink = C(0xe9e9e6);
const LINE: Ink = C(0xc3c5c6);
const TRIM: Ink = C(0xf3f2ee);
const SHADE: Ink = C(0xcfd0cf);
const BRICK: Ink = C(0x94513f);
const ROOF: Ink = C(0x4b4e53);
const GLASS: Ink = C(0xb9c0c4);
const GREEN: Ink = C(0x8cc3b0);

const FOOT: f32 = 19.4;
/// The main floor and the porch.
const FLOOR: f32 = 24.5;
const EAVES: f32 = 32.4;
const TOP: f32 = 34.95;
/// The low part at the back.
const LOW: f32 = 28.4;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-436.5, 296.4, 0.0));

/// The western wing behind the lower room, the middle, the floor below the living room, the low part behind, and the bay in front.
static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: [f32; 4], top: f32| Block {
        plan: Cow::Owned(SITE.plan(plan)),
        foot: FOOT,
        top,
        wall: WHITE,
        look: Look::Blank,
    };
    let mut all = vec![
        block([0.0, 6.9, 5.5, 9.9], EAVES),
        block([5.5, 2.5, 13.0, 7.5], EAVES),
        block([5.5, 7.5, 8.2, 9.9], EAVES),
        block([7.2, 9.9, 8.2, 13.6], EAVES),
        block([8.2, 7.5, 16.5, 13.6], FLOOR - 0.15),
        block([0.0, 9.9, 7.2, 12.9], LOW),
    ];
    all.push(Block {
        plan: Cow::Owned(SITE.outline(&front::BAY)),
        foot: FOOT,
        top: front::BAY_TOP,
        wall: WHITE,
        look: Look::Blank,
    });
    all
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    porch::build(&mut m);

    grounds::build(&mut m);
    for door in room::doors().into_iter().chain(lower::doors()) {
        m.stops(&door, true);
    }
    m
});

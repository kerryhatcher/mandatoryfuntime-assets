//! 478 Poplar Street, the Lofts at Poplar Pointe: four brick store buildings in a row, with shops below and flats above.
//!
//! Its own axes have `u` to the west along Poplar Street from the alley, and `v` in from the street to the south.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/poplar-st-478.md`.

mod back;
mod front;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0370"],
    address: "478 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the walls between the four buildings, heights and slopes of the roofs, and what stands on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: windows, rows of brick arches, shop fronts, stair doors with lanterns, and paints",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 5 December 2019, and three photos on NewTown Macon's loft pages",
        },
        Evidence {
            what: "Sizes on the front, scaled from those photos and the measured walls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which windows of the building by the alley are arched, the back walls and doors, and most of the Third Street side",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(256.0, 365.0),
    open_ground: false,

    cellars: || front::doorways().map(|(plan, y)| (SITE.outline(&plan), y)).collect(),
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, END, REAR]), 6.7),
            (SITE.plan([0.05, REAR, WING, YARD]), 0.3),
            (SITE.plan([WING, REAR, END, FAR]), 4.9),
        ]
    },

    contents: |s| {
        front::draw(s);
        back::draw(s);
    },
    ground: back::beds,
};

const FOOT: f32 = -5.8;
/// The walls between the four buildings, from the alley to Third Street.
const ENDS: [f32; 5] = [0.0, 15.8, 31.8, 48.0, END];
const END: f32 = 65.0;
/// The pavement before each.
const GROUND: [f32; 4] = [-5.15, -4.85, -4.55, -4.3];
/// How deep the doorways of the shops are, the buildings, the low rooms behind, and the wing by Third Street.
const DEEP: f32 = 1.6;
const REAR: f32 = 20.6;
const YARD: f32 = 25.0;
const FAR: f32 = 31.0;
const WING: f32 = 56.4;

const BRICK: Ink = C(0x7a4238);
const DARK_BRICK: Ink = C(0x5a3029);
const CREAM: Ink = C(0xd0c496);
const OLIVE: Ink = C(0x76784f);
const MAROON: Ink = C(0x6f2d33);
const STONE: Ink = C(0xaeaaa0);
const GLASS: Ink = C(0x33404d);
const BLIND: Ink = C(0x8fa0ae);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(288.0, 352.1, 180.0));

/// A sash in a cream casing, with a stone sill.
fn cased(s: &mut Scene, f: Face, o: &Gap, blind: Option<(Ink, f32)>) {
    casing(s, CREAM, f, o, 0.09);
    glazed(
        s,
        f,
        &o.inset(0.09),
        0.15,
        Sash {
            frame: MAROON,
            glass: GLASS,
            panes: [1, 1],
            blind,
        },
    );
    sill(s, STONE, f, o);
}

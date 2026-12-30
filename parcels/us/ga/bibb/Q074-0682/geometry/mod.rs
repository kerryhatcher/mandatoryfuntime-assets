//! 504 Second Street: three storeys of red brick with a cut corner, where Second Street meets Poplar Street.
//!
//! Its own axes have `u` to the west along Poplar Street, from its neighbour to Second Street, and `v` in from Poplar Street to
//! the south. Heights are above the lab's floor, 103.0 m above sea level. It is closed: no picture of the inside was found.
//! The two-storey shops behind it are 512 and 518 Second Street, another lot. Sources are in `docs/research/second-st-504.md`.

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
    numbers: &["Q074-0682"],
    address: "504 Second St",
    evidence: &[
        Evidence {
            what: "Outline, the cut corner, the top of the walls, the slope of the roof, its step and its machines",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Red brick, windows with white hoods, brick cornice, five white stones over the corner door, white door on Poplar Street",
            known: Known::Seen,
            from: "KartaView photos of 30 December 2020, sequence 3396665, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "The shop window on Poplar Street, which was boarded up in the photos, and the doors on Second Street",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows at the back; the inside is left out, as no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(35.0, 361.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.outline(&OUTLINE), TOP)],

    contents: front::draw,
    ground: |_, _| {},
};

const WIDE: f32 = 9.05;
const REAR: f32 = 14.4;
const FOOT: f32 = -1.0;
const TOP: f32 = 15.4;
/// Where the corner is cut, along Poplar Street and along Second Street.
const CUT: [f32; 2] = [2.8, 2.6];
const OUTLINE: [[f32; 2]; 5] = [
    [0.0, 0.0],
    [WIDE - CUT[0], 0.0],
    [WIDE, CUT[1]],
    [WIDE, REAR],
    [0.0, REAR],
];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(39.2, 353.5, 180.0));

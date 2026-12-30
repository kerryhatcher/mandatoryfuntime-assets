//! The park in the median of Poplar Street between 1st and 2nd Streets: two rows of trees on a lawn, a market
//! pavilion on a brick floor at the mid-block crossing, seven concrete blocks that stand for cotton bales, and a
//! "MACON" sign by 2nd Street. See `docs/research/poplar-street-parks.md`.

use glam::{IVec2, Vec2, Vec3};

use crate::{
    city::{
        Mat, Scene,
        world::{
            outdoors::{self, rect, up},
            parcel::*,
            poplar_parks::{self as parks, Pavilion},
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Poplar Street median, 1st to 2nd Street",
    evidence: &[
        Evidence {
            what: "Places of the pavilion, brick paving, concrete blocks, trees, shrubs, stone pad and sign",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Slope and height of the pavilion roof",
            known: Known::Measured,
            from: "Lidar survey flown December 2019 to February 2020",
        },
        Evidence {
            what: "Brick piers, black posts and braces, bollards, lamps and the blocks' form",
            known: Known::Seen,
            from: "Google Street View of June 2023, shown by the owner",
        },
        Evidence {
            what: "Number and spacing of the piers, the bollards' places and heights of the blocks, lamps and trees",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sign's size and the colours of its letters",
            known: Known::Seen,
            from: "Wikimedia Commons photo of 3 September 2021, from 2nd Street",
        },
        Evidence {
            what: "The stone pad's carving, left plain, and the letters set in the brick by the pavilion, left blank",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-63.0, 326.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![PAVILION.top()],

    contents: draw,
    ground: paint,
};

pub const PAVILION: Pavilion = Pavilion {
    roof: [-65.0, 320.1, -58.7, 332.5],
    along_x: true,
    heights: [4.85, 3.65],
    rows: [-63.7, -59.2],
    piers: 6,
};
/// Its crossing's middle.
const CROSSING: f32 = -61.2;

/// The concrete blocks, as rectangles.
const BALES: [[f32; 4]; 7] = [
    [-77.1, 319.9, -74.9, 321.7],
    [-71.8, 319.9, -69.2, 321.7],
    [-55.3, 319.9, -52.7, 321.7],
    [-49.8, 319.9, -47.3, 321.7],
    [-71.8, 330.6, -69.2, 332.4],
    [-55.3, 330.6, -52.7, 332.4],
    [-49.8, 330.6, -47.8, 332.4],
];
const PAD: [f32; 4] = [-117.4, 324.4, -113.8, 327.9];
/// The wall with the city's name, which faces 2nd Street.
const SIGN: [f32; 4] = [6.2, 324.2, 7.0, 328.4];
/// The old-fashioned lamps at the corners of the pavilion's floor.
const LANTERNS: [[f32; 2]; 4] = [[-68.9, 323.0], [-68.9, 329.4], [-53.6, 323.4], [-53.6, 328.9]];
const MASTS: [[f32; 2]; 8] = [
    [-124.6, 319.0],
    [-124.4, 334.6],
    [-75.8, 318.6],
    [-75.6, 334.4],
    [-44.0, 318.6],
    [-44.2, 334.4],
    [-10.0, 318.6],
    [-10.2, 334.4],
];

fn draw(s: &mut Scene) {
    PAVILION.draw(s);
    for [x0, z0, x1, z1] in BALES {
        parks::concrete(s, [x0, z0, x1, z1], [0.0, 0.62]);
        parks::concrete(s, [x0 - 0.04, z0 - 0.04, x1 + 0.04, z1 + 0.04], [0.62, 0.72]);
    }
    parks::concrete(s, PAD, [0.0, 0.14]);
    parks::concrete(s, SIGN, [0.0, 1.2]);
    let [_, z0, x1, z1] = SIGN;
    // Its letters read from 2nd Street, so they run toward -z.
    let middle = (z0 + z1) / 2.0;
    for (i, (letter, rgb)) in ["M", "A", "C", "O", "N"]
        .into_iter()
        .zip([0xC8352E, 0xE08A1E, 0x3C8C4A, 0x2F6FB0, 0x8A3F8F])
        .enumerate()
    {
        let left = middle + 1.7 - i as f32 * 0.72;
        parks::lettering(s, rgb, letter, 0.7, 0.11, |along, down| {
            Vec3::new(x1 + 0.07, map::ground(Vec2::new(x1, middle)) + 1.0 - down, left - along)
        });
    }
    for p in parks::bollards(CROSSING) {
        parks::bollard(s, p);
    }
    for p in LANTERNS {
        outdoors::lantern(s, p.into());
    }
    for p in MASTS {
        parks::mast(s, p.into());
    }
    // The squares of lettering set in the brick.
    for i in 0..8 {
        let x = -58.2 + i as f32 * 0.55;
        for z in [318.9, 333.3] {
            s.mat(Mat::Stone)
                .block(up(Vec2::new(x, z), 0.09), Vec3::X, Vec3::new(0.36, 0.04, 0.4));
        }
    }
}

fn paint(s: &mut Scene, tile: IVec2) {
    let brick: [&[[f32; 2]]; 2] = [
        &[[-81.3, 318.3], [-43.0, 318.3], [-46.3, 323.0], [-77.5, 323.0]],
        &[[-72.3, 329.3], [-41.6, 329.3], [-36.9, 334.0], [-76.5, 334.0]],
    ];
    for outline in brick {
        s.paint_in(tile, Mat::RedPaver, outline, 6);
    }
    // The pale floor under the pavilion, whose ends curve into the lawns.
    let floor = [
        [-68.8, 323.0],
        [-53.7, 323.0],
        [-54.2, 324.6],
        [-54.3, 326.0],
        [-54.0, 327.6],
        [-53.4, 329.3],
        [-68.6, 329.3],
        [-67.6, 327.8],
        [-67.3, 326.2],
        [-67.7, 324.6],
    ];
    s.paint_in(tile, Mat::Concrete, &floor, 7);
    s.paint_in(tile, Mat::Terracotta, &rect([-62.7, 318.3, -59.5, 334.0]), 8);
}

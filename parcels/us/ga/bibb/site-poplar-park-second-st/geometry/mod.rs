//! The park in the median of Poplar Street between 2nd and 3rd Streets: crape myrtles by 2nd Street, the old fire
//! station's site marked in brick, great oaks, a market pavilion at the mid-block crossing, a trellis of steel
//! arches, and a curved seat wall by 3rd Street. See `docs/research/poplar-street-parks.md`.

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
    address: "Poplar Street median, 2nd to 3rd Street",
    evidence: &[
        Evidence {
            what: "Places of the pavilion, walks, lawns, beds, trees, trellis, seat wall and table",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Slope and height of the pavilion roof, and heights of the oaks",
            known: Known::Measured,
            from: "Lidar survey flown December 2019 to February 2020",
        },
        Evidence {
            what: "Brick piers, black posts and braces, cafe tables, bollards, upright trees, benches and litter bins",
            known: Known::Seen,
            from: "Google Street View of June 2021 to June 2023, shown by the owner",
        },
        Evidence {
            what: "The trellis's arches and vine planters",
            known: Known::Seen,
            from: "Hood Design Studio's photos of Macon Yards, about 2005",
        },
        Evidence {
            what: "Raised brick terrace and its lettering, crape myrtles and the benches by 2nd Street",
            known: Known::Seen,
            from: "Wikimedia Commons photos of 3 September 2021",
        },
        Evidence {
            what: "Heights of the terrace, walls, trellis and lamps, and the places of tables, chairs and bins",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which letters are set in the brick: FIRE STATION is written where photos show it",
            known: Known::Seen,
            from: "Wikimedia Commons photo of 3 September 2021",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(103.0, 326.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![PAVILION.top()],

    contents: draw,
    ground: paint,
};

pub const PAVILION: Pavilion = Pavilion {
    roof: [101.4, 319.4, 107.5, 333.3],
    along_x: true,
    heights: [4.65, 3.4],
    rows: [102.4, 106.8],
    piers: 6,
};
const CROSSING: f32 = 104.9;

pub const UPRIGHT: [[f32; 2]; 9] = [
    [109.5, 321.7],
    [112.5, 321.7],
    [115.5, 321.7],
    [94.3, 331.0],
    [97.3, 331.0],
    [100.3, 331.0],
    [109.5, 331.0],
    [112.5, 331.0],
    [115.5, 331.0],
];

/// The terrace of brick, a little above the walk.
const TERRACE: [f32; 4] = [53.0, 318.5, 69.0, 322.9];
/// The x of each arch of the trellis, and the z of its feet.
const ARCHES: [f32; 8] = [119.2, 122.7, 126.2, 129.7, 133.2, 136.7, 140.2, 143.7];
const FEET: [f32; 2] = [322.3, 327.1];
/// The concrete table for table tennis.
const TABLE: [f32; 4] = [116.6, 326.5, 118.1, 329.2];
/// The line of the curved seat wall by 3rd Street.
const SEAT_WALL: [[f32; 2]; 12] = [
    [157.4, 329.2],
    [159.3, 328.9],
    [161.7, 328.0],
    [163.0, 327.4],
    [164.7, 327.3],
    [166.5, 328.2],
    [168.0, 329.5],
    [168.7, 331.3],
    [168.6, 333.2],
    [167.8, 335.0],
    [166.3, 336.0],
    [164.3, 336.3],
];
/// Clipped shrubs in the bed north of the oaks.
pub const SHRUBS: [[f32; 2]; 12] = [
    [79.0, 320.0],
    [80.7, 320.0],
    [82.3, 320.0],
    [83.4, 320.0],
    [78.5, 321.4],
    [80.0, 321.4],
    [81.5, 321.4],
    [83.0, 321.3],
    [84.4, 321.4],
    [163.0, 329.0],
    [167.0, 331.3],
    [164.7, 334.6],
];
/// The cabinet at the west end.
const CABINET: [f32; 4] = [36.4, 321.7, 37.7, 323.5];
/// Each bench's place, and the way that a sitter looks.
const BENCHES: [([f32; 2], [f32; 2]); 10] = [
    ([37.8, 319.8], [0.0, 1.0]),
    ([44.3, 319.8], [0.0, 1.0]),
    ([37.8, 332.6], [0.0, -1.0]),
    ([44.3, 332.6], [0.0, -1.0]),
    ([110.9, 329.7], [0.0, -1.0]),
    ([114.0, 329.7], [0.0, -1.0]),
    ([122.0, 322.8], [0.0, 1.0]),
    ([127.8, 322.8], [0.0, 1.0]),
    ([135.0, 322.8], [0.0, 1.0]),
    ([141.5, 322.8], [0.0, 1.0]),
];
const BINS: [[f32; 2]; 4] = [[36.0, 331.5], [47.5, 319.8], [108.2, 332.9], [99.0, 319.5]];
const MASTS: [[f32; 2]; 8] = [
    [48.0, 318.2],
    [48.2, 334.6],
    [92.0, 318.0],
    [92.7, 334.8],
    [115.3, 318.0],
    [115.7, 334.8],
    [152.0, 318.2],
    [152.2, 334.6],
];

/// Cafe tables along both rows of piers, between one pier and the next.
fn tables() -> impl Iterator<Item = Vec2> {
    let row = PAVILION.piers;
    let piers: Vec<Vec2> = PAVILION.piers().collect();
    (0..2).flat_map(move |side| {
        let out = if side == 0 { -0.75 } else { 0.75 };
        let piers = piers[side * row..(side + 1) * row].to_vec();
        (0..row - 1)
            .step_by(2)
            .map(move |i| piers[i].lerp(piers[i + 1], 0.5) + Vec2::new(out, 0.0))
    })
}

fn draw(s: &mut Scene) {
    PAVILION.draw(s);
    for p in UPRIGHT {
        parks::column_tree(s, p.into(), 8.0);
    }
    for p in tables() {
        parks::cafe_table(s, p);
    }
    terrace(s);
    trellis(s);
    seat_wall(s);
    table(s);
    let [x0, z0, x1, z1] = CABINET;
    parks::slab(s, 0x8E9294, [x0, z0, x1, z1], [0.0, 1.25]);
    for p in SHRUBS {
        outdoors::shrub(s, p.into(), 0.55, Mat::DarkLeaf);
    }
    parks::benches(s, &BENCHES);
    for p in BINS {
        parks::bin(s, p.into());
    }
    for p in parks::bollards(CROSSING) {
        parks::bollard(s, p);
    }
    for p in MASTS {
        parks::mast(s, p.into());
    }
}

/// The raised brick terrace, its pale strip, and the name of what once stood here, set in the brick south of it.
fn terrace(s: &mut Scene) {
    let [x0, z0, x1, z1] = TERRACE;
    let middle = Vec2::new((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    s.mat(Mat::RedBrick)
        .block(up(middle, 0.06), Vec3::X, Vec3::new(x1 - x0, 0.26, z1 - z0));
    parks::concrete(s, [59.3, z0 + 0.6, 60.8, z1 - 0.6], [0.1, 0.21]);
    // Read from the walk, south of it, so it runs toward +x.
    parks::lettering(s, 0xD2CFC2, "FIRE STATION", 0.45, 0.07, |along, down| {
        let p = Vec2::new(57.0 + along, 323.15 + down);
        up(p, 0.1)
    });
}

/// A point of the trellis's arch at `x`: `t` is how far round from the north foot to the south, from 0 to 1.
fn arch(x: f32, t: f32) -> Vec3 {
    const HIGH: f32 = 3.4;
    let (middle, half) = ((FEET[0] + FEET[1]) / 2.0, (FEET[1] - FEET[0]) / 2.0);
    let angle = std::f32::consts::PI * t;
    Vec3::new(
        x,
        map::ground(Vec2::new(x, middle)) + angle.sin() * HIGH,
        middle - angle.cos() * half,
    )
}

/// The arches of the trellis, and the rails that join them, each as a line.
pub fn trellis_lines() -> (Vec<Vec<Vec3>>, Vec<Vec<Vec3>>) {
    let arches = ARCHES
        .iter()
        .map(|&x| (0..=14).map(|i| arch(x, i as f32 / 14.0)).collect())
        .collect();
    let rails = [0.18, 0.32, 0.5, 0.68, 0.82]
        .iter()
        .map(|&t| ARCHES.iter().map(|&x| arch(x, t)).collect())
        .collect();
    (arches, rails)
}

fn trellis(s: &mut Scene) {
    let (arches, rails) = trellis_lines();
    for (lines, thick) in [(&arches, 0.13), (&rails, 0.07)] {
        for ends in lines.iter().flat_map(|line| line.windows(2)) {
            parks::beam(s, Mat::Steel, ends[0], ends[1], thick);
        }
    }
    for x in ARCHES {
        for z in FEET {
            let p = Vec2::new(x, z);
            parks::concrete(s, [x - 0.18, z - 0.18, x + 0.18, z + 0.18], [0.0, 0.2]);
            // A square concrete planter with a young vine at the foot on the south side.
            if z == FEET[1] {
                parks::concrete(s, [x + 0.3, z - 0.3, x + 0.9, z + 0.3], [0.0, 0.16]);
                outdoors::shrub(s, p + Vec2::new(0.6, 0.0), 0.3, Mat::FreshLeaf);
            }
        }
    }
}

fn seat_wall(s: &mut Scene) {
    for w in SEAT_WALL.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        parks::beam(s, Mat::Stone, up(a, 0.2), up(b, 0.2), 0.42);
        parks::beam(s, Mat::Concrete, up(a, 0.44), up(b, 0.44), 0.14);
    }
}

fn table(s: &mut Scene) {
    let [x0, z0, x1, z1] = TABLE;
    let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    for z in [z0 + 0.45, z1 - 0.45] {
        parks::concrete(s, [x0 + 0.35, z - 0.15, x1 - 0.35, z + 0.15], [0.0, 0.68]);
    }
    parks::concrete(s, TABLE, [0.68, 0.76]);
    s.mat(Mat::Metal).block(
        up(Vec2::new(xm, zm), 0.84),
        Vec3::X,
        Vec3::new(x1 - x0 + 0.1, 0.15, 0.03),
    );
}

fn paint(s: &mut Scene, tile: IVec2) {
    let surfaces: [(Mat, [f32; 4]); 14] = [
        // The west end: a walk between two lawns.
        (Mat::Concrete, [31.0, 318.5, 53.0, 334.0]),
        (Mat::Lawn, [37.8, 320.7, 47.5, 323.7]),
        (Mat::Lawn, [37.8, 326.8, 47.5, 331.8]),
        // The walk on east, with the bed and lawn beside it.
        (Mat::Concrete, [53.0, 322.7, 90.0, 326.9]),
        (Mat::Mulch, [69.6, 319.1, 89.7, 322.7]),
        (Mat::RedPaver, [53.0, 322.9, 69.0, 324.0]),
        (Mat::Lawn, [53.0, 326.9, 62.0, 333.0]),
        (Mat::Mulch, [62.0, 326.9, 89.7, 333.0]),
        // Round the pavilion.
        (Mat::Concrete, [90.0, 318.3, 119.0, 334.0]),
        // East of it: a bed, the trellis walk and the lawn.
        (Mat::Mulch, [119.0, 319.3, 168.0, 322.4]),
        (Mat::Concrete, [119.0, 322.4, 165.0, 327.0]),
        (Mat::Lawn, [119.9, 327.3, 157.4, 333.0]),
        (Mat::Lawn, [157.4, 329.0, 164.0, 333.0]),
        (Mat::Terracotta, [103.4, 318.3, 106.4, 334.0]),
    ];
    for (i, (mat, area)) in surfaces.into_iter().enumerate() {
        s.paint_in(tile, mat, &rect(area), if i == 0 || i == 8 { 6 } else { 7 });
    }
    let bed: Vec<[f32; 2]> = SEAT_WALL.into_iter().chain([[157.4, 333.0]]).collect();
    s.paint_in(tile, Mat::Mulch, &bed, 8);
}

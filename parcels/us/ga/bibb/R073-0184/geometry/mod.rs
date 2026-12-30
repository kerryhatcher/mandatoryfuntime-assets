//! 577 Mulberry Street: the Fickling & Company Building of 1968. Shops stand back behind columns on the
//! ground floor, two levels of parking and a parking roof are above them, and an office tower stands on
//! legs on that roof. The brick parking deck next to it is another parcel, `mulberry_st_563`.
//!
//! Heights are above the lab's floor, as everywhere in the block.

mod building;

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0184"],
    address: "577 Mulberry St",
    evidence: &[
        Evidence {
            what: "Plan of the base and the tower, and heights of the roofs, parapets, penthouse, bridge and ramp",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "How far the shops stand back, the drive lane, and the cut-off corners of the tower",
            known: Known::Measured,
            from: "Sketches in the county's record for R073-0184",
        },
        Evidence {
            what: "Machines, shed, stall lines and fans on the roofs",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Use of each part: shops, then parking, then offices",
            known: Known::Seen,
            from: "The county's record for R073-0184, and three street photos",
        },
        Evidence {
            what: "Columns of the covered walk, panels and joints of the base, PARKING sign and booth",
            known: Known::Seen,
            from: "Three street photos",
        },
        Evidence {
            what: "Windows, ribs, corners, legs and signs of the tower",
            known: Known::Seen,
            from: "Three street photos",
        },
        Evidence {
            what: "North side: stair block, open parking levels, fins, rails, bridge and terrace",
            known: Known::Seen,
            from: "A street photo from 2nd Street",
        },
        Evidence {
            what: "Heights of the parking floors inside",
            known: Known::Seen,
            from: "Joints between the panels in the street photos",
        },
        Evidence {
            what: "Doors and panes of the shops, and where one shop ends and the next begins",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Lane that leads straight to a ramp up to the second floor, booth with a way past on both sides, brick wall on the left",
            known: Known::Seen,
            from: "A street photo of the entrance, and the word of someone who knows it",
        },
        Evidence {
            what: "Where the ramp from the lane starts and ends",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Ramp between the two parking levels: its place, slope and direction",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colours inside the parking levels, and the yellow edges of the ramps: picked so that they can be told apart",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Stalls on the parking levels, lift doors, and the door to the stairs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Whether cars can cross to the brick deck, and on which levels",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Core of the tower where it passes through the open level, and columns in the deck",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Size of the terrace and steps on 2nd Street, and the handrail at the corner",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Which cars are parked where",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(53.0, -77.0),
    open_ground: false,
    doors: Vec::new,
    cellars: Vec::new,
    tops,
    contents: building::contents,
    ground: building::ground,
};

/// The base: lowest x and z, highest x and z.
const BASE: [f32; 4] = [32.9, -115.4, 79.6, -56.9];
/// The shops, behind the covered walk.
const SHOPS: [f32; 4] = [36.6, -115.1, 73.6, -60.6];
/// The way into the parking deck.
const LANE: [f32; 4] = [73.6, -90.4, 79.3, -56.9];
const BOOTH: [f32; 4] = [75.6, -60.6, 76.8, -58.7];
/// The holes in the first and second parking levels and in the parking roof, for the ramps that come up there.
const HOLES: [[f32; 4]; 3] = [
    [73.6, -100.0, 79.3, -77.0],
    [63.0, -88.4, 69.8, -65.0],
    [72.2, -102.0, 79.3, -79.5],
];
/// Low walls round those holes, and the floor each stands on.
const RAILS: [([f32; 4], f32); 6] = [
    ([73.4, -100.0, 73.6, -76.8], LEVELS[0]),
    ([73.6, -77.0, 79.3, -76.8], LEVELS[0]),
    ([62.8, -88.6, 63.0, -65.0], LEVELS[1]),
    ([69.8, -88.6, 70.0, -65.0], LEVELS[1]),
    ([63.0, -88.6, 69.8, -88.4], LEVELS[1]),
    ([72.0, -102.0, 72.2, -79.5], DECK),
];
const RAIL_HEIGHT: f32 = 0.9;
/// The shades inside the deck, so that one part can be told from the next: floors, ramps, ceilings, and columns with the low walls.
const FLOORS: Mat = Mat::Concrete;
const RAMPS: Mat = Mat::Shingle;
const CEILINGS: Mat = Mat::Trim;
const COLUMNS: Mat = Mat::Stone;
/// How thick the paint under a floor is, and how wide the yellow line round a ramp.
const COAT: f32 = 0.03;
const LINE: f32 = 0.15;
/// The wall across the low end of the ramp to the roof.
const RAMP_END: [f32; 4] = [72.2, -79.8, 79.3, -79.5];
/// How thick a ramp is.
const RAMP: f32 = 0.4;
/// The underside of the panels round the parking levels.
const SOFFIT: f32 = 2.7;
/// The stairs at the corner on 2nd Street, and how far their outer wall rises.
const STAIRS: [f32; 4] = [32.9, -115.4, 41.0, -109.4];
const STAIRS_TOP: f32 = PARAPET + 0.4;
/// The underside of the lowest offices.
const OFFICES: f32 = 15.2;
/// Machines and a shed on the parking roof, and the height of each. The machines are where the lidar has them.
const ON_ROOF: [([f32; 4], f32); 3] = [
    ([34.3, -113.5, 35.5, -108.9], 0.95),
    ([36.5, -113.5, 37.7, -108.9], 0.95),
    ([35.0, -62.2, 37.2, -59.8], 2.3),
];
/// The raised terrace at the corner of the lot on 2nd Street, and the steps next to it.
const TERRACE: [f32; 4] = [33.0, -115.1, 36.6, -105.9];
const STEPS: [f32; 4] = [33.0, -105.9, 36.6, -101.5];
/// The handrail at the corner of the two streets.
const RAIL: [f32; 4] = [34.4, -57.2, 41.6, -57.1];
/// The covered bridge to the building behind.
const BRIDGE: [f32; 4] = [67.2, -127.6, 69.7, -115.4];

/// The top of the panels round the parking roof, and that roof.
const PARAPET: f32 = 12.1;
pub const DECK: f32 = 11.0;
/// The floors of the two parking levels.
const LEVELS: [f32; 2] = [3.5, 7.2];

/// The middle of the tower, and the distance from there to its faces.
const TOWER: Vec2 = Vec2::new(53.0, -76.6);
const HALF: f32 = 19.1;
/// Half the width of a face, and how far the wall turns back at its end before it cuts across the corner.
const FACE: f32 = 14.4;
const RETURN: f32 = 1.6;
/// The top of the tower's wall.
const TOWER_TOP: f32 = 60.5;
const PENTHOUSE: ([f32; 4], f32) = ([42.5, -86.7, 63.5, -66.6], 64.2);

fn outline([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    rect(x0, z0, x1, z1).to_vec()
}

fn post(at: Vec2, width: f32) -> [f32; 4] {
    let half = width / 2.0;
    [at.x - half, at.y - half, at.x + half, at.y + half]
}

/// The columns along Mulberry Street and up 2nd Street, by the middle of each.
fn columns() -> impl Iterator<Item = Vec2> {
    (0..5)
        .map(|i| vec2(33.4 + 9.2 * i as f32, -57.4))
        .chain((1..7).map(|i| vec2(33.4, -57.4 - 9.5 * i as f32)))
}

/// The columns that carry the parking levels and the roof.
fn inner_columns() -> impl Iterator<Item = Vec2> {
    [-114.4, -98.4, -81.4, -64.6]
        .into_iter()
        .flat_map(|z| (0..6).map(move |i| vec2(33.8 + 9.2 * i as f32, z)))
}

/// The tower's lifts and stairs, which go down through the parking levels.
pub fn core() -> [f32; 4] {
    post(TOWER, 13.0)
}

/// The middles of the tower's legs.
fn legs() -> impl Iterator<Item = Vec2> {
    let side = |along: f32| [vec2(along, HALF - 0.55), vec2(HALF - 0.55, along)].map(|p| [TOWER + p, TOWER - p]);
    [-13.85, -4.7, 4.7, 13.85].into_iter().flat_map(side).flatten()
}

/// The ramps, from the bottom up, each with its heights at the lowest and the highest z. The first comes straight
/// up from the lane. The next goes back down the building, so that cars go round.
fn ramps() -> [([f32; 4], (f32, f32)); 3] {
    [
        ([73.6, -100.0, 79.3, -63.0], (LEVELS[0], map::ground(vec2(76.5, -63.0)))),
        ([63.0, -97.0, 69.8, -65.0], (LEVELS[0], LEVELS[1])),
        ([72.2, -102.0, 79.3, -70.0], (DECK, LEVELS[1])),
    ]
}

/// The yellow lines along the edges of the ramps and across both ends, inside the low walls: the plan of each, and its heights at the lowest and highest z.
fn ramp_lines() -> impl Iterator<Item = ([f32; 4], (f32, f32))> {
    // How far the walls on the low and the high x side stand in the ramp.
    let walls = [(0.2, 0.05), (0.2, 0.2), (0.2, 0.05)];
    ramps()
        .into_iter()
        .zip(walls)
        .flat_map(|(([x0, z0, x1, z1], (y0, y1)), (west, east))| {
            let (x0, x1) = (x0 + west, x1 - east);
            let at = move |z: f32| y0 + (y1 - y0) * (z - z0) / (z1 - z0);
            let (a, b) = (z0 + LINE, z1 - LINE);
            [
                [x0, z0, x1, a],
                [x0, b, x1, z1],
                [x0, a, x0 + LINE, b],
                [x1 - LINE, a, x1, b],
            ]
            .map(|plan| (plan, (at(plan[1]), at(plan[3]))))
        })
}

/// Low walls up the open sides of the ramps, in short level pieces: the plan of each, and the height of the ramp
/// at both ends.
fn ramp_sides() -> impl Iterator<Item = ([f32; 4], (f32, f32))> {
    const PIECES: usize = 16;
    let [_, second, third] = ramps();
    [(second, 63.0), (second, 69.6), (third, 72.2)]
        .into_iter()
        .flat_map(|(([_, z0, _, z1], (y0, y1)), x)| {
            let at = move |from: f32, to: f32, i: usize| from + (to - from) * i as f32 / PIECES as f32;
            (0..PIECES).map(move |i| {
                (
                    [x, at(z0, z1, i), x + 0.2, at(z0, z1, i + 1)],
                    (at(y0, y1, i), at(y0, y1, i + 1)),
                )
            })
        })
}

/// The slabs of the parking levels and the roof, round the holes: the plan of each, its underside and its top.
fn slabs() -> impl Iterator<Item = ([f32; 4], f32, f32)> {
    let [x0, z0, x1, z1] = [BASE[0] + 0.3, BASE[1] + 0.3, BASE[2] - 0.3, BASE[3] - 0.3];
    let floors = [(SOFFIT, LEVELS[0]), (LEVELS[1] - 0.5, LEVELS[1]), (DECK - 0.5, DECK)];
    HOLES
        .into_iter()
        .zip(floors)
        .flat_map(move |([hx0, hz0, hx1, hz1], (low, high))| {
            let parts = [
                [x0, z0, hx0, z1],
                [hx0, z0, hx1, hz0],
                [hx0, hz1, hx1, z1],
                [hx1, z0, x1, z1],
            ];
            parts
                .into_iter()
                .filter(|part| part[2] - part[0] > 0.01)
                .map(move |part| (part, low, high))
        })
}

/// The stalls on each parking level and on the roof: the middle of each, the way a car in it points, and
/// how likely one is to be there.
fn stalls() -> impl Iterator<Item = (Vec3, f32, f32)> {
    let [x0, z0, _, z1] = BASE;
    let inside = LEVELS.into_iter().flat_map(move |y| {
        let north = (0..11).map(move |i| (Vec3::new(43.4 + 2.9 * i as f32, y, z0 + 4.2), 180.0, 0.6));
        let west = (0..15).map(move |i| (Vec3::new(x0 + 3.0, y, -103.6 + 2.75 * i as f32), 270.0, 0.5));
        let south = (0..6).map(move |i| (Vec3::new(45.5 + 2.75 * i as f32, y, z1 - 3.0), 0.0, 0.5));
        north.chain(west).chain(south)
    });
    let roof = (0..13).map(move |i| (Vec3::new(42.58 + 2.75 * i as f32, DECK, z0 + 3.4), 180.0, 0.3));
    let clear = |&(at, heading, _): &(Vec3, f32, f32)| {
        at.y == DECK || !inner_columns().any(|p| near_box(&bounds(&stall(at, heading)), p, 0.6))
    };
    inside.chain(roof).filter(clear)
}

fn stall(at: Vec3, heading: f32) -> [[f32; 2]; 4] {
    turned([at.x, at.z], heading, 1.9, 4.5)
}

/// The cars above the ground, and which way each points.
fn cars() -> impl Iterator<Item = (Vec3, f32)> {
    let taken = |(at, _, likely): &(Vec3, f32, f32)| {
        chance(IVec2::new((at.x * 10.0) as i32, (at.z * 10.0) as i32), at.y as u32) < *likely
    };
    stalls().filter(taken).map(|(at, heading, _)| (at, heading))
}

/// The small trees in the brick forecourt.
const TREES: [Vec2; 4] = [
    vec2(39.0, -52.5),
    vec2(48.2, -52.5),
    vec2(57.5, -52.8),
    vec2(66.3, -52.7),
];

/// The plan of the tower: four faces, with the corners cut off.
fn tower() -> Vec<[f32; 2]> {
    let (f, r, h) = (FACE, HALF - RETURN, HALF);
    let quarter = [vec2(-f, h), vec2(-f, r), vec2(-r, f), vec2(-h, f)];
    (0..4)
        .flat_map(|turn| quarter.map(|p| (TOWER + Vec2::from_angle(turn as f32 * PI / 2.0).rotate(p)).into()))
        .collect()
}

/// The walls round the parking levels and the roof, by plan.
fn outer_walls() -> [[f32; 4]; 4] {
    let [x0, z0, x1, z1] = BASE;
    [
        [x0, z1 - 0.3, x1, z1],
        [x0, z0, x0 + 0.3, z1],
        [x0, z0, x1, z0 + 0.4],
        [x1 - 0.3, z0, x1, z1],
    ]
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut tops = vec![
        (outline(BASE), DECK),
        (tower(), TOWER_TOP),
        (outline(PENTHOUSE.0), PENTHOUSE.1),
        (outline(BRIDGE), 6.3),
    ];
    tops.extend(outer_walls().map(|plan| (outline(plan), PARAPET)));
    tops.extend(ON_ROOF.map(|(plan, height)| (outline(plan), DECK + height)));
    tops
}

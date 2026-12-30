//! The rooms of City Hall and of the old fire station behind it, as the county's floor plans have them, and the walls
//! round them. The sheets give sizes only and are not in the repository. What they say of security is left out, and so
//! are the names of people.
//!
//! The walls are what is left of the building when its rooms and doorways are taken out, as thick as they are drawn.
//!
//! Here are only the rooms that everybody may see: the halls and the stairs. The others are in `offices`, which the public world does not
//! have (#742). There a hall ends in walls of `SKIN` thickness and in closed doors, and what is behind is filled. All of that comes from
//! the rooms here, so that nothing here tells how the others lie.

use super::{annex, hall::*, inside::*, shapes::rectangle, upstairs::*};
use crate::city::{world::parcel::Wall, *};

/// How a room is furnished.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Plain,
    Hall,
    Office,
    Meeting,
    Washroom,
    Store,
    Shaft,
}
use self::Kind::*;

/// What it is for, its plan, and its floor. A shaft holds a stair or a slope, and has no floor or ceiling of its own.
pub struct Room(pub Kind, pub [f32; 4], pub f32);
/// The plan of an opening through a wall, and its floor.
pub struct Way(pub [f32; 4], pub f32);
/// A block that rooms are cut out of, with its foot and top.
pub type Block = ([f32; 4], [f32; 2]);

pub struct Storey {
    blocks: &'static [Block],
    pub rooms: &'static [Room],
    pub ways: &'static [Way],
    /// Doorways from one of these rooms to one in `offices`.
    pub ends: &'static [Way],
    /// Where one goes on into `offices` with no wall between: a strip on the far side.
    pub mouths: &'static [Way],
    /// Ways to the outside or with doors of their own, which get no frame here.
    pub plain: &'static [Way],
    pub ceiling: f32,
}

pub const NAN: f32 = f32::NAN;
/// How thick the walls are at least round the rooms here.
const SKIN: f32 = 0.12;
/// How high a doorway is.
const HEAD: f32 = 2.2;
/// The line between the basement and the rooms over it.
const UNDER_JAIL: f32 = -0.6;
/// The foot of the walls, below the ground all round.
const FOOT: f32 = -2.0;
pub const ANNEX_CEILING: f32 = 5.7;
/// The stair tower beside the bridge: its plan and its ceiling.
pub const TOWER: ([f32; 4], f32) = ([-194.53, 399.65, -188.6, 401.39], 6.3);

pub static STOREYS: [Storey; 6] = [
    Storey {
        blocks: &[
            ([-206.39, 383.55, -191.95, 395.7], [-2.95, UNDER_JAIL]),
            ([-191.95, 383.55, -190.55, 386.5], [-2.95, UNDER_JAIL]),
            ([-190.55, 383.55, -188.45, 386.5], [-2.95, -1.65]),
            ([-191.95, 386.5, -188.45, 395.6], [-2.95, UNDER_JAIL]),
        ],
        rooms: &[],
        ways: &[],
        ends: &[],
        mouths: &[],
        plain: &[],
        ceiling: UNDER_JAIL - 0.03,
    },
    Storey {
        blocks: &[
            ([-206.39, 358.16, EAST - 0.01, 383.55], [FOOT, 2.65]),
            ([-206.39, 383.55, -195.21, 396.49], [UNDER_JAIL, 2.65]),
            ([-195.21, 383.55, -191.95, 395.6], [UNDER_JAIL, 2.65]),
            ([-191.95, 383.55, -190.55, 386.5], [UNDER_JAIL, 2.65]),
            ([-190.55, 383.55, -188.45, 386.5], [-1.65, 2.65]),
            ([-191.95, 386.5, -188.45, 395.6], [UNDER_JAIL, 2.65]),
            ([-188.45, 383.55, -176.79, 395.6], [FOOT, 2.65]),
            ([-176.79, 383.55, EAST - 0.01, 395.49], [FOOT, 2.65]),
            ([-195.99, 396.51, -195.21, 401.41], [FOOT, 2.65]),
            ([-195.21, 395.6, LINK_EAST - 0.01, 401.41], [FOOT, 2.65]),
            ([-196.89, 401.41, -174.41, 418.29], [FOOT, 2.65]),
            ([-207.99, 403.01, -196.89, 418.29], [FOOT, 2.65]),
            ([-210.79, 409.71, -207.99, 418.29], [FOOT, 2.65]),
            ([-195.29, PORTICO_EDGE + 0.02, -176.21, 358.16], [FOOT, 2.65]),
        ],
        rooms: FIRST,
        ways: FIRST_WAYS,
        ends: FIRST_ENDS,
        // Down to the old jail, and to the old fire station.
        mouths: &[
            Way([-191.9, 377.0, -190.65, 377.0 + SKIN], LOW),
            Way([CORRIDOR[0], CORRIDOR_END, CORRIDOR[1], CORRIDOR_END + SKIN], LOW),
        ],
        plain: &[
            Way([WEST, LANE_DOOR[0], -206.1, LANE_DOOR[1]], LANE_FLOOR),
            Way([WEST, BOOKING_DOOR[0], -206.1, BOOKING_DOOR[1]], LANE_FLOOR),
            Way([WEST, JAIL_OUT[0], -205.9, JAIL_OUT[1]], LANE_FLOOR),
            Way([JAIL_DOOR[0], 377.0, JAIL_DOOR[1], 377.14], LANE_FLOOR),
            Way([-165.5, STREET_DOOR[0], EAST, STREET_DOOR[1]], LOW),
            Way([-165.5, RECORDS_DOOR[0], EAST, RECORDS_DOOR[1]], LOW),
            Way([LOW_DOOR[0], PORTICO_EDGE, LOW_DOOR[1], 352.5], 0.1),
            Way([DOWN[0], 368.8, DOWN[1], 368.94], LOW),
            Way([-175.0, annex::DOOR[0], annex::FRONT_X, annex::DOOR[1]], ANNEX_FLOOR),
            Way([-210.8, annex::BACK_DOOR[0], -210.5, annex::BACK_DOOR[1]], LANE_FLOOR),
        ],
        ceiling: LOW_CEILING,
    },
    Storey {
        blocks: &[
            ([-206.39, 358.16, -194.47, 374.23], [2.7, 6.25]),
            ([-206.39, 374.23, -194.27, 385.2], [2.7, 6.25]),
            ([-206.39, 385.2, -195.21, 396.49], [2.7, 6.25]),
            ([-176.73, 358.16, EAST - 0.01, 395.49], [2.7, 6.25]),
        ],
        rooms: SECOND,
        ways: &[],
        ends: SECOND_ENDS,
        mouths: &[],
        plain: &[],
        ceiling: HALL_CEILING,
    },
    Storey {
        blocks: &[([-196.89, 401.41, -174.41, 418.29], [2.67, ANNEX_CEILING + 0.05])],
        rooms: &[],
        ways: &[],
        ends: &[],
        mouths: &[],
        plain: &[],
        ceiling: ANNEX_CEILING,
    },
    Storey {
        blocks: &[
            ([-206.39, 358.16, EAST - 0.01, 373.99], [TOP - 0.3, TOP_CEILING + 0.05]),
            ([-206.39, 373.99, -195.21, 396.49], [TOP - 0.3, TOP_CEILING + 0.05]),
            ([-176.79, 373.99, EAST - 0.01, 395.49], [TOP - 0.3, TOP_CEILING + 0.05]),
        ],
        rooms: THIRD,
        ways: &[],
        ends: THIRD_ENDS,
        mouths: &[],
        plain: &[],
        ceiling: TOP_CEILING,
    },
    Storey {
        blocks: &[(TOWER.0, [2.66, TOWER.1 + 0.05])],
        rooms: &[],
        ways: &[],
        ends: &[],
        mouths: &[],
        plain: &[],
        ceiling: TOWER.1,
    },
];

/// Dark sheets within the outer walls, for the doors to show while the rooms are not there.
pub fn dark(s: &mut Scene) {
    // The lobby and the council chamber are between the two wings of the second floor.
    const MIDDLE: Block = ([-194.47, 358.16, -176.73, 390.9], [2.7, 6.25]);
    for (i, storey) in STOREYS.iter().enumerate().skip(1) {
        let blocks: Vec<Block> = storey
            .blocks
            .iter()
            .copied()
            .chain((i == 2).then_some(MIDDLE))
            .collect();
        let (low, high) = blocks
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), (_, y)| {
                (low.min(y[0]), high.max(y[1]))
            });
        let plans: Vec<[f32; 4]> = blocks.iter().map(|block| block.0).collect();
        s.dark(&plans, 0.35, [super::base() + low, super::base() + high], Vec2::new);
    }
}

/// Whether two plans share more than a line.
pub fn meet(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0].max(b[0]) + 0.005 < a[2].min(b[2]) && a[1].max(b[1]) + 0.005 < a[3].min(b[3])
}

/// What is left of a block when the holes are cut out, as few rectangles.
pub fn cut(block: [f32; 4], holes: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let holes: Vec<_> = holes.iter().filter(|hole| meet(block, **hole)).collect();
    let lines = |axis: usize| {
        let mut at: Vec<f32> = holes
            .iter()
            .flat_map(|h| [h[axis], h[axis + 2]])
            .chain([block[axis], block[axis + 2]])
            .map(|v| v.clamp(block[axis], block[axis + 2]))
            .collect();
        at.sort_by(f32::total_cmp);
        at.dedup_by(|a, b| (*a - *b).abs() < 0.004);
        at
    };
    let (xs, zs) = (lines(0), lines(1));
    let mut done: Vec<[f32; 4]> = Vec::new();
    let mut open: Vec<[f32; 4]> = Vec::new();
    for z in zs.windows(2) {
        let mut row: Vec<[f32; 4]> = Vec::new();
        for x in xs.windows(2) {
            let (mx, mz) = ((x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0);
            if holes.iter().any(|h| mx > h[0] && mx < h[2] && mz > h[1] && mz < h[3]) {
                continue;
            }
            match row.last_mut() {
                Some(last) if last[2] == x[0] => last[2] = x[1],
                _ => row.push([x[0], z[0], x[1], z[1]]),
            }
        }
        // A piece with the same sides as one in the row before goes on from it.
        let (same, ended): (Vec<_>, Vec<_>) = open
            .into_iter()
            .partition(|p| row.iter().any(|r| r[0] == p[0] && r[2] == p[2] && r[1] == p[3]));
        done.extend(ended);
        for r in &mut row {
            if let Some(p) = same.iter().find(|p| p[0] == r[0] && p[2] == r[2]) {
                r[1] = p[1];
            }
        }
        open = row;
    }
    done.extend(open);
    done
}

/// What lies under the council chamber where its floor is low, and under the steps down to it.
const UNDER_CHAMBER: [[f32; 4]; 2] = [[-191.65, 374.23, -176.7, 389.07], [-187.97, 373.2, -183.0, 374.23]];
/// The ceilings there.
pub const CHAMBER_UNDERSIDE: f32 = 1.82;

impl Storey {
    /// The blocks without the rooms here, their doorways and the walls close round them.
    pub fn rest(&self) -> Vec<Block> {
        let wider = |p: &[f32; 4]| [p[0] - SKIN, p[1] - SKIN, p[2] + SKIN, p[3] + SKIN];
        let near: Vec<_> = self
            .rooms
            .iter()
            .map(|r| wider(&r.1))
            .chain(self.ways.iter().map(|w| wider(&w.0)))
            .chain(self.ends.iter().chain(self.plain).map(|w| w.0))
            .collect();
        self.parts()
            .into_iter()
            .flat_map(|(block, y)| cut(block, &near).into_iter().map(move |piece| (piece, y)))
            .collect()
    }

    /// What is in the way for as long as the rooms of `offices` are not there: all their space, and the doorways to them.
    #[cfg_attr(not(test), expect(dead_code, reason = "the public world will use it (#744)"))]
    pub fn shut(&self, base: f32) -> Vec<Wall> {
        let ends = self
            .ends
            .iter()
            .chain(self.mouths)
            .map(|Way(plan, floor)| (*plan, [*floor, floor + HEAD]));
        self.rest()
            .into_iter()
            .chain(ends)
            .map(|(plan, [low, high])| Wall {
                plan: rectangle(plan),
                low: base + low,
                high: base + high,
            })
            .collect()
    }

    /// The blocks, with the parts under the council chamber as low as the ceilings there.
    pub fn parts(&self) -> Vec<Block> {
        let mut parts = Vec::new();
        for &(block, [low, high]) in self.blocks {
            if self.ceiling != LOW_CEILING {
                parts.push((block, [low, high]));
                continue;
            }
            parts.extend(cut(block, &UNDER_CHAMBER).into_iter().map(|piece| (piece, [low, high])));
            for under in UNDER_CHAMBER.into_iter().filter(|under| meet(*under, block)) {
                parts.push((
                    [
                        under[0].max(block[0]),
                        under[1].max(block[1]),
                        under[2].min(block[2]),
                        under[3].min(block[3]),
                    ],
                    [low, CHAMBER_UNDERSIDE + 0.05],
                ));
            }
        }
        parts
    }
}

/// A plain closed leaf in each doorway to `offices`, and a wall where there is none, for as long as those rooms are not there.
#[cfg_attr(not(test), expect(dead_code, reason = "the public world will draw it (#744)"))]
pub fn boards(s: &mut Scene) {
    let base = super::base();
    for storey in &STOREYS {
        for Way([x0, z0, x1, z1], floor) in storey.ends {
            let (middle, thin) = (
                Vec3::new((x0 + x1) / 2.0, base + floor + HEAD / 2.0, (z0 + z1) / 2.0),
                0.05,
            );
            // The way goes through the wall: its longer side is along it, but for one through a very thick wall, where the frame tells.
            let size = if x1 - x0 > z1 - z0 {
                Vec3::new(x1 - x0, HEAD, thin)
            } else {
                Vec3::new(thin, HEAD, z1 - z0)
            };
            s.mat(Mat::Pine).block(middle, Vec3::X, size);
        }
        for Way([x0, z0, x1, z1], floor) in storey.mouths {
            let top = CHAMBER_UNDERSIDE + 0.03;
            s.mat(Mat::Cream).block(
                Vec3::new((x0 + x1) / 2.0, base + (floor + top) / 2.0, (z0 + z1) / 2.0 + 0.02),
                Vec3::X,
                Vec3::new(x1 - x0, top - floor, z1 - z0 - 0.04),
            );
        }
    }
}

const FIRST: &[Room] = &[
    Room(Hall, [-190.8, 364.4, -165.5, 368.8], LOW),
    Room(Hall, [-186.9, 368.8, -185.15, 375.4], LOW),
    Room(Hall, [-194.0, 375.4, -177.3, 377.0], LOW),
    Room(Hall, [-206.1, 375.4, -195.2, 377.0], LANE_FLOOR),
    Room(Shaft, [-195.2, 375.4, -194.0, 377.0], NAN),
    Room(Shaft, [-186.9, 352.5, -185.15, 364.4], NAN),
    Room(Hall, [-178.65, 368.95, -177.4, 375.4], LOW),
    Room(Hall, [-186.4, 377.0, -185.3, 380.1], LOW),
    Room(Hall, [-182.6, 377.0, -181.25, 392.0], LOW),
    Room(Shaft, [-182.95, 368.94, -178.81, 373.9], NAN),
];
const FIRST_WAYS: &[Way] = &[Way([-178.53, 368.8, -177.47, 368.95], LOW)];
pub const FIRST_ENDS: &[Way] = &[
    Way([-190.95, 366.29, -190.8, 367.35], LOW),
    Way([-179.2, 364.15, -178.14, 364.4], LOW),
    Way([-175.24, 364.15, -174.18, 364.4], LOW),
    Way([-170.74, 364.15, -169.68, 364.4], LOW),
    Way([-193.5, 375.25, -192.44, 375.4], LOW),
    Way([-185.15, 370.95, -185.0, 372.01], LOW),
    Way([-181.17, 375.2, -180.11, 375.4], LOW),
    Way([-177.3, 375.4, -177.1, 376.46], LOW),
    Way([-190.6, 374.9, -189.54, 375.4], LOW),
    Way([-193.53, 377.0, -192.47, 377.15], LOW),
    Way([-187.15, 356.28, -186.9, 357.34], UNDER_PORCH),
    Way([-185.15, 356.26, -184.95, 357.32], UNDER_PORCH),
    Way([-179.0, 374.09, -178.65, 375.15], LOW),
    Way([-177.4, 371.76, -177.1, 372.82], LOW),
    Way([-185.3, 377.15, -185.0, 378.2], LOW),
    Way([-185.3, 378.84, -185.0, 379.9], LOW),
    Way([-182.85, 380.52, -182.6, 381.58], LOW),
    Way([-182.85, 383.76, -182.6, 384.82], LOW),
    Way([-181.25, 380.28, -181.0, 381.34], LOW),
    Way([-183.0, 386.73, -182.6, 387.79], LOW),
    Way([-182.85, 390.85, -182.6, 391.91], LOW),
    Way([-185.15, 360.87, -184.95, 361.93], LOW),
    Way([-187.1, 362.37, -186.9, 363.43], LOW),
];

const SECOND: &[Room] = &[
    Room(Plain, [-176.73, 365.65, -173.75, 385.2], HIGH),
    Room(Plain, [-196.75, 364.35, -194.47, 374.23], HIGH),
    Room(Plain, [-196.75, 374.23, -194.27, 385.0], HIGH),
];
pub const SECOND_ENDS: &[Way] = &[
    Way([-176.53, 365.2, -175.47, 365.65], HIGH),
    Way([-175.73, 385.2, -174.67, 385.45], HIGH),
    Way([-197.0, 381.87, -196.75, 382.93], HIGH),
    Way([-196.56, 385.0, -195.5, 385.45], HIGH),
    Way([-196.13, 364.1, -195.07, 364.35], HIGH),
];

/// The third floor. Its long hall, with the two stairs, the lift and the doors at its east end, is from the owner's photos.
const THIRD: &[Room] = &[
    Room(Hall, [-200.6, HALL_NORTH, -171.6, HALL_EDGE], TOP),
    Room(Shaft, WELLS[0], NAN),
    Room(Shaft, WELLS[1], NAN),
    Room(Hall, [-202.2, HALL_NORTH, -200.6, 395.8], TOP),
];
pub const THIRD_ENDS: &[Way] = &[
    Way([-201.93, 366.3, -200.87, HALL_NORTH], TOP),
    Way([GLASS_DOORS[0], 366.5, GLASS_DOORS[1], HALL_NORTH], TOP),
    Way([-171.6, 367.1, -171.35, 368.6], TOP),
    Way([-195.93, HALL_EDGE, -194.87, 369.2], TOP),
    Way([-173.93, HALL_EDGE, -172.87, 369.2], TOP),
    Way([-202.45, 369.2, -202.2, 370.26], TOP),
    Way([-202.45, 373.3, -202.2, 374.36], TOP),
    Way([-202.45, 378.5, -202.2, 379.56], TOP),
    Way([-202.45, 383.0, -202.2, 384.06], TOP),
    Way([-202.45, 387.4, -202.2, 388.46], TOP),
    Way([-202.45, 392.7, -202.2, 393.76], TOP),
    Way([-200.6, 376.3, -200.35, 377.36], TOP),
    Way([-200.6, 381.7, -200.35, 382.76], TOP),
    Way([-200.6, 387.0, -200.35, 388.06], TOP),
    Way([-200.6, 392.4, -200.35, 393.46], TOP),
];

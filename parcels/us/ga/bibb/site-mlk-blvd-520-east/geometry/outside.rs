//! The outer walls and the roof. Each long side is a row of parts, some of which stand forward.

use super::{
    panels::{Hole, Pane, Run, Skin, Way, window},
    *,
};

#[derive(Clone, Copy, PartialEq)]
enum Part {
    /// A wooden bay, with a balcony on its top.
    Bay,
    /// The blue wall between two bays.
    Shy,
    /// A blue wall that stands forward all the way up, over a stair, a passage or the lobby.
    Flush,
}

/// The doors from the pool and from the car park, with the glass beside them: from, between and to.
pub const TO_POOL: [f32; 3] = [30.65, 31.75, 32.5];
pub const TO_CARS: [f32; 3] = [30.9, 32.0, 32.75];
pub const HEAD: f32 = FLOORS[0] + 2.2;

const HIGH: [f32; 2] = [8.55, 8.15];
/// The vents and the air conditioners on the roof, as in `data/infrastructure/mlk-blvd-520-east.txt`: counted on the county's aerial photo of 2025, and
/// moved by how far that leans here, which the lidar tells.
#[rustfmt::skip]
const VENTS: [[f32; 2]; 23] = [
        [1.4, 7.3], [1.7, 1.9], [8.9, 3.3], [17.4, 3.2], [22.9, 3.3], [28.9, 3.3], [34.1, 3.3], [40.2, 3.2], [46.6, 3.3], [52.5, 3.2], [57.2, 3.1], [5.2, 16.1], [14.7, 16.2],
        [20.6, 16.1], [26.3, 16.2], [31.8, 16.1], [35.2, 16.2], [42.1, 16.1], [47.8, 16.1], [54.0, 16.2], [60.8, 16.2], [62.8, 9.5], [62.9, 16.2],
];
#[rustfmt::skip]
const MACHINES: [[f32; 2]; 52] = [
        [3.5, 8.9], [4.7, 8.9], [5.8, 8.9], [7.0, 8.9], [12.5, 9.0], [13.7, 8.9], [14.8, 8.9], [16.0, 8.9], [22.4, 8.9], [24.0, 8.8], [25.3, 8.7], [27.1, 8.9], [28.5, 8.8],
        [31.6, 8.6], [32.9, 8.6], [35.2, 8.7], [36.6, 8.7], [39.4, 8.7], [40.6, 8.7], [44.3, 8.5], [45.8, 8.5], [48.5, 8.6], [49.8, 8.7], [52.7, 9.0], [53.8, 9.0], [54.9, 9.0],
        [57.6, 8.9], [58.9, 8.9], [5.9, 10.9], [7.0, 10.9], [8.2, 10.9], [9.3, 10.9], [15.0, 10.8], [16.2, 10.8], [17.3, 10.8], [18.5, 10.7], [25.4, 10.4], [27.1, 10.7], [28.6, 10.3],
        [31.7, 10.3], [33.0, 10.3], [34.9, 10.3], [36.5, 10.3], [39.2, 10.3], [40.6, 10.3], [44.3, 10.3], [45.6, 10.4], [48.4, 10.5], [49.7, 10.5], [54.5, 10.6], [57.6, 10.5], [58.9, 10.5],
];

/// A side's parts from north to south: where each ends, and the middles of its windows.
fn parts(west: bool) -> Vec<(Part, [f32; 2], Vec<f32>)> {
    let mut all = Vec::new();
    let middle = |a: f32, b: f32| vec![(a + b) / 2.0];
    if west {
        all.push((Part::Flush, [0.0, NORTH_STAIR], vec![1.5]));
        for (number, [a, b]) in WEST {
            if number == 32 {
                all.push((Part::Flush, PASSAGE, vec![]));
            }
            if number == 28 {
                all.push((Part::Bay, [a, LAST_BAY], vec![a + 1.9, a + 6.4]));
                all.push((Part::Shy, [LAST_BAY, b], middle(LAST_BAY, b)));
            } else {
                all.push((Part::Bay, [a, b - BACK_PART], middle(a, b - BACK_PART)));
                all.push((Part::Shy, [b - BACK_PART, b], middle(b - BACK_PART, b)));
            }
        }
    } else {
        for (number, [a, b]) in EAST {
            if number == 35 {
                all.push((Part::Flush, [LIFT[0], LOBBY[1]], vec![31.8]));
            }
            all.push((Part::Shy, [a, a + BACK_PART], middle(a, a + BACK_PART)));
            all.push((Part::Bay, [a + BACK_PART, b], middle(a + BACK_PART, b)));
        }
        all.push((Part::Flush, [SOUTH_STAIR, LONG], vec![62.9]));
    }
    all
}

fn runs() -> Vec<Run> {
    let mut all = Vec::new();
    for west in [true, false] {
        let (way, forward, shy) = if west {
            (Way::West, 0.0, SHY)
        } else {
            (Way::East, DEEP, SHY_BACK)
        };
        let parts = parts(west);
        for (i, &floor) in FLOORS.iter().enumerate() {
            let top = i == 3;
            let y = [
                if i == 0 {
                    FOOT
                } else if i == 1 {
                    BASE
                } else {
                    floor - 0.35
                },
                if top {
                    SOFFIT
                } else if i == 0 {
                    BASE
                } else {
                    FLOORS[i + 1] - 0.35
                },
            ];
            let face = |part: Part| {
                if part == Part::Shy || (top && part == Part::Bay) {
                    shy
                } else {
                    forward
                }
            };
            let skin = |part: Part| match part {
                _ if i == 0 => Skin::Brick,
                Part::Bay if top => Skin::White,
                Part::Bay => Skin::Wood,
                _ => Skin::Blue,
            };
            for (part, span, middles) in &parts {
                let holes = middles.iter().filter(|&&u| i > 0 || u != 31.8).map(|&u| match part {
                    Part::Bay if top => window(u, 0.8, floor, Pane::Balcony),
                    Part::Bay => window(u, 0.95, floor, Pane::Pair),
                    Part::Flush if u != 31.8 => window(u, 0.4, floor, Pane::Slim),
                    _ => window(u, 0.85, floor, Pane::Pair),
                });
                let mut holes: Vec<_> = holes.collect();
                let entry = if west { TO_POOL } else { TO_CARS };
                if i == 0 && entry[0] > span[0] && entry[2] < span[1] {
                    holes.push(Hole {
                        at: [entry[0], entry[1]],
                        y: [floor - 0.06, HEAD],
                        pane: Pane::Doors,
                    });
                    holes.push(Hole {
                        at: [entry[1], entry[2]],
                        y: [floor + 0.08, HEAD],
                        pane: Pane::Shop(1),
                    });
                }
                all.push(Run {
                    way,
                    face: face(*part),
                    span: *span,
                    y,
                    skin: skin(*part),
                    holes,
                });
            }
            // The sides of what stands forward.
            let across = if west { [0.0, SHY] } else { [SHY_BACK, DEEP] };
            for pair in parts.windows(2) {
                let ((a, span, _), (b, ..)) = (&pair[0], &pair[1]);
                if face(*a) != face(*b) {
                    let (way, part) = if face(*a) == forward {
                        (Way::South, *a)
                    } else {
                        (Way::North, *b)
                    };
                    all.push(Run {
                        way,
                        face: span[1],
                        span: across,
                        y,
                        skin: skin(part),
                        holes: vec![],
                    });
                }
            }
        }
    }
    for (y, skins) in [
        ([FOOT, BASE], [Skin::Brick; 2]),
        ([BASE, SOFFIT], [Skin::Wood, Skin::Blue]),
    ] {
        all.push(Run {
            way: Way::North,
            face: 0.0,
            span: [0.0, SHY_BACK],
            y,
            skin: skins[0],
            holes: vec![],
        });
        all.push(Run {
            way: Way::South,
            face: LONG,
            span: [SHY, DEEP],
            y,
            skin: skins[1],
            holes: vec![],
        });
    }
    all
}

pub fn build(m: &mut Model) {
    panels::build(&SITE, m, &runs(), [SHY, SHY_BACK]);
    // The head of the lift.
    firm(m, Mat::Trim, [27.4, 11.4, 29.7, 14.8], [SOFFIT + 0.2, 9.15]);
    m.light(SITE.at(31.2, -1.0), HEAD + 0.1, 40_000.0, 9.0);
    m.light(SITE.at(31.4, DEEP + 1.0), HEAD + 0.1, 40_000.0, 9.0);
}

pub fn draw(s: &mut Scene) {
    panels::draw(&SITE, s, &runs(), BASE);
    let deck = [CEILINGS[2], FLOORS[3]];
    for west in [true, false] {
        let faces = if west { [SHY, 0.0] } else { [SHY_BACK, DEEP] };
        for (_, span, doors) in parts(west).iter().filter(|p| p.0 == Part::Bay) {
            panels::balcony(&SITE, s, *span, doors, faces, deck);
        }
        // A band along the top of the brick.
        for (part, span, _) in parts(west) {
            let face = if part == Part::Shy { faces[0] } else { faces[1] };
            let v = if west {
                [face - 0.09, face - 0.055]
            } else {
                [face + 0.055, face + 0.09]
            };
            SITE.cuboid(
                s,
                C(0xa58a68),
                [span[0] + 0.05, span[1] - 0.05],
                [BASE - 0.24, BASE - 0.14],
                v,
            );
        }
        // An awning of steel slats over the door.
        let out = |d: f32| if west { -d } else { DEEP + d };
        let both = |a: f32, b: f32| [out(a).min(out(b)), out(a).max(out(b))];
        let (u, half, y) = (if west { 31.55 } else { 31.8 }, 1.2, HEAD + 0.28);
        for i in 0..8 {
            let d = 0.1 + 0.15 * i as f32;
            SITE.cuboid(s, M(Mat::Metal), [u - half, u + half], [y, y + 0.06], both(d, d + 0.09));
        }
        for side in [-half, half] {
            SITE.cuboid(
                s,
                M(Mat::Metal),
                [u + side - 0.03, u + side + 0.03],
                [y - 0.06, y + 0.12],
                both(0.06, 1.3),
            );
        }
        SITE.cuboid(
            s,
            M(Mat::Metal),
            [u - half, u + half],
            [y - 0.08, y + 0.14],
            both(1.3, 1.36),
        );
    }
    // Steel doors out of the stairs, which stay shut.
    for (f, at) in [(SITE.left(-0.05), -9.65), (SITE.right(LONG + 0.05), 9.65)] {
        slab(
            s,
            C(0x8d9196),
            f,
            [at - 0.5, at + 0.5],
            [FLOORS[0], FLOORS[0] + 2.15],
            [0.0, 0.03],
        );
        slab(
            s,
            C(0x2a3036),
            f,
            [at + 0.36, at + 0.4],
            [FLOORS[0] + 0.95, FLOORS[0] + 1.15],
            [0.03, 0.09],
        );
    }
    roof::sheet(
        &SITE,
        s,
        [LONG, DEEP],
        HIGH,
        SOFFIT,
        &[
            [-0.6, 2.9],
            [8.7, 12.0],
            [17.9, 21.2],
            [27.0, 32.9],
            [38.5, 41.8],
            [47.7, 51.0],
            [60.6, 64.9],
        ],
    );
    let height = |v: f32| HIGH[0] + (HIGH[1] - HIGH[0]) * v / DEEP;
    for at in VENTS {
        roof::vent(&SITE, s, at, height(at[1]));
    }
    for at in MACHINES {
        roof::machine(&SITE, s, at, height(at[1]));
    }
}

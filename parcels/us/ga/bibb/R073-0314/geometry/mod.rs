//! 310 Cherry Street: the Tubman Museum of African American Art, History and Culture, open here since 2015.
//! A long gold-stucco block with a ribbed oval dome over its rotunda, crossed by two pointed glass gables.
//! Both floors can be walked: in by the front door, round the rotunda and its rooms, up the curving stair, and
//! round the balcony to the galleries and the hall. So can the staff's side: the plant, offices and stores, the two
//! egress stairs and the loading yard. The lift does not move.
//!
//! The plan of the rooms is from the county's construction drawings of 2022 (CEB Architects), used for their
//! dimensions only. `plan.rs` has it. Heights outside are from the USGS lidar survey.

mod building;
mod plan;

use crate::city::{world::parcel::*, *};
use plan::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0314"],
    address: "310 Cherry St",
    evidence: &[
        Evidence {
            what: "Heights of the parapet, dome and gables",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Walls, rooms, doors, columns, the oval of the rotunda, the opening above it and the run of the stair on both floors",
            known: Known::Measured,
            from: "Scaled off CEB Architects' construction plans of 2022, on the county's bid site",
        },
        Evidence {
            what: "Porch columns at 24 ft spacing, and a back that mirrors the front with four columns and an entrance",
            known: Known::Measured,
            from: "The same plans",
        },
        Evidence {
            what: "Front: window wall, name, brick base, louvres, small windows and colours",
            known: Known::Seen,
            from: "Google Street View, from the owner, and Verner Johnson's photos",
        },
        Evidence {
            what: "Ribbed copper dome over the rotunda, crossed by two ridged roofs, opened May 2015",
            known: Known::Seen,
            from: "Wikipedia and news reports",
        },
        Evidence {
            what: "Rotunda floor, white bands, glass balustrade, clerestory, dome underside and red trusses; wood floors upstairs; mural room doors, Harriet Tubman spine, lions, window of the landing",
            known: Known::Seen,
            from: "The museum's 360 degree tour of about 2020 and Verner Johnson's photos",
        },
        Evidence {
            what: "Which room is which of the galleries, the north classroom and the mural room",
            known: Known::Seen,
            from: "Tour photos matched to the plans by eye; the plans show no door to the mural room",
        },
        Evidence {
            what: "Staff rooms, stores, plant rooms, offices, both egress stairs, the loading dock and ramp: where their walls and most doors are",
            known: Known::Measured,
            from: "The same plans",
        },
        Evidence {
            what: "The west wing upstairs built out as drawn (hall, stage, booth, dressing rooms, toilets, stores): that the work was done",
            known: Known::Guess,
            from: "The 2022 proposal; a 2026 rental sheet names a ballroom",
        },
        Evidence {
            what: "Second floor 5.8 m above the first, ceilings, door and window heights",
            known: Known::Guess,
            from: "Estimated from the tour photos",
        },
        Evidence {
            what: "Window heights, ground windows of the back and ends, and no upstairs windows there",
            known: Known::Guess,
            from: "Plan shows the places; no elevation drawing or photo of the back",
        },
        Evidence {
            what: "Which way doors swing, the doors to the classrooms, restrooms and closets, the steps up to the back doors, the loading yard's ground",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The shape of the egress stairs (two flights each, one door upstairs in the west one), the flights to the booth and stage, and how high the booth is",
            known: Known::Guess,
            from: "The plans give their wells; the flights are made to fit",
        },
        Evidence {
            what: "The heights of the dock, ramp and yard steps, their rails and bumpers, the rolled door, and the steps at the three new back doors",
            known: Known::Guess,
            from: "Run down to the lidar ground",
        },
        Evidence {
            what: "The lift: doors only, since nothing in the game rides",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Fittings, machines, shelves, columns, ducts, desks and finishes of the staff rooms and unfinished wings",
            known: Known::Guess,
            from: "Toilets and basins are counted from the plans",
        },
        Evidence {
            what: "Yellow walls of the store and north classroom, the donors' board, the V-shaped case and the tracks of lamps",
            known: Known::Seen,
            from: "The museum's 360 degree tour; their exact places are by eye",
        },
        Evidence {
            what: "Upstairs front windows of the offices, classroom and director",
            known: Known::Measured,
            from: "The same plans",
        },
        Evidence {
            what: "Furniture, exhibit cases, works of art, lamps and machines on the roof",
            known: Known::Guess,
            from: "Stand-ins, placed by eye",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    open_ground: false,

    at: Vec2::new(475.0, 202.0),

    cellars: Vec::new,
    doors,

    tops,

    contents: building::contents,
    ground: Scene::tubman_walk,
};

/// The steps up to the back porch.
const BACK_STEPS: [f32; 4] = [-4.0, 17.4, 4.0, 20.6];

/// The ground at a place on the plan, above the ground floor.
fn outside(x: f32, z: f32) -> f32 {
    map::ground(MIDDLE + Vec2::new(x, z)) - base()
}

/// The ways up from the ground outside: in the loading yard the dock, the steps to it and the ramp along the wall,
/// and the steps at the three doors in the back and the ends. Each runs down to the ground where it lands.
fn yard() -> Vec<Flight> {
    let down = |head: [f32; 2], foot: [f32; 2], width: f32, smooth: bool| {
        let (head, foot) = (Vec2::from(head), Vec2::from(foot));
        Flight {
            foot,
            head,
            width,
            rise: (outside(foot.x, foot.y), 0.0),
            thick: 3.0,
            smooth,
        }
    };
    let dock = |x0: f32, x1: f32| Flight {
        foot: Vec2::new(x0, 3.65),
        head: Vec2::new(x1, 3.65),
        width: 3.3,
        rise: (0.0, 0.0),
        thick: 3.0,
        smooth: true,
    };
    vec![
        dock(-40.6, -33.15),
        down([-40.6, 2.75], [-43.2, 2.75], 1.2, false),
        down([-34.05, 5.3], [-34.05, 16.4], 1.7, true),
        down([-46.5, 2.0], [-46.5, 4.9], 1.4, false),
        down([20.0, 16.8], [20.0, 19.4], 1.4, false),
        down([27.8, 0.0], [30.4, 0.0], 1.4, false),
    ]
}

/// The height of the ground at the foot of the back steps, above the ground floor.
fn back_ground() -> f32 {
    map::ground(MIDDLE + Vec2::new(0.0, BACK_STEPS[3])) - base()
}

/// A rectangle without the stretches that `holes` gives at each z, as thin trapezoids.
fn floor_pieces([x0, z0, x1, z1]: [f32; 4], strip: f32, holes: impl Fn(f32) -> Vec<(f32, f32)>) -> Vec<[Vec2; 4]> {
    let solid = |z: f32| {
        let (mut from, mut spans) = (x0, Vec::new());
        for (a, b) in holes(z) {
            if a.min(x1) > from {
                spans.push((from, a.min(x1)));
            }
            from = from.max(b);
        }
        if x1 > from {
            spans.push((from, x1));
        }
        spans
    };
    let count = ((z1 - z0) / strip).ceil() as usize;
    let mut pieces = Vec::new();
    for i in 0..count {
        let (a, b) = (
            z0 + (z1 - z0) * i as f32 / count as f32,
            z0 + (z1 - z0) * (i + 1) as f32 / count as f32,
        );
        let (mut near, mut far) = (solid(a + 0.001), solid(b - 0.001));
        if near.len() != far.len() {
            near = solid((a + b) / 2.0);
            far = near.clone();
        }
        pieces.extend(
            near.into_iter()
                .zip(far)
                .map(|((l0, r0), (l1, r1))| [Vec2::new(l0, a), Vec2::new(r0, a), Vec2::new(r1, b), Vec2::new(l1, b)]),
        );
    }
    pieces
}

fn block(plan: impl IntoIterator<Item = Vec2>) -> Vec<[f32; 2]> {
    plan.into_iter().map(|p| (MIDDLE + p).into()).collect()
}

fn rect([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    block([
        Vec2::new(x0, z0),
        Vec2::new(x1, z0),
        Vec2::new(x1, z1),
        Vec2::new(x0, z1),
    ])
}

fn doors() -> Vec<Door> {
    let mut doors = Vec::new();
    for run in runs() {
        for gap in &run.gaps {
            let Fill::Door(leaf) = gap.fill else { continue };
            let (along, into) = (run.along(), run.along().perp() * leaf.into);
            let mut hang = |id: &'static str, s: f32, way: f32, width: f32| {
                let p = MIDDLE + run.a + along * s;
                doors.push(Door {
                    id,
                    label: leaf.label,
                    hinge: Vec3::new(p.x, base() + gap.sill + 0.01, p.y),
                    along: along * way,
                    into,
                    width,
                    height: 2.3,
                    mat: if ["mural", "music", "exit", "dock", "plant", "mechanical"]
                        .iter()
                        .any(|word| id.contains(word))
                    {
                        Mat::Steel
                    } else {
                        Mat::Pine
                    },
                    panes: if leaf.glazed { 1 } else { 0 },
                    open: leaf.open,
                });
            };
            let (s0, s1) = (gap.at - gap.width / 2.0, gap.at + gap.width / 2.0);
            match leaf.pair {
                Some(second) => {
                    hang(leaf.id, s0, 1.0, gap.width / 2.0);
                    hang(second, s1, -1.0, gap.width / 2.0);
                }
                None => hang(leaf.id, s0, 1.0, gap.width),
            }
        }
    }
    doors
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (rect([-47.8, -17.4, 27.8, 17.2]), base() + PARAPET),
        (rect([-9.0, -9.0, 9.0, 9.0]), base() + 22.0),
    ]
}

impl Scene {
    /// The walk from Cherry Street to the porch: red pavers in a grid of concrete.
    pub(in crate::city) fn tubman_walk(&mut self, tile: IVec2) {
        let west = MIDDLE.x - 8.0;
        let outline = |[x0, z0, x1, z1]: [f32; 4]| [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
        self.paint_in(tile, Mat::Concrete, &outline([west, 160.0, west + 16.0, 184.8]), 1);
        for (row, column) in (0..5).flat_map(|row| (0..3).map(move |column| (row, column))) {
            let (x, z) = (west + 0.5 + column as f32 * 5.2, 161.0 + row as f32 * 4.6);
            self.paint_in(tile, Mat::RedPaver, &outline([x, z, x + 4.6, z + 3.9]), 2);
        }
    }
}

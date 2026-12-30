//! The floor plan: every wall with its doors and windows, the floors, and the posts of the porches.

use super::{
    walls::{
        BRICK, DRESSING, FRAMED,
        Fill::{self, Casement, Lattice, Pair, Transom},
        Hole, Leaf, Look, OWNER, RENDERED, Run, TENANT,
    },
    *,
};

const NEW: Leaf = Leaf {
    id: "",
    label: "",
    mat: Mat::Trim,
    panes: 0,
    back: true,
    left: true,
    open: false,
};
/// The brown doors to the outside, and the dark ones in the owners' rooms.
const BROWN: Leaf = Leaf {
    mat: Mat::BrownShingle,
    panes: 2,
    ..NEW
};

fn way(at: [f32; 2], leaf: Leaf) -> Hole {
    Hole {
        at,
        y: [FLOOR, DOOR],
        fill: Fill::Door(leaf),
    }
}

fn window(at: [f32; 2], leaves: usize) -> Hole {
    Hole {
        at,
        y: [SILL, LINTEL],
        fill: Casement(leaves),
    }
}

fn outer(a: [f32; 2], b: [f32; 2], looks: [Look; 2], high: f32, holes: Vec<Hole>) -> Run {
    Run {
        site: &SITE,
        a,
        b,
        looks,
        thick: [0.13, 0.14],
        high,
        holes,
    }
}

/// A thin wall between two rooms.
fn inner(site: &'static Site, a: [f32; 2], b: [f32; 2], looks: [Look; 2], holes: Vec<Hole>) -> Run {
    Run {
        site,
        a,
        b,
        looks,
        thick: [0.05, 0.08],
        high: HEAD,
        holes,
    }
}

pub fn runs() -> Vec<Run> {
    let home = [BRICK, TENANT];
    let mut runs = vec![
        // The front, from the tower to the porch: first the owners' dressing room and bath.
        outer(
            [3.6, 2.5],
            [7.07, 2.5],
            [BRICK, DRESSING],
            43.4,
            vec![window([4.28, 4.81], 1), window([5.92, 6.43], 1)],
        ),
        outer(
            [7.07, 2.5],
            [18.78, 2.5],
            home,
            43.4,
            vec![
                window([8.15, 9.18], 2),
                window([12.04, 13.04], 2),
                window([14.56, 15.08], 1),
                window([17.64, 18.16], 1),
                way(
                    [15.86, 16.87],
                    Leaf {
                        id: "porter_front",
                        label: "Tenants' door",
                        ..BROWN
                    },
                ),
            ],
        ),
        outer([18.78, 2.5], [18.78, 5.45], home, 43.35, vec![window([3.44, 4.47], 2)]),
        outer(
            [18.78, 9.64],
            [18.78, 11.89],
            home,
            43.35,
            vec![window([10.16, 11.19], 2)],
        ),
        outer(
            [18.78, 11.89],
            [13.98, 11.89],
            home,
            HEAD,
            vec![window([15.9, 16.92], 2)],
        ),
        outer(
            [13.98, 11.89],
            [13.98, 9.66],
            home,
            43.35,
            vec![window([10.16, 11.19], 2)],
        ),
        outer(
            [13.98, 9.66],
            [13.98, 7.73],
            [RENDERED, TENANT],
            HEAD,
            vec![way(
                [8.14, 9.0],
                Leaf {
                    id: "porter_dining",
                    label: "Dining room",
                    left: false,
                    ..BROWN
                },
            )],
        ),
        // Along the covered walk.
        Run {
            thick: [0.07, 0.07],
            ..outer(
                [13.98, 7.87],
                [7.1, 7.87],
                [RENDERED, TENANT],
                HEAD,
                vec![
                    window([9.62, 10.66], 2),
                    way(
                        [12.66, 13.59],
                        Leaf {
                            id: "porter_hall",
                            label: "Hall",
                            left: false,
                            ..BROWN
                        },
                    ),
                ],
            )
        },
        // The kitchen and what is beyond it.
        outer(
            [18.78, 5.45],
            [21.9, 5.45],
            [FRAMED, TENANT],
            43.4,
            vec![window([19.75, 20.26], 1), window([20.55, 21.06], 1)],
        ),
        outer(
            [21.9, 5.45],
            [23.68, 5.45],
            [
                FRAMED,
                Look {
                    wall: C(0xb59a86),
                    ..TENANT
                },
            ],
            43.4,
            vec![Hole {
                at: [22.05, 23.5],
                y: [FLOOR + 0.8, FLOOR + 2.5],
                fill: Lattice,
            }],
        ),
        outer(
            [23.68, 5.45],
            [23.68, 8.25],
            [
                FRAMED,
                Look {
                    wall: C(0xb59a86),
                    ..TENANT
                },
            ],
            43.3,
            vec![
                way(
                    [6.33, 7.27],
                    Leaf {
                        id: "porter_side",
                        label: "Side entry",
                        back: false,
                        left: false,
                        ..BROWN
                    },
                ),
                Hole {
                    at: [5.62, 6.16],
                    y: [FLOOR + 0.8, FLOOR + 2.5],
                    fill: Lattice,
                },
                Hole {
                    at: [7.44, 7.98],
                    y: [FLOOR + 0.8, FLOOR + 2.5],
                    fill: Lattice,
                },
            ],
        ),
        outer([23.68, 8.25], [23.68, 9.64], home, 43.3, vec![]),
        outer(
            [23.68, 9.64],
            [18.78, 9.64],
            [FRAMED, TENANT],
            43.3,
            vec![window([22.1, 22.6], 1), window([20.58, 21.08], 1)],
        ),
    ];
    let both = [TENANT, TENANT];
    runs.extend([
        inner(
            &SITE,
            [18.68, 5.4],
            [18.68, 9.7],
            both,
            vec![
                way(
                    [6.22, 7.1],
                    Leaf {
                        id: "porter_kitchen",
                        label: "Kitchen",
                        back: false,
                        left: false,
                        open: true,
                        ..NEW
                    },
                ),
                way(
                    [8.42, 9.26],
                    Leaf {
                        id: "porter_kitchen_dining",
                        label: "Kitchen",
                        back: false,
                        left: false,
                        open: true,
                        ..NEW
                    },
                ),
            ],
        ),
        inner(
            &SITE,
            [21.9, 5.6],
            [21.9, 9.5],
            both,
            vec![
                way(
                    [6.33, 7.24],
                    Leaf {
                        id: "porter_side_entry",
                        label: "Side entry",
                        panes: 2,
                        back: false,
                        left: false,
                        ..NEW
                    },
                ),
                Hole {
                    at: [6.33, 7.24],
                    y: [DOOR + 0.12, DOOR + 0.5],
                    fill: Transom,
                },
                way(
                    [8.45, 9.22],
                    Leaf {
                        id: "porter_storage",
                        label: "Storage",
                        left: false,
                        ..NEW
                    },
                ),
            ],
        ),
        inner(&SITE, [21.85, 8.19], [23.5, 8.19], both, vec![]),
        inner(
            &SITE,
            [14.1, 7.75],
            [18.6, 7.75],
            both,
            vec![way(
                [14.46, 15.37],
                Leaf {
                    id: "porter_living_dining",
                    label: "Dining room",
                    left: false,
                    open: true,
                    ..NEW
                },
            )],
        ),
        inner(
            &SITE,
            [14.24, 2.7],
            [14.24, 7.8],
            both,
            vec![
                way(
                    [3.3, 4.12],
                    Leaf {
                        id: "porter_bedroom",
                        label: "Bedroom",
                        open: true,
                        ..NEW
                    },
                ),
                way(
                    [6.72, 7.6],
                    Leaf {
                        id: "porter_hall_living",
                        label: "Hall",
                        open: true,
                        ..NEW
                    },
                ),
            ],
        ),
        inner(
            &SITE,
            [8.0, 6.47],
            [14.2, 6.47],
            both,
            vec![
                way(
                    [9.14, 10.06],
                    Leaf {
                        id: "porter_bedroom_two",
                        label: "Bedroom",
                        back: false,
                        left: false,
                        open: true,
                        ..NEW
                    },
                ),
                way(
                    [12.54, 13.47],
                    Leaf {
                        id: "porter_bedroom_one",
                        label: "Bedroom",
                        back: false,
                        left: false,
                        open: true,
                        ..NEW
                    },
                ),
            ],
        ),
        inner(
            &SITE,
            [8.14, 6.42],
            [8.14, 7.85],
            both,
            vec![way(
                [6.72, 7.6],
                Leaf {
                    id: "porter_bath",
                    label: "Bath",
                    back: false,
                    left: false,
                    open: true,
                    ..NEW
                },
            )],
        ),
        inner(&SITE, [7.03, 5.74], [8.14, 6.55], both, vec![]),
        inner(&SITE, [7.14, 2.7], [7.14, 5.86], [TENANT, DRESSING], vec![]),
        inner(&SITE, [5.3, 5.1], [7.1, 5.1], [DRESSING, TENANT], vec![]),
        inner(
            &SITE,
            [5.43, 2.7],
            [5.43, 5.1],
            [DRESSING, DRESSING],
            vec![way(
                [2.86, 3.68],
                Leaf {
                    id: "porter_owners_bath",
                    label: "Bath",
                    back: false,
                    open: true,
                    ..NEW
                },
            )],
        ),
        inner(
            &SITE,
            [5.43, 4.52],
            [4.55, 5.34],
            [Look { wall: TAN, ..DRESSING }, DRESSING],
            vec![],
        ),
        inner(&SITE, [5.43, 6.8], [5.84, 6.1], [Look { ..TENANT }, TENANT], vec![]),
        inner(&SITE, [5.84, 6.1], [5.4, 5.1], [Look { ..TENANT }, TENANT], vec![]),
        // The end of the big room: beside the arch to the tower, and the slanting piece with the arched cupboard.
        inner(&SITE, [4.6, 5.36], [2.42, 4.25], [OWNER, DRESSING], vec![]),
        inner(&SITE, [5.2, 6.8], [4.55, 5.3], [OWNER, OWNER], vec![]),
    ]);
    let askew = |a, b, looks, high, holes| Run {
        site: &WING,
        ..outer(a, b, looks, high, holes)
    };
    let dark = Leaf {
        mat: Mat::BrownShingle,
        ..NEW
    };
    runs.extend([
        askew(
            [2.1, 0.0],
            [10.35, 0.0],
            [BRICK, OWNER],
            43.45,
            vec![window([3.85, 5.0], 2), window([6.0, 7.08], 2), window([8.09, 9.19], 2)],
        ),
        askew(
            [2.1, 5.46],
            [2.1, 0.0],
            [BRICK, OWNER],
            HEAD,
            vec![way(
                [2.28, 3.28],
                Leaf {
                    id: "porter_porch",
                    label: "Owners' porch",
                    panes: 2,
                    left: false,
                    ..dark
                },
            )],
        ),
        askew(
            [5.45, 5.5],
            [2.13, 5.5],
            [Look { wall: RED, ..BRICK }, OWNER],
            43.45,
            vec![Hole {
                at: [3.62, 5.0],
                y: [FLOOR, DOOR + 0.05],
                fill: Pair(
                    Leaf {
                        id: "porter_terrace",
                        label: "Terrace",
                        panes: 1,
                        ..dark
                    },
                    "porter_terrace_two",
                ),
            }],
        ),
        inner(
            &WING,
            [10.06, 5.15],
            [7.15, 5.15],
            [OWNER, OWNER],
            vec![Hole {
                at: [7.95, 9.25],
                y: [FLOOR, DOOR],
                fill: Pair(
                    Leaf {
                        id: "porter_kitchenette",
                        label: "Kitchenette",
                        panes: 1,
                        open: true,
                        ..dark
                    },
                    "porter_kitchenette_two",
                ),
            }],
        ),
        askew(
            [7.2, 7.3],
            [7.2, 5.26],
            [Look { wall: RED, ..BRICK }, OWNER],
            43.3,
            vec![window([6.5, 7.02], 1)],
        ),
        askew(
            [10.1, 7.3],
            [7.2, 7.3],
            [FRAMED, OWNER],
            HEAD,
            vec![
                window([7.48, 8.0], 1),
                way(
                    [8.5, 9.4],
                    Leaf {
                        id: "porter_kitchenette_walk",
                        label: "Kitchenette",
                        ..BROWN
                    },
                ),
            ],
        ),
        inner(&WING, [10.14, 5.0], [10.14, 7.27], [TENANT, OWNER], vec![]),
    ]);
    runs
}

pub struct Ground {
    pub plan: Vec<[f32; 2]>,
    pub y: f32,
    pub mat: Mat,
}

pub fn floors() -> Vec<Ground> {
    let ground = |plan: Vec<[f32; 2]>, y: f32, mat: Mat| Ground {
        plan: wound(plan),
        y,
        mat,
    };
    let (inside, outside) = (FLOOR, FLOOR - 0.03);
    vec![
        ground(SITE.plan([8.1, 2.55, 18.7, 7.8]), inside, Mat::Pine),
        ground(
            SITE.outline(&[[7.07, 2.55], [8.1, 2.55], [8.1, 6.5], [7.07, 5.75]]),
            inside,
            Mat::Pine,
        ),
        ground(SITE.plan([14.05, 7.8, 18.7, 11.8]), inside, Mat::Pine),
        ground(SITE.plan([18.7, 5.5, 21.9, 9.6]), inside, Mat::Pine),
        ground(SITE.plan([21.9, 5.5, 23.6, 8.2]), inside, Mat::RedPaver),
        ground(SITE.plan([21.9, 8.2, 23.6, 9.6]), inside, Mat::Pine),
        // The dressing room and the two baths.
        ground(
            SITE.outline(&[
                [3.3, 2.55],
                [7.07, 2.55],
                [7.07, 5.1],
                [5.4, 5.1],
                [4.55, 5.34],
                [2.6, 4.3],
            ]),
            inside,
            Mat::Pine,
        ),
        ground(
            SITE.outline(&[[5.4, 5.1], [7.07, 5.1], [7.07, 7.86], [5.2, 6.75]]),
            inside,
            Mat::Stone,
        ),
        ground(
            SITE.outline(&[[7.07, 5.75], [8.1, 6.5], [8.1, 7.86], [7.07, 7.86]]),
            inside,
            Mat::Stone,
        ),
        ground(
            WING.outline(&[
                [2.14, 0.1],
                [10.4, 0.1],
                [11.05, 1.5],
                [11.05, 3.9],
                [10.1, 5.2],
                [2.14, 5.4],
            ]),
            inside,
            Mat::OakFloor,
        ),
        ground(WING.plan([7.2, 5.2, 10.1, 7.25]), inside, Mat::OakFloor),
        // The porches, the covered walk and the terrace.
        ground(SITE.plan([13.86, 0.25, 18.86, 2.5]), outside, Mat::RedPaver),
        ground(
            SITE.outline(&[[7.16, 7.87], [13.98, 7.87], [13.98, 9.63], [6.2, 9.63]]),
            outside,
            Mat::Cobble,
        ),
        ground(WING.plan([-0.1, -0.1, 2.14, 5.5]), outside, Mat::Cobble),
        ground(WING.plan([-0.1, 5.5, 7.2, 8.7]), outside, Mat::Cobble),
        ground(WING.plan([7.2, 7.3, 9.05, 8.7]), outside, Mat::Cobble),
    ]
}

/// The parts of the house from afar: the outline, the height of the eaves, and the highest point.
pub fn blocks() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    let turret = (0..12)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 12.0;
            SITE.at(tower::MIDDLE.x + 1.96 * a.cos(), tower::MIDDLE.y + 1.96 * a.sin())
                .to_array()
        })
        .collect();
    vec![
        (wound(SITE.plan([5.4, 2.5, 13.98, 7.87])), 43.2, 45.6),
        (wound(SITE.plan([13.98, 2.5, 18.78, 11.89])), 43.2, 45.6),
        (wound(SITE.plan([18.78, 5.45, 23.68, 9.64])), 43.2, 44.7),
        (wound(WING.plan([2.1, 0.0, 10.9, 5.5])), 43.2, 45.6),
        (wound(turret), 44.8, 48.1),
    ]
}

pub fn doors() -> Vec<Door> {
    runs().iter().flat_map(Run::doors).collect()
}

/// Rows of posts under a beam: the frame, the places of the posts, and whether each has a post of its own.
fn arcades() -> Vec<(&'static Site, Vec<[f32; 2]>)> {
    vec![
        (&SITE, vec![[14.06, 0.45], [15.58, 0.45], [17.11, 0.45], [18.65, 0.45]]),
        (&SITE, vec![[14.06, 2.38], [14.06, 0.45]]),
        (&SITE, vec![[18.65, 0.45], [18.65, 2.38]]),
        (
            &SITE,
            vec![
                [13.86, 9.45],
                [12.37, 9.45],
                [10.88, 9.45],
                [9.41, 9.45],
                [7.92, 9.45],
                [6.35, 9.45],
            ],
        ),
        (&WING, vec![[0.12, 4.88], [0.12, 3.45], [0.12, 2.03], [0.12, 0.62]]),
        (&WING, vec![[0.62, 0.12], [1.98, 0.12]]),
        (&WING, vec![[1.98, 5.38], [0.62, 5.38]]),
    ]
}

/// The brick corners of the owners' porch.
const PIERS: [[f32; 4]; 4] = [
    [0.0, 0.0, 0.24, 0.52],
    [0.24, 0.0, 0.52, 0.24],
    [0.0, 4.98, 0.24, 5.5],
    [0.24, 5.26, 0.52, 5.5],
];

pub fn build(m: &mut Model) {
    for run in runs() {
        run.build(m);
    }
    for (site, posts) in arcades() {
        for [u, v] in posts {
            m.solid(
                Mat::BrownShingle,
                site.plan([u - 0.1, v - 0.1, u + 0.1, v + 0.1]),
                FOOT + 1.0,
                BEAM[0],
            );
        }
    }
    for r in PIERS {
        m.solid(Mat::Maroon, WING.plan(r), FOOT, HEAD + 0.3);
    }
    // The ends of the porches' floors, of brick.
    for (site, r) in [
        (&SITE, [13.83, 0.22, 18.89, 0.3]),
        (&SITE, [13.83, 0.3, 13.89, 2.5]),
        (&SITE, [18.83, 0.3, 18.89, 2.5]),
        (&WING, [-0.16, -0.16, -0.08, 8.76]),
        (&WING, [-0.08, -0.16, 2.1, -0.08]),
        (&WING, [-0.08, 8.68, 9.05, 8.76]),
    ] {
        m.show(Mat::RedBrick, site.plan(r), FOOT, FLOOR - 0.022);
    }
}

/// Boards or bricks laid in rows over a floor, each a little lighter or darker.
pub fn boards(
    s: &mut Scene,
    site: &Site,
    [u0, v0, u1, v1]: [f32; 4],
    along: bool,
    wide: f32,
    paints: [Ink; 3],
    y: f32,
) {
    let mut dice = walls::Dice((u0 * 311.0 + v1 * 97.0).abs() as u32 + 3);
    let ([a, b], [near, far]) = if along {
        ([v0, v1], [u0, u1])
    } else {
        ([u0, u1], [v0, v1])
    };
    let rows = ((b - a) / wide).round().max(1.0) as usize;
    let step = (b - a) / rows as f32;
    for i in 0..rows {
        let mut from = near;
        while from < far - 0.01 {
            let to = (from + wide * (4.0 + 10.0 * dice.roll())).min(far);
            let (x, paint) = (a + step * i as f32, paints[(dice.roll() * 3.0) as usize % 3]);
            let r = if along {
                [from, x, to, x + step - 0.008]
            } else {
                [x, from, x + step - 0.008, to]
            };
            let [p, q, r, t] = r;
            site.level(s, paint, &[[p, q], [r, q], [r, t], [p, t]], y, true);
            from = to;
        }
    }
}

pub fn draw(s: &mut Scene) {
    for run in runs() {
        run.draw(s);
    }
    for (site, posts) in arcades() {
        for w in posts.windows(2) {
            let (f, half) = site.between(w[0], w[1]);
            slab(s, TIMBER, f, [-half - 0.12, half + 0.12], BEAM, [-0.11, 0.11]);
            // A curved brace on each post.
            for way in [-1.0, 1.0] {
                let r = (half - 0.1).min(0.62);
                let corner = [way * (half - 0.1 - r), BEAM[0] - r];
                let arc = |r: f32| -> Vec<[f32; 2]> {
                    (0..=6)
                        .map(|i| {
                            let a = i as f32 / 6.0 * std::f32::consts::FRAC_PI_2;
                            [corner[0] + way * r * a.cos(), corner[1] + r * a.sin()]
                        })
                        .collect()
                };
                band(s, TIMBER, f, &arc(r - 0.02), &arc(r + 0.12), [-0.05, 0.05]);
            }
        }
    }
    // Between the owners' beams and the eaves.
    for (a, b) in [
        ([0.0, 5.5], [0.0, 0.0]),
        ([0.0, 0.0], [2.1, 0.0]),
        ([2.1, 5.5], [0.0, 5.5]),
    ] {
        let (f, half) = WING.between(a, b);
        slab(
            s,
            TIMBER,
            f,
            [-half + 0.02, half - 0.02],
            [BEAM[1], 43.45],
            [-0.2, -0.02],
        );
    }
    let (f, half) = SITE.between([13.98, 9.55], [6.3, 9.55]);
    slab(s, TIMBER, f, [-half, half], [BEAM[1], 42.85], [-0.16, 0.0]);
    // The boarded ceilings of the porches.
    let under = BEAM[1] - 0.01;
    let boarded: [(&Site, Vec<[f32; 2]>); 3] = [
        (&SITE, vec![[13.9, 0.35], [18.8, 0.35], [18.8, 2.5], [13.9, 2.5]]),
        (&SITE, vec![[7.16, 7.87], [13.98, 7.87], [13.98, 9.5], [6.25, 9.5]]),
        (&WING, vec![[0.05, 0.05], [2.1, 0.05], [2.1, 5.45], [0.05, 5.45]]),
    ];
    for (site, corners) in boarded {
        site.level(s, TIMBER, &corners, under, false);
    }
    // Floors.
    let pine = [C(0x6b3f25), C(0x7a4a2c), C(0x5e3620)];
    let oak = [C(0x7d5330), C(0x8a5e38), C(0x72492a)];
    let slate = [C(0x6f7274), C(0x7d7466), C(0x5f676e)];
    let red = [C(0x86533f), C(0x9a6a50), C(0x75503f)];
    let y = FLOOR + 0.012;
    for r in [
        [7.3, 2.8, 14.1, 6.4],
        [8.2, 6.5, 14.1, 7.7],
        [14.3, 2.8, 18.5, 7.65],
        [14.3, 7.8, 18.5, 11.6],
        [18.7, 5.75, 21.8, 9.35],
        [21.95, 8.25, 23.4, 9.35],
    ] {
        boards(s, &SITE, r, r != [7.3, 2.8, 14.1, 6.4], 0.12, pine, y);
    }
    boards(s, &SITE, [4.4, 2.8, 5.3, 4.5], true, 0.12, pine, y);
    boards(s, &WING, [2.45, 0.3, 10.1, 4.95], true, 0.14, oak, y);
    boards(s, &WING, [7.5, 5.2, 10.0, 7.0], true, 0.14, oak, y);
    boards(s, &SITE, [21.95, 5.75, 23.4, 8.1], false, 0.3, red, y);
    let y = FLOOR - 0.018;
    boards(s, &SITE, [13.92, 0.32, 18.8, 2.48], true, 0.12, red, y);
    boards(s, &SITE, [7.2, 7.9, 13.95, 9.6], true, 0.12, slate, y);
    boards(s, &WING, [-0.05, 0.0, 2.05, 5.48], false, 0.12, slate, y);
    boards(s, &WING, [-0.05, 5.52, 5.3, 8.66], true, 0.12, slate, y);
    boards(s, &WING, [5.3, 6.5, 7.15, 8.66], true, 0.12, slate, y);
    boards(s, &WING, [7.2, 7.34, 9.0, 8.66], true, 0.12, slate, y);
}

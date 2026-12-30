//! The rooms from the ground floor up to the attic: their walls, floors, ceilings, doors and lamps.
//!
//! The plans are the museum's own drawings of three floors, measured by their scale. The looks are from a film round the house, and from
//! photos. Rooms that no picture shows are plain. All is in the note `docs/research/hay-house.md`.

use super::*;
use crate::city::{
    Mat,
    world::runs::{Fill, Hole, Kind, Leaf, Run, Side},
};
use Gap::*;

/// The floors of the storeys, and the ceilings under them.
pub const GROUND: f32 = 18.45;
pub const SECOND: f32 = 27.9;
pub const THIRD: f32 = 32.6;
/// The landing of the great stair with the linen closet, and the rooms over it, some steps higher than the other bedrooms.
pub const LANDING: f32 = 25.4;
pub const ANNEX: f32 = 28.9;

/// How the walls of a room look: the walls, the frames, and what covers their foot, with its height.
#[derive(Clone, Copy)]
pub struct Look(Ink, Ink, Option<(f32, Ink)>);

const MARBLE: Look = Look(C(0xd6b66e), C(0xf0e8d6), Some((1.0, C(0x9a5a44))));
const RED: Look = Look(C(0xd8cdb4), C(0xefe6d2), None);
const GREEN: Look = Look(C(0xa8963c), C(0x8a5a34), None);
const GOLD: Look = Look(C(0xd79c52), C(0xf0e6cf), None);
const WALNUT: Look = Look(C(0xcdb676), DARK, Some((1.5, DARK)));
const DINING: Look = Look(C(0xd9c08a), OAK, Some((1.05, OAK)));
const BALL: Look = Look(C(0x7390ad), OAK, Some((0.9, OAK)));
const PINK: Look = Look(C(0xd9b0b4), C(0xc99fa6), None);
const PLAIN: Look = Look(C(0xd8d2c0), C(0xece8dc), None);
const UPPER: Look = Look(C(0xd8bf90), C(0xeee6d2), Some((1.0, C(0x8b6a4a))));
const MASTER: Look = Look(C(0x8fb3ab), C(0xeee9dc), None);
const ELLEN: Look = Look(C(0x93b08f), C(0xeee9dc), None);
const TWIN: Look = Look(C(0x8e9aa8), C(0xe6e3da), None);
const CHILD: Look = Look(C(0xe3dcc4), C(0xeeeade), None);
const BATH: Look = Look(C(0x55775f), C(0xeae7de), Some((1.2, C(0xeceae4))));
const TILED: Look = Look(C(0xe8e7e0), C(0xf2f0ea), None);
const NANNY: Look = Look(C(0xcbbfa6), C(0xd9cfb8), None);
const LINEN: Look = Look(C(0xc3a878), C(0xb8986a), None);
const ATTIC: Look = Look(C(0xb9ac94), C(0x7a5f45), None);
const HALL: Look = Look(C(0xd8bd6a), C(0x7a5232), Some((1.0, C(0x7a5232))));
const SUMMER: Look = Look(C(0x9fb083), C(0xe9e5d6), None);
const LIVING: Look = Look(C(0xd6c9a8), OAK, None);
const COOK: Look = Look(C(0xd5cfba), C(0xb9ae94), None);
const VAULT: Look = Look(C(0xe6e2d8), C(0xe6e2d8), None);
const DARK_WOOD: u32 = 0x43291c;
const OAK_WOOD: u32 = 0x8f6236;
pub const DARK: Ink = C(DARK_WOOD);
pub const OAK: Ink = C(OAK_WOOD);

/// Along x or along z, between the faces to the lower and to the higher side.
#[derive(Clone, Copy)]
enum At {
    X(f32, f32),
    Z(f32, f32),
}

/// What is in a wall. Places are along it on the map, with half the width. Heights of windows are over the lab's floor, those of ways over
/// the floor there.
#[derive(Clone, Copy)]
enum Gap {
    Win(f32, f32, [f32; 2]),
    Way(f32, f32, f32),
    /// An open way with a round head.
    Arch(f32, f32, f32),
    /// Its name and what it leads to, which way it opens, whether its hinge is at the lower end, and whether it is open at first.
    Hung(f32, f32, f32, &'static str, &'static str, bool, bool, bool),
    Two(f32, f32, f32, &'static str, &'static str, &'static str),
    Shut(f32, f32, f32),
}

/// The foot of walls, the floor that a skirting stands on, and their top.
#[derive(Clone, Copy)]
struct Storey(f32, Option<f32>, f32);

const BELOW: Storey = Storey(18.35, Some(GROUND), 22.65);
const MIDDLE: Storey = Storey(22.65, Some(FLOOR), 27.65);
const ABOVE: Storey = Storey(27.65, Some(SECOND), 32.45);
const TOP: Storey = Storey(32.45, Some(THIRD), 35.35);
/// The outer walls of the ground floor, from the footing.
const BELOW_OUT: Storey = Storey(FOOT, Some(GROUND), 22.65);
/// The wings on the main floor.
const WINGS: Storey = Storey(22.65, Some(FLOOR), 29.25);

struct Built {
    run: Run,
    dados: [Option<(f32, Ink)>; 2],
    arches: Vec<(f32, f32, f32)>,
}

/// The walls and what one steps on in their ways.
#[derive(Default)]
struct Plan {
    walls: Vec<Built>,
    sills: Vec<([f32; 4], f32)>,
}

impl Plan {
    fn wall(&mut self, storey: Storey, at: At, [a, b]: [f32; 2], looks: [Option<Look>; 2], gaps: &[Gap]) {
        let Storey(foot, floor, high) = storey;
        let level = floor.unwrap_or(foot);
        let (lo, hi, along) = match at {
            At::X(lo, hi) => (lo, hi, true),
            At::Z(lo, hi) => (lo, hi, false),
        };
        // The front of a wall along x looks to the higher side, and that of one along z to the lower.
        let ends = if along {
            [vec2(a, hi), vec2(b, hi)]
        } else {
            [vec2(lo, a), vec2(lo, b)]
        };
        let look = |l: Option<Look>| {
            l.map_or(
                Side {
                    wall: BRICK,
                    trim: WHITE,
                    kind: Kind::Plain,
                    floor: None,
                },
                |l| Side {
                    wall: l.0,
                    trim: l.1,
                    kind: Kind::Plain,
                    floor,
                },
            )
        };
        let order = if along { [1, 0] } else { [0, 1] };
        let mut arches = Vec::new();
        let holes = gaps
            .iter()
            .map(|g| {
                let hole = |u: f32, half: f32, y: [f32; 2], fill: Fill| Hole {
                    at: [u - half - a, u + half - a],
                    y,
                    fill,
                };
                let mut sill = |u: f32, half: f32| {
                    let (p, q) = (lo - 0.06, hi + 0.06);
                    self.sills.push((
                        if along {
                            [u - half, p, u + half, q]
                        } else {
                            [p, u - half, q, u + half]
                        },
                        level + 0.012,
                    ));
                };
                match *g {
                    // A little wider than the frame outside, whose edge would lie in its plane.
                    Win(u, half, [y0, y1]) => hole(u, half + 0.012, [y0 - 0.012, y1 + 0.012], Fill::Glass(1)),
                    Way(u, half, high) => {
                        sill(u, half);
                        hole(u, half, [level, level + high], Fill::Open)
                    }
                    Arch(u, half, high) => {
                        sill(u, half);
                        arches.push((u - a, half, high));
                        hole(u, half, [level, level + high], Fill::Open)
                    }
                    Hung(u, half, high, id, label, up, left, open) => {
                        sill(u, half);
                        let mat = if id == "hay_niche" {
                            Mat::Buff
                        } else {
                            let framed = |rgb: u32| looks.iter().flatten().any(|l| matches!(l.1, C(ink) if ink == rgb));
                            if framed(DARK_WOOD) {
                                Mat::Bark
                            } else if framed(OAK_WOOD) {
                                Mat::OakFloor
                            } else {
                                Mat::Trim
                            }
                        };
                        hole(
                            u,
                            half,
                            [level, level + high],
                            Fill::Door(Leaf {
                                id,
                                label,
                                mat,
                                panes: 0,
                                back: up != along,
                                left,
                                open,
                            }),
                        )
                    }
                    Two(u, half, high, id, other, label) => {
                        sill(u, half);
                        hole(
                            u,
                            half,
                            [level, level + high],
                            Fill::Pair(
                                Leaf {
                                    id,
                                    label,
                                    mat: Mat::Bark,
                                    panes: 1,
                                    back: up_in(along),
                                    left: true,
                                    open: false,
                                },
                                other,
                            ),
                        )
                    }
                    Shut(u, half, high) => hole(u, half, [level, level + high], Fill::Shut(2)),
                }
            })
            .collect();
        let half = (hi - lo) / 2.0;
        let run = Run {
            a: ends[0],
            b: ends[1],
            sides: order.map(|i| look(looks[i])),
            thick: [half; 2],
            foot,
            high,
            crown: Vec::new(),
            lights: Vec::new(),
            base: None,
            holes,
        };
        self.walls.push(Built {
            run,
            dados: order.map(|i| looks[i].and_then(|l| l.2)),
            arches,
        });
    }

    /// A wall at any angle, from the left to the right as seen from outside, with a window in its middle.
    fn slant(
        &mut self,
        storey: Storey,
        [p, q]: [[f32; 2]; 2],
        thick: f32,
        inner: Look,
        window: Option<(f32, [f32; 2])>,
    ) {
        let Storey(foot, floor, high) = storey;
        let (a, b) = (Vec2::from(p), Vec2::from(q));
        let long = a.distance(b);
        let holes = window
            .into_iter()
            .map(|(half, [y0, y1])| Hole {
                at: [long / 2.0 - half - 0.012, long / 2.0 + half + 0.012],
                y: [y0 - 0.012, y1 + 0.012],
                fill: Fill::Glass(1),
            })
            .collect();
        let sides = [
            Side {
                wall: BRICK,
                trim: WHITE,
                kind: Kind::Plain,
                floor: None,
            },
            Side {
                wall: inner.0,
                trim: inner.1,
                kind: Kind::Plain,
                floor,
            },
        ];
        let run = Run {
            a,
            b,
            sides,
            thick: [0.12, thick - 0.12],
            foot,
            high,
            crown: Vec::new(),
            lights: Vec::new(),
            base: None,
            holes,
        };
        self.walls.push(Built {
            run,
            dados: [None, None],
            arches: Vec::new(),
        });
    }
}

/// Pairs of doors open into the house, to the higher side for the front one.
fn up_in(along: bool) -> bool {
    !along
}

/// The round ends of the wings, from left to right as seen from outside.
fn round_end(at: [f32; 2], way: f32) -> Vec<[f32; 2]> {
    let turned = |[out, aside]: [f32; 2]| [at[0] + way * out, at[1] - way * aside];
    [
        [0.0, -2.1],
        [1.05, -1.82],
        [1.92, -1.05],
        [1.92, 1.05],
        [1.05, 1.82],
        [0.0, 2.1],
    ]
    .into_iter()
    .map(turned)
    .collect()
}

static PLAN: LazyLock<Plan> = LazyLock::new(|| {
    let mut p = Plan::default();
    ground_floor(&mut p);
    main_floor(&mut p);
    upstairs(&mut p);
    attic(&mut p);
    p
});

/// The places of the windows on the sides of the main part, and how high they are on each floor.
const SIDES: [f32; 4] = [48.95, 52.85, 55.25, 59.15];
const LOW: [f32; 2] = [19.6, 21.7];
const SIDE_MAIN: [f32; 2] = [23.1, 26.04];
const SIDE_UPPER: [f32; 2] = [28.0, 31.24];

fn ground_floor(p: &mut Plan) {
    let low = |z: f32| Win(z, 0.45, LOW);
    // The main part.
    p.wall(
        BELOW_OUT,
        At::X(47.5, 48.0),
        [-575.7, -558.4],
        [Some(VAULT), Some(HALL)],
        &[Hung(-567.05, 0.55, 2.2, "hay_tunnel", "Wind tunnel", true, true, true)],
    );
    p.wall(
        BELOW_OUT,
        At::Z(-558.9, -558.4),
        [47.55, 61.25],
        [Some(PLAIN), None],
        &SIDES.map(low),
    );
    p.wall(
        BELOW_OUT,
        At::Z(-575.7, -575.2),
        [47.55, 60.95],
        [None, Some(LIVING)],
        &[low(SIDES[0]), low(SIDES[3]), Way(54.4, 1.9, 2.9)],
    );
    p.wall(
        BELOW,
        At::Z(-565.2, -564.7),
        [47.95, 60.25],
        [Some(HALL), Some(SUMMER)],
        &[
            Hung(50.8, 0.48, 2.15, "hay_larder", "Larder", true, true, true),
            Hung(
                57.6,
                0.48,
                2.15,
                "hay_summer_dining",
                "Summer dining room",
                true,
                true,
                true,
            ),
        ],
    );
    p.wall(
        BELOW,
        At::Z(-569.4, -568.9),
        [47.95, 60.25],
        [Some(LIVING), Some(HALL)],
        &[
            Hung(
                50.8,
                0.48,
                2.15,
                "hay_summer_living_front",
                "Summer living room",
                false,
                true,
                true,
            ),
            Hung(
                57.6,
                0.48,
                2.15,
                "hay_summer_living_back",
                "Summer living room",
                false,
                true,
                true,
            ),
        ],
    );
    p.wall(
        BELOW,
        At::X(54.4, 54.7),
        [-564.75, -558.85],
        [Some(COOK), Some(SUMMER)],
        &[],
    );
    p.wall(
        BELOW,
        At::X(60.2, 61.4),
        [-575.25, -562.35],
        [Some(LIVING), Some(HALL)],
        &[
            Hung(-570.6, 0.48, 2.15, "hay_scullery_front", "Scullery", true, true, true),
            Hung(-566.0, 0.5, 2.15, "hay_ground_hall", "Entrance hall", true, false, true),
            Hung(
                -563.8,
                0.46,
                2.15,
                "hay_summer_dining_back",
                "Summer dining room",
                false,
                true,
                true,
            ),
        ],
    );
    p.wall(
        BELOW,
        At::X(60.2, 61.7),
        [-562.36, -558.6],
        [Some(SUMMER), Some(PLAIN)],
        &[],
    );
    for w in west::BAY3.windows(2) {
        p.slant(BELOW_OUT, [w[0], w[1]], 0.36, LIVING, Some((0.42, LOW)));
    }
    // The entrance hall, the lift and the scullery.
    p.wall(
        BELOW,
        At::Z(-567.4, -567.15),
        [61.35, 71.75],
        [Some(COOK), Some(HALL)],
        &[Shut(62.2, 0.45, 2.1), Way(65.6, 0.7, 2.4)],
    );
    p.wall(
        BELOW,
        At::X(63.0, 63.2),
        [-568.95, -567.35],
        [Some(PLAIN), Some(COOK)],
        &[],
    );
    p.wall(
        BELOW,
        At::Z(-568.95, -568.75),
        [61.35, 63.15],
        [Some(COOK), Some(PLAIN)],
        &[],
    );
    p.wall(
        BELOW,
        At::Z(-562.8, -562.3),
        [61.35, 72.2],
        [Some(HALL), Some(PLAIN)],
        &[
            Hung(61.98, 0.44, 2.15, "hay_offices", "Offices", true, false, true),
            Hung(
                70.95,
                0.46,
                2.15,
                "hay_ground_back",
                "Toilets and office",
                false,
                true,
                true,
            ),
        ],
    );
    p.wall(
        BELOW_OUT,
        At::X(71.7, 72.2),
        [-572.3, -562.3],
        [Some(HALL), None],
        &[
            Win(-568.75, 0.5, [19.4, 21.4]),
            Two(
                -565.05,
                0.8,
                2.3,
                "hay_visitors_left",
                "hay_visitors_right",
                "Visitors' entrance",
            ),
        ],
    );
    p.wall(
        BELOW_OUT,
        At::Z(-572.3, -571.8),
        [69.0, 72.15],
        [None, Some(COOK)],
        &[Hung(
            70.5,
            0.46,
            2.15,
            "hay_scullery_back",
            "Back door",
            true,
            true,
            false,
        )],
    );
    // The old kitchen in the west wing.
    let wing = |at: At, span: [f32; 2], inner: Look, gaps: &[Gap], p: &mut Plan, outside_low: bool| {
        p.wall(
            BELOW_OUT,
            at,
            span,
            if outside_low {
                [None, Some(inner)]
            } else {
                [Some(inner), None]
            },
            gaps,
        );
    };
    wing(
        At::X(60.9, 61.4),
        [-583.0, -575.24],
        COOK,
        &[low(-580.9), low(-577.7)],
        p,
        true,
    );
    wing(
        At::X(68.7, 69.2),
        [-583.0, -572.25],
        COOK,
        &[Win(-580.7, 0.5, [19.6, 21.6]), Win(-576.4, 0.5, [19.6, 21.6])],
        p,
        false,
    );
    p.wall(
        BELOW,
        At::X(68.7, 69.2),
        [-572.24, -567.35],
        [Some(COOK), Some(COOK)],
        &[Hung(
            -569.5,
            0.46,
            2.15,
            "hay_scullery_lobby",
            "Back of the scullery",
            false,
            true,
            true,
        )],
    );
    p.wall(
        BELOW,
        At::Z(-574.5, -573.9),
        [61.35, 68.75],
        [Some(COOK), Some(COOK)],
        &[Hung(
            65.2,
            0.5,
            2.15,
            "hay_old_kitchen",
            "Old kitchen",
            false,
            true,
            true,
        )],
    );
    wing(
        At::Z(-583.0, -582.5),
        [60.95, 69.15],
        COOK,
        &[Way(65.1, 1.4, 2.7)],
        p,
        true,
    );
    // The offices in the east wing.
    wing(
        At::X(61.2, 61.7),
        [-558.65, -551.5],
        PLAIN,
        &[
            Win(-555.9, 0.45, LOW),
            Win(-553.4, 0.45, LOW),
            Hung(-557.5, 0.44, 2.15, "hay_areaway", "Side door", true, true, false),
        ],
        p,
        true,
    );
    wing(At::X(69.4, 69.9), [-562.35, -551.5], PLAIN, &[], p, false);
    wing(
        At::Z(-552.0, -551.5),
        [61.25, 69.85],
        PLAIN,
        &[Way(65.5, 1.4, 2.7)],
        p,
        false,
    );
    p.wall(
        BELOW,
        At::X(63.0, 63.15),
        [-562.35, -556.75],
        [Some(PLAIN), Some(PLAIN)],
        &[
            Hung(-560.9, 0.44, 2.15, "hay_small_office", "Small office", true, true, true),
            Hung(-558.1, 0.44, 2.15, "hay_machines", "Machines", true, true, false),
        ],
    );
    p.wall(
        BELOW,
        At::Z(-559.6, -559.45),
        [63.1, 69.45],
        [Some(PLAIN), Some(PLAIN)],
        &[],
    );
    p.wall(
        BELOW,
        At::Z(-556.9, -556.7),
        [61.65, 69.45],
        [Some(PLAIN), Some(PLAIN)],
        &[Hung(62.35, 0.44, 2.15, "hay_staff", "Staff office", true, true, true)],
    );
    for (at, way) in [(BAYS[0].0, 1.0), (BAYS[1].0, -1.0)] {
        for (i, w) in round_end(at, way).windows(2).enumerate() {
            p.slant(
                BELOW_OUT,
                [w[0], w[1]],
                0.36,
                if way > 0.0 { PLAIN } else { COOK },
                (i == 2).then_some((0.5, [19.5, 21.3])),
            );
        }
    }
    // Under the kitchen and the porch behind.
    back_part(
        p,
        BELOW_OUT,
        BELOW,
        PLAIN,
        "hay_directors",
        "Director's office",
        [19.0, 21.34],
    );
    // The vaulted passage under the porch, and the wine cellar under the steps.
    p.wall(
        BELOW,
        At::X(45.3, 45.7),
        [-574.95, -559.15],
        [Some(VAULT), Some(VAULT)],
        &[Way(-567.05, 0.55, 2.2)],
    );
    p.wall(
        BELOW,
        At::Z(-575.3, -574.9),
        [45.35, 47.45],
        [Some(VAULT), Some(VAULT)],
        &[],
    );
    p.wall(
        BELOW,
        At::Z(-559.2, -558.8),
        [45.35, 47.45],
        [Some(VAULT), Some(VAULT)],
        &[],
    );
    let cellar = Storey(CELLAR - 0.1, None, 20.6);
    p.wall(
        cellar,
        At::Z(-568.05, -567.85),
        [42.95, 45.35],
        [Some(VAULT), Some(VAULT)],
        &[],
    );
    p.wall(
        cellar,
        At::Z(-566.25, -566.05),
        [42.95, 45.35],
        [Some(VAULT), Some(VAULT)],
        &[],
    );
    for [a, b] in [[-569.7, -567.85], [-566.25, -564.4]] {
        p.wall(cellar, At::X(42.9, 43.1), [a, b], [Some(COOK), Some(COOK)], &[]);
    }
    p.wall(
        cellar,
        At::X(40.4, 40.6),
        [-569.7, -564.4],
        [Some(COOK), Some(COOK)],
        &[],
    );
    p.wall(
        cellar,
        At::Z(-569.7, -569.5),
        [40.55, 42.95],
        [Some(COOK), Some(COOK)],
        &[],
    );
    p.wall(
        cellar,
        At::Z(-564.6, -564.4),
        [40.55, 42.95],
        [Some(COOK), Some(COOK)],
        &[],
    );
}

/// The floor of the wine cellar.
const CELLAR: f32 = 17.95;

/// The part of 1901 to 1908 behind the east wing, on one floor.
fn back_part(p: &mut Plan, out: Storey, inner: Storey, look: Look, id: &'static str, label: &'static str, y: [f32; 2]) {
    let main = y[0] > 22.0;
    let [x0, z0, x1, z1] = GLAZED;
    let windows = |[a, b]: [f32; 2], count: usize| -> Vec<Gap> {
        let step = (b - a) / count as f32;
        (0..count)
            .map(|i| a + (i as f32 + 0.5) * step)
            .map(|c| Win(c, if main { step / 2.0 - 0.18 } else { 0.4 }, y))
            .collect()
    };
    p.wall(
        out,
        At::X(z1 - 0.5, z1),
        [x0, x1],
        [Some(look), None],
        &windows([x0, x1], 3),
    );
    p.wall(
        out,
        At::Z(x1 - 0.5, x1),
        [z0 + 0.05, z1 - 0.05],
        [Some(look), None],
        &windows([z0, z1], 2),
    );
    p.wall(
        out,
        At::Z(x0, x0 + 0.5),
        [z0 - 0.05, z1 - 0.05],
        [None, Some(look)],
        &[Way(70.95, 0.46, 2.15)],
    );
    p.wall(
        inner,
        At::Z(-556.55, -556.35),
        [69.85, z1 - 0.45],
        [Some(look), Some(look)],
        &[Hung(73.0, 0.46, 2.15, id, label, true, true, true)],
    );
    // The gap between the walls, closed at the back.
    p.wall(out, At::X(71.55, 71.85), [-562.35, x0 + 0.05], [Some(PLAIN), None], &[]);
}

fn main_floor(p: &mut Plan) {
    let front = |x: f32| Win(x, 0.55, [23.05, 25.94]);
    let side = |z: f32| Win(z, 0.45, SIDE_MAIN);
    // The main part.
    p.wall(
        MIDDLE,
        At::X(47.5, 48.0),
        [-575.7, -568.95],
        [None, Some(GOLD)],
        &[front(-573.7), front(-570.5)],
    );
    p.wall(
        MIDDLE,
        At::X(47.5, 48.0),
        [-569.05, -565.05],
        [None, Some(MARBLE)],
        &[
            Two(-567.05, 0.92, 2.35, "hay_front_left", "hay_front_right", "Front door"),
            Win(-567.05, 0.6, [25.42, 26.05]),
        ],
    );
    p.wall(
        MIDDLE,
        At::X(47.5, 48.0),
        [-565.15, -558.4],
        [None, Some(RED)],
        &[front(-563.6), front(-560.4)],
    );
    p.wall(
        MIDDLE,
        At::Z(-558.9, -558.4),
        [47.55, 54.65],
        [Some(RED), None],
        &[side(SIDES[0]), side(SIDES[1])],
    );
    p.wall(
        MIDDLE,
        At::Z(-558.9, -558.4),
        [54.45, 61.25],
        [Some(GREEN), None],
        &[side(SIDES[2]), side(SIDES[3])],
    );
    p.wall(
        MIDDLE,
        At::Z(-575.7, -575.2),
        [47.55, 60.95],
        [None, Some(GOLD)],
        &[side(SIDES[0]), side(SIDES[3]), Arch(54.4, 1.9, 3.9)],
    );
    p.wall(
        MIDDLE,
        At::Z(-569.4, -568.9),
        [47.95, 60.25],
        [Some(GOLD), Some(MARBLE)],
        &[Arch(51.0, 0.62, 3.0), Arch(57.6, 0.95, 3.2)],
    );
    p.wall(
        MIDDLE,
        At::Z(-565.2, -564.7),
        [47.95, 54.6],
        [Some(MARBLE), Some(RED)],
        &[Arch(51.0, 0.62, 3.0)],
    );
    p.wall(
        MIDDLE,
        At::Z(-565.2, -564.7),
        [54.5, 60.25],
        [Some(MARBLE), Some(GREEN)],
        &[Arch(57.6, 0.95, 3.2)],
    );
    p.wall(
        MIDDLE,
        At::X(54.4, 54.7),
        [-564.75, -558.85],
        [Some(RED), Some(GREEN)],
        &[Arch(-561.8, 1.35, 3.5)],
    );
    for w in west::BAY3.windows(2) {
        p.slant(MIDDLE, [w[0], w[1]], 0.36, GOLD, Some((0.42, SIDE_MAIN)));
    }
    p.wall(
        MIDDLE,
        At::X(60.2, 61.4),
        [-575.25, -568.8],
        [Some(GOLD), Some(BALL)],
        &[Arch(-572.3, 2.0, 3.7)],
    );
    p.wall(
        MIDDLE,
        At::X(60.2, 61.3),
        [-569.05, -564.95],
        [Some(MARBLE), Some(WALNUT)],
        &[Hung(
            -565.95,
            0.55,
            2.7,
            "hay_walnut_hall",
            "Walnut hall",
            true,
            false,
            true,
        )],
    );
    p.wall(
        MIDDLE,
        At::X(60.2, 61.3),
        [-565.05, -562.55],
        [Some(GREEN), Some(WALNUT)],
        &[Hung(
            -563.85,
            0.46,
            2.5,
            "hay_green_parlor",
            "Green parlor",
            false,
            true,
            false,
        )],
    );
    p.wall(
        MIDDLE,
        At::X(60.2, 61.7),
        [-562.65, -558.6],
        [Some(GREEN), Some(DINING)],
        &[Hung(
            -560.1,
            0.5,
            2.6,
            "hay_dining_room",
            "Dining room",
            true,
            false,
            true,
        )],
    );
    // The walnut hall between the wings.
    p.wall(
        MIDDLE,
        At::Z(-567.4, -567.15),
        [61.25, 70.196],
        [Some(PLAIN), Some(WALNUT)],
        &[
            Shut(62.2, 0.45, 2.4),
            Arch(64.8, 0.95, 3.1),
            Hung(68.1, 0.44, 2.15, "hay_walnut_closet", "Closet", false, false, false),
        ],
    );
    p.wall(
        Storey(22.65, Some(FLOOR), 25.17),
        At::Z(-567.4, -567.15),
        [70.2, 71.75],
        [Some(PLAIN), Some(WALNUT)],
        &[Hung(70.95, 0.44, 2.1, "hay_back_room", "Back room", false, true, true)],
    );
    // The niche on the landing is a door, which hides the linen closet.
    p.wall(
        Storey(25.17, Some(LANDING), 27.65),
        At::Z(-567.4, -567.15),
        [70.2, 71.75],
        [Some(LINEN), Some(WALNUT_HIGH)],
        &[Hung(70.95, 0.44, 2.1, "hay_niche", "Painted niche", false, true, false)],
    );
    p.wall(
        MIDDLE,
        At::Z(-562.8, -562.3),
        [61.25, 72.2],
        [Some(WALNUT), Some(PLAIN)],
        &[
            Arch(64.8, 0.95, 3.1),
            Hung(70.95, 0.44, 2.1, "hay_kitchen_hall", "Kitchen", true, true, true),
        ],
    );
    p.wall(
        Storey(22.65, Some(FLOOR), 25.25),
        At::X(69.9, 70.1),
        [-567.2, -564.2],
        [Some(WALNUT), Some(PLAIN)],
        &[Hung(-565.0, 0.44, 2.1, "hay_passage", "Passage", true, true, true)],
    );
    // The lift, and the closets beside the ways to the wings.
    p.wall(
        MIDDLE,
        At::Z(-568.95, -568.75),
        [61.35, 68.75],
        [Some(BALL), Some(PLAIN)],
        &[Arch(64.8, 1.45, 3.5)],
    );
    for z in [63.0, 66.6] {
        p.wall(
            MIDDLE,
            At::X(z, z + 0.2),
            [-568.8, -567.35],
            [Some(BALL), Some(BALL)],
            &[],
        );
        p.wall(
            MIDDLE,
            At::X(z, z + 0.2),
            [-562.35, -561.35],
            [Some(DINING), Some(DINING)],
            &[],
        );
    }
    p.wall(
        WINGS,
        At::Z(-561.4, -561.2),
        [61.65, 69.45],
        [Some(PLAIN), Some(DINING)],
        &[
            Hung(62.35, 0.42, 2.3, "hay_dining_closet_front", "Closet", true, true, false),
            Arch(64.9, 1.45, 3.5),
            Hung(68.1, 0.42, 2.3, "hay_dining_closet_back", "Closet", true, false, false),
        ],
    );
    // The ballroom.
    let tall = |x: f32| Win(x, 0.52, [23.0, 26.24]);
    p.wall(
        WINGS,
        At::X(60.9, 61.4),
        [-583.0, -575.1],
        [None, Some(BALL)],
        &[tall(-580.9), tall(-577.7)],
    );
    p.wall(
        WINGS,
        At::X(68.7, 69.2),
        [-583.0, -572.25],
        [Some(BALL), None],
        &[
            Win(-580.7, 0.5, [23.1, 26.34]),
            Win(-576.6, 0.5, [23.1, 26.34]),
            Arch(-574.0, 0.6, 2.8),
        ],
    );
    p.wall(
        MIDDLE,
        At::X(68.7, 69.7),
        [-572.35, -567.35],
        [Some(BALL), Some(PLAIN)],
        &[],
    );
    p.wall(
        WINGS,
        At::Z(-583.0, -582.5),
        [60.95, 69.15],
        [None, Some(BALL)],
        &[Arch(65.1, 1.55, 3.5)],
    );
    // Ruth's room.
    let ruth = Storey(22.3, Some(FLOOR), 27.3);
    p.wall(
        ruth,
        At::Z(west::RUTH[0], west::RUTH[0] + 0.39),
        [69.24, 72.0],
        [None, Some(PINK)],
        &[Win(70.7, 0.42, [23.4, 26.14])],
    );
    p.wall(
        ruth,
        At::X(71.6, 72.0),
        [west::RUTH[0] + 0.05, -572.3],
        [Some(PINK), None],
        &[],
    );
    p.wall(ruth, At::Z(-572.5, -572.32), [69.15, 71.65], [Some(PINK), None], &[]);
    // The dining room.
    p.wall(
        WINGS,
        At::X(61.2, 61.7),
        [-558.65, -551.5],
        [None, Some(DINING)],
        &[tall(-556.6), tall(-553.4)],
    );
    p.wall(
        WINGS,
        At::X(69.4, 69.9),
        [-562.35, -551.5],
        [Some(DINING), Some(PLAIN)],
        &[Hung(-560.4, 0.46, 2.5, "hay_kitchen", "Kitchen", true, true, true)],
    );
    p.wall(
        WINGS,
        At::Z(-552.0, -551.5),
        [61.25, 69.85],
        [Some(DINING), None],
        &[Arch(65.5, 1.55, 3.5)],
    );
    for (at, way) in [(BAYS[0].0, 1.0), (BAYS[1].0, -1.0)] {
        for (i, w) in round_end(at, way).windows(2).enumerate() {
            p.slant(
                Storey(22.65, Some(FLOOR), 28.15),
                [w[0], w[1]],
                0.36,
                if way > 0.0 { DINING } else { BALL },
                (i == 2).then_some((0.9, [22.98, 26.4])),
            );
        }
    }
    back_part(
        p,
        Storey(22.65, Some(FLOOR), 26.4),
        Storey(22.65, Some(FLOOR), 26.4),
        COOK,
        "hay_back_porch",
        "Back porch",
        [23.5, 25.45],
    );
    // The back of the middle: the little room, the linen closet over it, and the tall window of the stair.
    p.wall(
        Storey(22.65, Some(FLOOR), 25.2),
        At::X(71.7, 72.2),
        [-572.3, -562.3],
        [Some(PLAIN), None],
        &[Win(-568.75, 0.5, [23.4, 24.8]), Win(-565.05, 0.5, [23.4, 24.8])],
    );
    p.wall(
        Storey(22.65, Some(FLOOR), 25.2),
        At::Z(-572.3, -571.8),
        [69.1, 72.15],
        [None, Some(PLAIN)],
        &[],
    );
    let linen = Storey(25.2, Some(LANDING), 28.65);
    p.wall(linen, At::Z(-572.3, -571.8), [69.1, 72.15], [None, Some(LINEN)], &[]);
    p.wall(
        linen,
        At::X(71.7, 72.2),
        [-572.3, -567.2],
        [Some(LINEN), None],
        &[Win(-568.75, 0.5, [26.3, 27.84])],
    );
    p.wall(
        Storey(25.2, None, 33.05),
        At::X(71.7, 72.2),
        [-567.35, -562.3],
        [Some(WALNUT_HIGH), None],
        &[Win(-565.05, 0.95, [26.1, 30.84])],
    );
}

/// The marbled walls round the stair, over the wood.
const WALNUT_HIGH: Look = Look(WALNUT.0, WALNUT.1, None);

fn upstairs(p: &mut Plan) {
    let front = |x: f32| Win(x, 0.5, [27.95, 31.14]);
    let side = |z: f32| Win(z, 0.45, SIDE_UPPER);
    p.wall(
        ABOVE,
        At::X(47.5, 48.0),
        [-575.7, -568.95],
        [None, Some(TWIN)],
        &[front(-573.7), front(-570.5)],
    );
    p.wall(
        ABOVE,
        At::X(47.5, 48.0),
        [-569.05, -565.05],
        [None, Some(UPPER)],
        &[
            Win(-568.19, 0.2, [27.95, 30.4]),
            Win(-567.05, 0.62, [27.95, 30.94]),
            Win(-565.91, 0.2, [27.95, 30.4]),
        ],
    );
    p.wall(
        ABOVE,
        At::X(47.5, 48.0),
        [-565.15, -558.4],
        [None, Some(ELLEN)],
        &[front(-563.6), front(-560.4)],
    );
    for (at, north, south, outside_low) in [
        (At::Z(-575.7, -575.2), TWIN, CHILD, true),
        (At::Z(-558.9, -558.4), ELLEN, MASTER, false),
    ] {
        let looks = |l: Look| if outside_low { [None, Some(l)] } else { [Some(l), None] };
        p.wall(
            ABOVE,
            at,
            [47.55, 54.6],
            looks(north),
            &[side(SIDES[0]), side(SIDES[1])],
        );
        p.wall(
            ABOVE,
            at,
            [54.5, 60.55],
            looks(south),
            &[side(SIDES[2]), side(SIDES[3])],
        );
    }
    p.wall(
        ABOVE,
        At::Z(-569.4, -568.9),
        [47.95, 54.55],
        [Some(TWIN), Some(UPPER)],
        &[Hung(49.3, 0.46, 2.4, "hay_twin", "Blue bedroom", false, false, true)],
    );
    p.wall(
        ABOVE,
        At::Z(-569.4, -568.9),
        [54.45, 60.25],
        [Some(CHILD), Some(UPPER)],
        &[Hung(
            59.55,
            0.46,
            2.4,
            "hay_children",
            "Children's room",
            false,
            true,
            true,
        )],
    );
    p.wall(
        ABOVE,
        At::Z(-565.2, -564.7),
        [47.95, 54.55],
        [Some(UPPER), Some(ELLEN)],
        &[Hung(
            49.3,
            0.46,
            2.4,
            "hay_mary_ellen",
            "Mary Ellen's room",
            true,
            false,
            true,
        )],
    );
    p.wall(
        ABOVE,
        At::Z(-565.2, -564.7),
        [54.45, 60.25],
        [Some(UPPER), Some(MASTER)],
        &[Hung(
            59.3,
            0.46,
            2.4,
            "hay_master",
            "The Hays' bedroom",
            true,
            true,
            true,
        )],
    );
    // Between each pair of bedrooms, with a bathroom of 1912 in a corner of the front one.
    p.wall(
        ABOVE,
        At::X(54.4, 54.6),
        [-575.25, -569.35],
        [Some(TWIN), Some(CHILD)],
        &[Hung(
            -574.3,
            0.46,
            2.15,
            "hay_west_passage",
            "Children's room",
            true,
            false,
            true,
        )],
    );
    p.wall(
        ABOVE,
        At::X(54.4, 54.6),
        [-564.75, -558.85],
        [Some(ELLEN), Some(MASTER)],
        &[Hung(
            -559.8,
            0.46,
            2.15,
            "hay_east_passage",
            "The Hays' bedroom",
            true,
            true,
            true,
        )],
    );
    for (look, x, wall, door, name) in [
        (TWIN, [-571.65, -569.35], [-571.65, -571.5], -570.5, "hay_twin_bath"),
        (ELLEN, [-564.75, -562.45], [-562.6, -562.45], -563.6, "hay_ellen_bath"),
    ] {
        p.wall(
            ABOVE,
            At::X(52.2, 52.35),
            x,
            [Some(look), Some(TILED)],
            &[Hung(door, 0.44, 2.15, name, "Bathroom", false, true, false)],
        );
        p.wall(
            ABOVE,
            At::Z(wall[0], wall[1]),
            [52.3, 54.45],
            if x[1] > -565.0 {
                [Some(TILED), Some(look)]
            } else {
                [Some(look), Some(TILED)]
            },
            &[],
        );
    }
    // To the back: the wall over the roof of the middle, and the ways into it.
    p.wall(ABOVE, At::X(60.2, 60.6), [-575.7, -572.25], [Some(CHILD), None], &[]);
    p.wall(ABOVE, At::X(60.2, 60.6), [-562.35, -558.4], [Some(MASTER), None], &[]);
    p.wall(
        ABOVE,
        At::X(60.2, 61.3),
        [-572.3, -569.04],
        [Some(CHILD), Some(BATH)],
        &[Hung(
            -571.12,
            0.46,
            2.3,
            "hay_children_bath",
            "Children's bathroom",
            false,
            true,
            true,
        )],
    );
    p.wall(
        ABOVE,
        At::X(60.2, 61.3),
        [-569.05, -565.05],
        [Some(UPPER), Some(UPPER)],
        &[Arch(-566.25, 0.85, 3.3)],
    );
    p.wall(
        ABOVE,
        At::X(60.2, 61.296),
        [-565.06, -562.3],
        [Some(MASTER), Some(TILED)],
        &[Hung(
            -563.6,
            0.44,
            2.3,
            "hay_master_bath",
            "Bathroom",
            false,
            true,
            true,
        )],
    );
    // The Hays' two bathrooms.
    let well = Storey(27.65, None, 33.05);
    p.wall(
        ABOVE,
        At::Z(-565.3, -565.1),
        [61.25, 66.7],
        [Some(UPPER), Some(BATH)],
        &[Hung(65.2, 0.44, 2.3, "hay_green_bath", "Bathroom", true, true, true)],
    );
    p.wall(
        ABOVE,
        At::X(63.7, 63.85),
        [-565.15, -562.75],
        [Some(TILED), Some(BATH)],
        &[Way(-564.4, 0.46, 2.3)],
    );
    p.wall(
        ABOVE,
        At::X(66.5, 66.7),
        [-565.3, -562.75],
        [Some(BATH), Some(WALNUT_HIGH)],
        &[Win(-563.9, 0.4, [28.9, 30.6])],
    );
    p.wall(
        Storey(27.65, Some(SECOND), 33.05),
        At::Z(-562.8, -562.3),
        [60.65, 66.6],
        [Some(BATH), None],
        &[],
    );
    p.wall(
        well,
        At::Z(-562.8, -562.3),
        [66.5, 72.15],
        [Some(WALNUT_HIGH), None],
        &[],
    );
    // The west side of the middle.
    let annex = Storey(28.6, Some(ANNEX), 33.05);
    p.wall(
        ABOVE,
        At::Z(-567.4, -567.15),
        [61.25, 66.65],
        [Some(BATH), Some(UPPER)],
        &[
            Shut(62.2, 0.45, 2.2),
            Hung(
                65.38,
                0.44,
                2.3,
                "hay_annex",
                "Steps to the nanny's room",
                false,
                false,
                true,
            ),
        ],
    );
    p.wall(
        well,
        At::Z(-567.4, -567.15),
        [66.638, 71.75],
        [Some(NANNY), Some(WALNUT_HIGH)],
        &[],
    );
    p.wall(
        ABOVE,
        At::X(63.0, 63.2),
        [-568.95, -567.35],
        [Some(PLAIN), Some(BATH)],
        &[],
    );
    p.wall(
        ABOVE,
        At::Z(-568.95, -568.75),
        [61.25, 63.15],
        [Some(BATH), Some(PLAIN)],
        &[],
    );
    p.wall(
        annex,
        At::X(64.65, 64.85),
        [-571.85, -569.15],
        [Some(BATH), Some(PLAIN)],
        &[Hung(
            -570.6,
            0.46,
            2.15,
            "hay_bath_landing",
            "Children's bathroom",
            false,
            true,
            true,
        )],
    );
    p.wall(
        Storey(27.65, None, 33.05),
        At::X(64.65, 64.85),
        [-569.25, -567.35],
        [Some(BATH_HIGH), Some(PLAIN)],
        &[],
    );
    p.wall(
        annex,
        At::X(65.95, 66.15),
        [-571.85, -569.15],
        [Some(PLAIN), Some(NANNY)],
        &[Hung(
            -570.6,
            0.46,
            2.15,
            "hay_nanny",
            "The nanny's room",
            true,
            true,
            true,
        )],
    );
    p.wall(
        Storey(27.65, None, 33.05),
        At::X(65.95, 66.15),
        [-569.25, -567.35],
        [Some(PLAIN), Some(NANNY)],
        &[],
    );
    let out = Storey(27.65, Some(ANNEX), 33.05);
    p.wall(
        out,
        At::Z(-572.3, -571.8),
        [60.65, 64.8],
        [None, Some(BATH)],
        &[Win(63.7, 0.5, [30.0, 31.1])],
    );
    p.wall(out, At::Z(-572.3, -571.8), [64.7, 66.1], [None, Some(PLAIN)], &[]);
    p.wall(
        out,
        At::Z(-572.3, -571.8),
        [66.0, 72.15],
        [None, Some(NANNY)],
        &[Win(69.9, 0.42, [29.6, 31.94])],
    );
    p.wall(
        Storey(28.6, Some(ANNEX), 33.05),
        At::X(71.7, 72.2),
        [-572.3, -567.2],
        [Some(NANNY), None],
        &[Win(-569.3, 0.95, [28.98, 29.85])],
    );
}

const BATH_HIGH: Look = Look(BATH.0, BATH.1, None);

fn attic(p: &mut Plan) {
    let vent = |u: f32| Win(u, 0.33, [33.17, 33.83]);
    p.wall(
        TOP,
        At::X(47.5, 48.0),
        [-575.7, -558.4],
        [None, Some(ATTIC)],
        &[-573.7, -570.5, -567.05, -563.6, -560.4].map(vent),
    );
    p.wall(
        TOP,
        At::X(60.2, 60.6),
        [-575.7, -558.4],
        [Some(ATTIC), None],
        &[-574.2, -559.9].map(vent),
    );
    p.wall(
        TOP,
        At::Z(-575.7, -575.2),
        [47.55, 60.55],
        [None, Some(ATTIC)],
        &SIDES.map(vent),
    );
    p.wall(
        TOP,
        At::Z(-558.9, -558.4),
        [47.55, 60.55],
        [Some(ATTIC), None],
        &SIDES.map(vent),
    );
    p.wall(
        TOP,
        At::Z(-569.1, -568.9),
        [47.95, 60.25],
        [Some(ATTIC), Some(ATTIC)],
        &[Hung(49.6, 0.46, 2.0, "hay_attic_1", "Attic room", false, true, true)],
    );
    p.wall(
        TOP,
        At::Z(-565.2, -565.0),
        [47.95, 60.25],
        [Some(ATTIC), Some(ATTIC)],
        &[
            Hung(49.6, 0.46, 2.0, "hay_attic_3", "Attic room", true, true, true),
            Hung(57.6, 0.46, 2.0, "hay_attic_4", "Attic room", true, true, true),
        ],
    );
    p.wall(
        TOP,
        At::X(54.2, 54.4),
        [-575.25, -569.05],
        [Some(ATTIC), Some(ATTIC)],
        &[Hung(-572.4, 0.46, 2.0, "hay_attic_2", "Attic room", true, true, true)],
    );
    p.wall(
        TOP,
        At::X(54.2, 54.4),
        [-565.05, -558.85],
        [Some(ATTIC), Some(ATTIC)],
        &[],
    );
}

/// Rooms as they are lit and floored: their plan, floor and ceiling, what these are of, and the lamp.
struct Room {
    plan: [f32; 4],
    y: [f32; 2],
    mats: [Mat; 2],
    lamp: Lamp,
}

#[derive(Clone, Copy, PartialEq)]
enum Lamp {
    Dark,
    Plain,
    /// A lamp of brass with six white globes, on a rose of plaster.
    Globes,
    Crystal,
}

pub fn doors() -> Vec<crate::city::world::parcel::Door> {
    PLAN.walls.iter().flat_map(|w| w.run.doors()).collect()
}

/// What lies below the ground, which is cut away there.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all: Vec<_> = [MAIN, WEST, MID, EAST, GLAZED, [-575.5, 45.2, -558.6, 47.6]]
        .into_iter()
        .map(|p| (rect(p), GROUND))
        .collect();
    all.extend([[-569.7, 40.4, -564.4, 43.1], [-568.05, 43.0, -566.05, 45.4]].map(|p| (rect(p), CELLAR)));
    all.push((west::BAY3_PLAN.to_vec(), GROUND));
    for (at, way) in [(BAYS[0].0, 1.0), (BAYS[1].0, -1.0)] {
        all.push((round_end(at, way), GROUND));
    }
    all
}

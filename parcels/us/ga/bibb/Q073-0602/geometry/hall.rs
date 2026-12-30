//! The eight-sided hall in the middle of the cross, from the floor to the ceiling of the cupola, with the stair that hangs free
//! round its well.
//!
//! Two photos of 1936 show the stair, the railings round the well, the papered walls, and the ceiling with its large round
//! ornament and the lamp that hangs from it. Which way the stair turns and where the doors are is a guess.

use std::f32::consts::FRAC_PI_8;

use super::*;
use crate::city::world::{
    kit::wound,
    runs::{Fill, Hole, Kind, Leaf, Run, Side},
};

/// The middle of the hall on the middle line of the house, and how far its walls are from there: their faces to the hall, those
/// to the rooms round it, and those of the cupola.
pub const HUB: f32 = 2.7;
const NEAR: f32 = 3.42;
const FAR: f32 = 3.57;
/// The faces towards the back arms, whose rooms start farther out.
const DEEP: f32 = 3.97;
const CUPOLA: f32 = 3.62;
pub const UPPER: f32 = 44.95;

const PAPER: Ink = C(0xc4bfa9);
const PLASTER: Ink = C(0xe9e5da);
const TRIM: Ink = C(0xefece2);

/// A flight round the well: the angles of its foot and its head in degrees, clockwise from the front, its heights, and how many
/// risers it has.
struct Flight {
    from: f32,
    to: f32,
    y: [f32; 2],
    risers: usize,
}

/// A place in the frame of the house, at an angle and so far from the middle.
fn polar(degrees: f32, r: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [r * sin, HUB - r * cos]
}

/// What is solid between the walls: beside the front door, beside the back door and over it, and in the corners of the small rooms.
pub static FILL: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: &[[f32; 2]], foot: f32, top: f32, wall: Ink| Block {
        plan: Cow::Owned(wound(FRAME.outline(plan))),
        foot,
        top,
        wall,
        look: Look::Blank,
    };
    let top = EAVES - 0.1;
    let mut all = Vec::new();
    for w in [-1.0, 1.0] {
        all.push(block(
            &[
                [w * 0.88, -0.9],
                [w * 1.167, -1.187],
                [w * 1.527, -0.827],
                [w * 1.417, -0.72],
                [w * 0.88, -0.72],
            ],
            FOOT,
            top,
            WHITE,
        ));
        all.push(block(
            &[[w * 0.55, 6.12], [w * 1.417, 6.12], [w * 2.2, 6.9], [w * 0.55, 6.9]],
            FOOT,
            top,
            WHITE,
        ));
        all.push(block(
            &[[w * FAR, 4.0], [w * 3.94, 4.37], [w * FAR, 4.74]],
            FLOOR - 0.1,
            47.7,
            rooms::LOBBY,
        ));
    }
    all.push(block(
        &[[-0.55, 6.12], [0.55, 6.12], [0.55, 6.72], [-0.55, 6.72]],
        43.45,
        top,
        WHITE,
    ));
    all
});

fn way(middle: f32, half: f32, y: [f32; 2], fill: Fill) -> Hole {
    Hole {
        at: [middle - half, middle + half],
        y,
        fill,
    }
}

/// A wall over a line that goes from left to right as seen from outside.
fn run(
    a: [f32; 2],
    b: [f32; 2],
    outer: Ink,
    inner: (Ink, Option<f32>),
    thick: [f32; 2],
    [foot, high]: [f32; 2],
    holes: Vec<Hole>,
) -> Run {
    let side = |wall: Ink, trim: Ink, floor: Option<f32>| Side {
        wall,
        trim,
        kind: Kind::Plain,
        floor,
    };
    Run {
        a: at(a[0], a[1]),
        b: at(b[0], b[1]),
        sides: [side(outer, WHITE, None), side(inner.0, TRIM, inner.1)],
        thick,
        foot,
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base: None,
        holes,
    }
}

static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| {
    let mut all = Vec::new();
    let leaf = |id: &'static str, label: &'static str| Leaf {
        id,
        label,
        mat: Mat::Charcoal,
        panes: 0,
        back: true,
        left: true,
        open: false,
    };
    let high = EAVES - 0.1;
    // The front, with the door between narrow lights, and a wide low window over it.
    let front = [[-0.88, -0.9], [0.88, -0.9]];
    let mut low = vec![
        way(
            0.88,
            0.5,
            [FLOOR, 43.42],
            Fill::Door(leaf("raines_front", "Front door")),
        ),
        way(0.88, 0.72, [43.56, 43.95], Fill::Glass(5)),
    ];
    low.extend([-0.68, 0.68].map(|u| way(0.88 + u, 0.1, [41.75, 43.4], Fill::Glass(1))));
    all.push(run(
        front[0],
        front[1],
        WHITE,
        (PAPER, Some(FLOOR)),
        [0.05, 0.13],
        [FOOT, UPPER - 0.02],
        low,
    ));
    all.push(run(
        front[0],
        front[1],
        WHITE,
        (PAPER, Some(UPPER)),
        [0.05, 0.13],
        [UPPER - 0.02, high],
        vec![way(0.88, 0.55, [45.35, 47.1], Fill::Glass(2))],
    ));
    all.push(run(
        [0.56, 6.9],
        [-0.56, 6.9],
        WHITE,
        (PAPER, Some(FLOOR)),
        [0.05, 0.13],
        [FOOT, high],
        vec![way(
            0.56,
            0.5,
            [FLOOR, 43.3],
            Fill::Door(Leaf {
                panes: 1,
                ..leaf("raines_back", "Back door")
            }),
        )],
    ));
    // The other sides: the angle of each, how far out it goes, and the doors in both storeys, in degrees from its middle.
    let doors: [(f32, f32, Option<f32>, Option<f32>); 6] = [
        (45.0, FAR + 0.005, Some(-0.12), Some(0.0)),
        (90.0, FAR, None, Some(0.0)),
        (135.0, DEEP, Some(0.73), None),
        (225.0, DEEP, Some(0.0), Some(0.0)),
        (270.0, FAR, None, None),
        (315.0, FAR + 0.005, Some(0.0), Some(0.725)),
    ];
    for (degrees, out, low, up) in doors {
        let half = if out == FAR {
            FAR * FRAC_PI_8.tan()
        } else {
            NEAR * FRAC_PI_8.tan() + 0.03
        };
        let [m, along] = [Vec2::from(polar(degrees, out)), {
            let (sin, cos) = degrees.to_radians().sin_cos();
            Vec2::new(cos, sin)
        }];
        let ends = [m - along * half, m + along * half].map(|p| p.to_array());
        for (door, y, floor) in [
            (low, [FLOOR - 0.2, UPPER - 0.02], FLOOR),
            (up, [UPPER - 0.02, high], UPPER),
        ] {
            let holes = door
                .map(|d| way(half + d, 0.48, [floor, floor + 2.17], Fill::Open))
                .into_iter()
                .collect();
            all.push(run(
                ends[0],
                ends[1],
                rooms::LOBBY,
                (PAPER, Some(floor)),
                [0.05, out - NEAR - 0.05],
                y,
                holes,
            ));
        }
    }
    // The cupola, with a window in each side.
    let corners = roof::octagon(CUPOLA);
    for i in 0..8 {
        let (a, b) = (corners[i], corners[(i + 1) % 8]);
        let half = Vec2::from(a).distance(Vec2::from(b)) / 2.0;
        all.push(run(
            a,
            b,
            WHITE,
            (PLASTER, None),
            [0.05, CUPOLA - NEAR - 0.05],
            [high, TOP],
            vec![way(half, 0.48, [50.75, 52.35], Fill::Glass(3))],
        ));
    }
    // The bays at the ends of the front arms.
    for (arm, ink) in FRONT.iter().zip([C(0xc9d0bf), C(0xb9c3c6)]) {
        let line = bay(arm);
        for (i, w) in line.windows(2).enumerate() {
            let half = Vec2::from(w[0]).distance(Vec2::from(w[1])) / 2.0;
            let holes = if i == 1 {
                [-0.44, 0.44]
                    .map(|u| way(half + u, 0.32, [41.8, 43.9], Fill::Glass(2)))
                    .to_vec()
            } else {
                vec![way(half, 0.33, [41.8, 43.9], Fill::Glass(2))]
            };
            all.push(run(
                w[0],
                w[1],
                WHITE,
                (ink, Some(FLOOR)),
                [0.05, 0.1],
                [FOOT, LOW - 0.1],
                holes,
            ));
        }
    }
    all
});
/// Where the walls of the cupola end, under its eaves.
const TOP: f32 = 53.6;

pub fn doors() -> Vec<Door> {
    RUNS.iter().flat_map(Run::doors).collect()
}

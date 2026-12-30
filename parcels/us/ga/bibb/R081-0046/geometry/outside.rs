//! The outer walls.

use super::{
    panels::{Hole, Pane, Run, Skin, Way, window},
    *,
};
use crate::city::world::outdoors::shrub;

const DARK: Ink = C(0x2a3036);

/// The bays that stand forward: on the boulevard, and to the pool. Their top storey is a balcony.
const FRONT: [[f32; 2]; 2] = [[2.95, 11.95], [15.55, 20.9]];
const BACK: [[f32; 2]; 2] = [[3.4, 9.3], [12.3, 18.4]];
const SHY: f32 = 0.9;
const SHY_BACK: f32 = 18.5;

/// The front doors and the doors to the pool: from and to along the wall. The heads are over them.
pub const ENTRANCE: [f32; 2] = [8.85, 10.75];
pub const TO_POOL: [f32; 2] = [9.9, 11.8];
pub const HEAD: f32 = FLOORS[0] + 2.2;

fn runs() -> Vec<Run> {
    let mut all = Vec::new();
    let ground = FLOORS[0];
    let shop = |at: [f32; 2], y: [f32; 2], panes| Hole {
        at,
        y,
        pane: Pane::Shop(panes),
    };
    let foot = [FOOT, BASE];
    // The ground floor, of brick.
    all.push(Run {
        way: Way::West,
        face: SHY,
        span: [0.0, LONG],
        y: foot,
        skin: Skin::Brick,
        holes: vec![
            shop([7.75, ENTRANCE[0]], [ground + 0.12, -1.75], 1),
            Hole {
                at: ENTRANCE,
                y: [ground - 0.06, HEAD],
                pane: Pane::Doors,
            },
            shop(ENTRANCE, [HEAD, -1.75], 2),
            shop([ENTRANCE[1], 11.0], [ground + 0.12, -1.75], 1),
            shop([12.6, 14.6], [ground + 0.12, -1.75], 2),
            shop([16.7, 19.3], [ground + 0.12, -1.75], 3),
            shop([21.4, 23.2], [ground + 0.12, -1.75], 2),
        ],
    });
    let pool = |span, face, holes| Run {
        way: Way::East,
        face,
        span,
        y: foot,
        skin: Skin::Brick,
        holes,
    };
    all.push(pool(
        [0.0, 3.4],
        SHY_BACK,
        vec![shop([1.1, 2.6], [ground + 0.6, -1.75], 2)],
    ));
    all.push(pool(
        [3.4, 9.3],
        DEEP,
        vec![
            shop([4.1, 5.7], [ground + 0.6, -1.75], 2),
            shop([7.5, 8.4], [ground + 0.3, -1.75], 1),
        ],
    ));
    all.push(pool(
        [9.3, 12.3],
        SHY_BACK,
        vec![
            Hole {
                at: TO_POOL,
                y: [ground - 0.06, HEAD],
                pane: Pane::Doors,
            },
            shop(TO_POOL, [HEAD, -1.75], 2),
        ],
    ));
    all.push(pool(
        [12.3, LONG],
        DEEP,
        vec![shop([14.9, 16.6], [ground + 0.6, -1.75], 2)],
    ));
    // The storeys above: wooden bays between blue panels.
    for (i, &floor) in FLOORS.iter().enumerate().skip(1) {
        let top = i == 3;
        let y = [
            if i == 1 { BASE } else { floor - 0.35 },
            if top { SOFFIT } else { FLOORS[i + 1] - 0.35 },
        ];
        let (bay, front, back) = if top {
            (Skin::White, SHY, SHY_BACK)
        } else {
            (Skin::Wood, 0.0, DEEP)
        };
        let glass = if top { Pane::Balcony } else { Pane::Pair };
        let half = if top { 0.8 } else { 0.95 };
        let mut run = |way, face, span, skin, holes| {
            all.push(Run {
                way,
                face,
                span,
                y,
                skin,
                holes,
            })
        };
        run(
            Way::West,
            SHY,
            [0.0, FRONT[0][0]],
            Skin::Blue,
            vec![window(1.5, 0.4, floor, Pane::Slim)],
        );
        run(
            Way::West,
            front,
            FRONT[0],
            bay,
            vec![window(5.0, half, floor, glass), window(9.2, half, floor, glass)],
        );
        run(
            Way::West,
            SHY,
            [FRONT[0][1], FRONT[1][0]],
            Skin::Blue,
            vec![window(13.7, 0.4, floor, Pane::Slim)],
        );
        run(Way::West, front, FRONT[1], bay, vec![window(18.3, half, floor, glass)]);
        run(
            Way::West,
            SHY,
            [FRONT[1][1], LONG],
            Skin::Blue,
            vec![window(22.4, 0.8, floor, Pane::Pair)],
        );
        run(
            Way::East,
            SHY_BACK,
            [0.0, BACK[0][0]],
            Skin::Blue,
            vec![window(1.8, 0.8, floor, Pane::Pair)],
        );
        run(Way::East, back, BACK[0], bay, vec![window(6.3, half, floor, glass)]);
        run(
            Way::East,
            SHY_BACK,
            [BACK[0][1], BACK[1][0]],
            Skin::Blue,
            vec![window(10.8, 0.8, floor, Pane::Pair)],
        );
        run(Way::East, back, BACK[1], bay, vec![window(15.3, half, floor, glass)]);
        run(
            Way::East,
            DEEP,
            [BACK[1][1], LONG],
            Skin::Blue,
            vec![
                window(20.0, 0.4, floor, Pane::Slim),
                window(23.1, 0.4, floor, Pane::Slim),
            ],
        );
        // The sides of the bays.
        if !top {
            for [a, b] in FRONT {
                run(Way::North, a, [0.0, SHY], Skin::Wood, vec![]);
                run(Way::South, b, [0.0, SHY], Skin::Wood, vec![]);
            }
            run(Way::North, BACK[0][0], [SHY_BACK, DEEP], Skin::Wood, vec![]);
            run(Way::South, BACK[0][1], [SHY_BACK, DEEP], Skin::Wood, vec![]);
            run(Way::North, BACK[1][0], [SHY_BACK, DEEP], Skin::Wood, vec![]);
        } else {
            run(Way::North, BACK[1][1], [SHY_BACK, DEEP], Skin::Blue, vec![]);
        }
    }
    let ends = |way, face, far, y, skin| Run {
        way,
        face,
        span: [SHY, far],
        y,
        skin,
        holes: vec![],
    };
    all.push(ends(Way::North, 0.0, SHY_BACK, foot, Skin::Brick));
    all.push(ends(Way::South, LONG, DEEP, foot, Skin::Brick));
    all.push(ends(Way::North, 0.0, SHY_BACK, [BASE, SOFFIT], Skin::Wood));
    all.push(ends(Way::South, LONG, DEEP, [BASE, SOFFIT], Skin::Blue));
    for (way, u) in [
        (Way::North, BACK[0][0]),
        (Way::South, BACK[0][1]),
        (Way::North, BACK[1][0]),
    ] {
        all.push(Run {
            way,
            face: u,
            span: [SHY_BACK, DEEP],
            y: foot,
            skin: Skin::Brick,
            holes: vec![],
        });
    }
    all
}

pub fn build(m: &mut Model) {
    panels::build(&SITE, m, &runs(), [SHY, SHY_BACK]);
    // Brick piers under the bays, and what the bays rest on.
    for u in [[3.0, 3.85], [11.05, 11.92], [15.6, 16.3], [20.1, 20.85]] {
        firm(m, Mat::TanBrick, [u[0], 0.0, u[1], SHY - 0.06], [FOOT, BASE - 0.01]);
    }
    // Planters along the pavement.
    for [a, b] in PLANTERS {
        firm(m, Mat::TanBrick, [a, -1.75, b, -0.45], [FOOT, -4.2]);
        show(m, Mat::Mulch, [a + 0.2, -1.55, b - 0.2, -0.65], [-4.2, -4.18]);
    }
    for u in [8.6, 10.95] {
        firm(m, Mat::Charcoal, [u - 0.22, 0.28, u + 0.22, 0.72], [-5.0, -4.2]);
    }
    m.light(SITE.at(9.8, 0.45), -0.75, 40_000.0, 9.0);
    m.light(SITE.at(10.85, 19.0), -1.9, 40_000.0, 9.0);
}

const PLANTERS: [[f32; 2]; 3] = [[4.0, 8.1], [11.5, 15.3], [16.4, 20.6]];

pub fn draw(s: &mut Scene) {
    panels::draw(&SITE, s, &runs(), BASE);
    for (bay, doors, shy, face) in [
        (FRONT[0], &[5.0, 9.2][..], SHY, 0.0),
        (FRONT[1], &[18.3][..], SHY, 0.0),
        (BACK[0], &[6.3][..], SHY_BACK, DEEP),
        (BACK[1], &[15.3][..], SHY_BACK, DEEP),
    ] {
        panels::balcony(&SITE, s, bay, doors, [shy, face], [CEILINGS[2], FLOORS[3]]);
    }
    // Bands of brick along the top of the base.
    for (u, v) in [
        ([0.0, LONG], [SHY - 0.09, SHY - 0.055]),
        ([0.0, 3.35], [SHY_BACK + 0.055, SHY_BACK + 0.09]),
        ([12.25, LONG], [DEEP + 0.055, DEEP + 0.09]),
        ([3.35, 9.35], [DEEP + 0.055, DEEP + 0.09]),
    ] {
        SITE.cuboid(s, C(0xa58a68), u, [BASE - 0.24, BASE - 0.14], v);
    }
    let f = SITE.facing(SHY - 0.05);
    s.letters(
        Mat::PaintGrey,
        "LEASING OFFICE",
        f.p(9.6, -1.05, 0.03),
        f.right,
        f.out,
        0.05,
    );
    // Steel doors that stay shut: the way out of the north stair, and the one by the pool.
    for (f, u) in [(f, 4.3), (SITE.behind(DEEP + 0.05), -22.6)] {
        slab(
            s,
            C(0x8d9196),
            f,
            [u - 0.5, u + 0.5],
            [FLOORS[0], FLOORS[0] + 2.15],
            [0.0, 0.03],
        );
        slab(
            s,
            DARK,
            f,
            [u + 0.36, u + 0.4],
            [FLOORS[0] + 0.95, FLOORS[0] + 1.15],
            [0.03, 0.09],
        );
    }
    // Awnings of steel slats over the doors to the pool.
    for (u, half, v) in [(10.85, 1.4, SHY_BACK), (22.6, 0.9, DEEP)] {
        for i in 0..8 {
            let d = v + 0.1 + 0.15 * i as f32;
            SITE.cuboid(s, M(Mat::Metal), [u - half, u + half], [-1.62, -1.56], [d, d + 0.09]);
        }
        for side in [-half, half] {
            SITE.cuboid(
                s,
                M(Mat::Metal),
                [u + side - 0.03, u + side + 0.03],
                [-1.68, -1.5],
                [v + 0.06, v + 1.3],
            );
        }
        SITE.cuboid(
            s,
            M(Mat::Metal),
            [u - half, u + half],
            [-1.7, -1.48],
            [v + 1.3, v + 1.36],
        );
    }
    for (i, [a, b]) in PLANTERS.into_iter().enumerate() {
        let count = ((b - a) / 0.75) as usize;
        for k in 0..count {
            let u = a + 0.45 + k as f32 * (b - a - 0.9) / (count - 1) as f32;
            let leaf = if (k + i) % 3 == 0 { Mat::Maroon } else { Mat::DarkLeaf };
            shrub_at(s, [u, -1.1], -4.2, 0.55, leaf);
        }
        // Clipped cones of evergreen.
        for u in [a + 0.35, b - 0.35] {
            let at = SITE.at(u, -0.85);
            drum(s, M(Mat::DarkLeaf), at.into(), (-4.15, 0.42), (-2.85, 0.05), 9, 0.2);
        }
    }
    for u in [8.6, 10.95] {
        for k in 0..5 {
            let r = 0.24 - 0.035 * k as f32;
            let y = -4.12 + 0.3 * k as f32;
            drum(
                s,
                M(Mat::DarkLeaf),
                SITE.at(u, 0.5).into(),
                (y, r),
                (y + 0.2, r * 0.8),
                8,
                0.4 * k as f32,
            );
        }
        SITE.cuboid(s, M(Mat::Bark), [u - 0.025, u + 0.025], [-4.2, -2.75], [0.475, 0.525]);
    }
}

fn shrub_at(s: &mut Scene, [u, v]: [f32; 2], y: f32, size: f32, leaf: Mat) {
    let at = SITE.at(u, v);
    let fall = map::ground(at);
    if (y - fall).abs() < 0.12 {
        shrub(s, at, size, leaf);
        return;
    }
    drum(
        s,
        M(leaf),
        at.into(),
        (y, size * 0.42),
        (y + size * 0.55, size * 0.5),
        7,
        u * 2.0,
    );
    drum(
        s,
        M(leaf),
        at.into(),
        (y + size * 0.55, size * 0.5),
        (y + size, size * 0.18),
        7,
        u * 2.0,
    );
}

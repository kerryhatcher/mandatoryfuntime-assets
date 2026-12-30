//! The brick, the windows, the white trim and the awnings.

use super::*;

const DARK_GLASS: Ink = C(0x2c3238);
const LEADS: Ink = C(0x9aa0a0);
const COPPER: Ink = C(0x4e352b);
const CREAM: Ink = C(0xd9d0b8);
/// The large windows of the sides: from the sill to the point, half their width and the rise of their head.
pub const LARGE: ([f32; 2], f32, f32) = ([37.0, 41.9], 1.75, 2.7);
/// The small windows of the sides: where they are, from the sill to the top, and half their width.
pub const SMALL: ([f32; 2], f32) = ([36.95, 39.25], 0.55);
pub const WEST_WINDOWS: [f32; 3] = [5.9, 20.9, 23.5];
pub const EAST_WINDOWS: [f32; 4] = [5.9, 20.9, 23.5, 26.2];
/// Piers against the walls: on the front, on Orange Street, and between the small windows. Each stands out this far.
const FRONT_PIERS: [f32; 4] = [2.65, 6.2, 11.0, 14.55];
const PROUD: f32 = 0.34;
const HALF: f32 = 0.4;
/// Where the white line round the blocks is.
const BELT: f32 = 42.25;
/// The covers over the windows of the basement on Orange Street: from and to along the wall, the wall, and how far they stand out.
const COVERS: [([f32; 2], f32, f32); 3] = [
    ([11.6, 15.4], CROSS[0], 0.85),
    ([20.2, 21.6], NAVE[0], 0.8),
    ([5.15, 6.65], NAVE[0], 0.8),
];
/// The small window nearest to the street has another pattern than the rest.
pub const FIRST: f32 = 5.9;

/// The glass of a small window.
#[derive(Clone, Copy, PartialEq)]
enum Glass {
    Clear,
    Wreath,
    Medallions,
}
/// The hatch to the basement at the right of the front.
const HATCH: [f32; 4] = [11.7, -0.95, 13.9, 0.0];

/// The piers on Orange Street: the wall, and the place along it.
fn side_piers() -> [(f32, f32); 4] {
    [(SW[0], 0.42), (SW[0], 3.3), (NW[0], 25.52), (NW[0], 29.18)]
}

pub fn build(m: &mut Model) {
    let half = THICK / 2.0;
    let mut wall = |a: [f32; 2], b: [f32; 2], [low, high]: [f32; 2], openings: &[[f32; 4]]| {
        m.wall(
            Mat::RedBrick,
            SITE.at(a[0], a[1]),
            SITE.at(b[0], b[1]),
            THICK,
            low,
            high,
            openings,
        )
    };
    // Along a wall that starts at `from`: the middle of an opening, half its width, its floor and its height.
    let way = |at: f32, half: f32, floor: f32, tall: f32| [at - half, at + half, floor - 0.06, floor + tall];
    let whole = |top: f32| [FOOT, top];
    let [n0, n1, n2, n3] = NAVE;
    let [c0, c1, c2, c3] = CROSS;
    // The long walls, which go on below the floor at the crossing.
    for (u, ends) in [(n0 + half, NW[1]), (n2 - half, n3)] {
        wall([u, n1 + THICK], [u, c1], whole(41.3), &[]);
        wall([u, c3], [u, ends], whole(41.3), &[]);
        wall([u, c1], [u, c3], whole(FLOOR - 0.3), &[]);
    }
    wall([n0 + half, NW[1]], [n0 + half, n3 - THICK], whole(LOW - 0.15), &[]);
    // The side gables and the short walls beside them.
    wall([c0 + half, c1], [c0 + half, c3], whole(WALLS), &[]);
    wall([c2 - half, c1], [c2 - half, c3], whole(WALLS), &[]);
    for v in [c1 + half, c3 - half] {
        wall([c0 + THICK, v], [n0 + THICK, v], whole(41.3), &[]);
        wall([n2 - THICK, v], [c2 - THICK, v], whole(41.3), &[]);
    }
    // The wall behind the porch, with the ways to the sanctuary, the stairs below and the restrooms; and the back.
    let v = n1 + half;
    wall(
        [n0, v],
        [n2, v],
        whole(WALLS),
        &[
            way(MIDDLE - n0, 0.85, FLOOR, 2.4),
            way(inside::DOWN - n0, 0.5, BASE, 2.1),
            way(inside::RESTROOMS[0] - n0, 0.46, FLOOR, 2.1),
            way(inside::RESTROOMS[1] - n0, 0.46, FLOOR, 2.1),
        ],
    );
    wall([n0, n3 - half], [n2, n3 - half], whole(WALLS), &[]);
    // The porch.
    let [p0, p1, p2, _] = PORTAL;
    wall(
        [p0, p1 + half],
        [p2, p1 + half],
        whole(41.0),
        &[way(MIDDLE - p0, DOORWAY[0], FLOOR, DOORWAY[1])],
    );
    // The blocks beside it.
    for (block, inner) in [(SW, SW[2] - half), (SE, SE[0] + half)] {
        let [u0, v0, u1, _] = block;
        wall([u0, v0 + half], [u1, v0 + half], whole(TOWER), &[]);
        wall([u0, v], [u1, v], [WALLS, TOWER], &[]);
        for u in [u0 + half, u1 - half] {
            let opening = [way(inside::FLIGHT - v0 - THICK, 0.52, FLOOR - 0.4, 2.5)];
            wall(
                [u, v0 + THICK],
                [u, n1],
                whole(TOWER),
                if u == inner && u < MIDDLE { &opening } else { &[] },
            );
        }
    }
    // The tower with the lift.
    let [u0, v0, u1, v1] = NW;
    wall(
        [u0 + half, v0],
        [u0 + half, v1],
        whole(TOWER),
        &[way(SIDE_DOOR - v0, 0.55, LOW, 2.15)],
    );
    wall(
        [u0 + THICK, v0 + half],
        [u1, v0 + half],
        [LOW - 0.15, TOWER],
        &[way(inside::UP - u0 - THICK, 0.55, FLOOR, 2.1)],
    );
    wall([u0 + THICK, v0 + half], [n0, v0 + half], whole(LOW - 0.15), &[]);
    wall(
        [u1 - half, v0 + THICK],
        [u1 - half, v1 - THICK],
        [LOW - 0.15, TOWER],
        &[],
    );
    wall([u0 + THICK, v1 - half], [n0, v1 - half], whole(WALLS), &[]);
    wall([u0 + THICK, v1 - half], [u1, v1 - half], [WALLS, TOWER], &[]);
    // The piers.
    for u in FRONT_PIERS {
        m.solid(
            Mat::RedBrick,
            SITE.plan([u - HALF, -PROUD, u + HALF, 0.0]),
            FOOT,
            BELT - 0.1,
        );
    }
    for (u, v) in side_piers() {
        m.solid(
            Mat::RedBrick,
            SITE.plan([u - PROUD, v - HALF, u, v + HALF]),
            FOOT,
            BELT - 0.1,
        );
    }
    for (u, out) in [(n0, -1.0), (n2, 1.0f32)] {
        let side = |deep: f32| if out < 0.0 { [u - deep, u] } else { [u, u + deep] };
        let [a, b] = side(0.45);
        m.solid(Mat::RedBrick, SITE.plan([a, 22.2 - 0.27, b, 22.2 + 0.27]), FOOT, 39.0);
    }
    // The step at the door of Orange Street.
    m.floor(
        SITE.plan([u0 - 0.5, SIDE_DOOR - 0.8, u0 + THICK - 0.04, SIDE_DOOR + 0.8]),
        LOW,
        0.4,
        Mat::Concrete,
        Mat::Concrete,
    );
}

/// The outline of an opening with an arched head, from its sill up.
fn outline(u: f32, half: f32, [sill, top]: [f32; 2], rise: f32) -> Vec<[f32; 2]> {
    let mut line = arch(u, half, top - rise, rise, 8);
    line.extend([[u + half, sill], [u - half, sill]]);
    line
}

/// A window with a white frame and an arched head, on a sloping white sill under a hood of brick.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [sill, top]: [f32; 2], rise: f32, kind: Glass) {
    let edge = 0.08;
    let spring = top - rise;
    poly(s, DARK_GLASS, f, &outline(u, half, [sill, top], rise), 0.012);
    let inner = |less: f32| arch(u, half - less, spring, rise - less, 8);
    band(s, WHITE, f, &inner(edge), &inner(0.0), [0.0, 0.06]);
    for side in [-1.0, 1.0] {
        let at = u + side * (half - edge / 2.0);
        slab(
            s,
            WHITE,
            f,
            [at - edge / 2.0, at + edge / 2.0],
            [sill, spring],
            [0.0, 0.06],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.1, u + half + 0.1],
        [sill - 0.24, sill],
        [0.0, 0.075],
    );
    band(
        s,
        RAISED,
        f,
        &arch(u, half + 0.05, spring, rise + 0.05, 8),
        &arch(u, half + 0.26, spring, rise + 0.26, 8),
        [0.0, 0.05],
    );
    let glass = half - edge;
    if kind == Glass::Medallions {
        medallions(s, f, u, glass, [sill, spring + rise * 0.7], 0.018);
    } else if kind == Glass::Wreath {
        // A pale field in a dark border, with a wreath above and a pattern below.
        panel(
            s,
            C(0x8c8a66),
            f,
            [u - glass * 0.62, u + glass * 0.62],
            [sill + 0.42, spring + rise * 0.3],
            0.018,
        );
        disc(s, C(0x3f6a58), f, [u, spring - 0.05], glass * 0.5, 0.024);
        disc(s, C(0xb39a5c), f, [u, spring - 0.05], glass * 0.26, 0.029);
        ring(s, LEADS, f, [u, sill + 0.8], glass * 0.3, glass * 0.34, [0.018, 0.03]);
        slab(
            s,
            WHITE,
            f,
            [u - glass, u + glass],
            [sill + 0.3, sill + 0.35],
            [0.012, 0.045],
        );
    } else {
        let count = ((spring - sill) / 0.3).round() as usize;
        for i in 1..=count {
            let y = sill + (spring - sill) * i as f32 / count as f32;
            slab(s, WHITE, f, [u - glass, u + glass], [y - 0.01, y + 0.01], [0.012, 0.03]);
        }
        for at in [-glass / 3.0, glass / 3.0] {
            slab(
                s,
                WHITE,
                f,
                [u + at - 0.01, u + at + 0.01],
                [sill, spring + rise * 0.6],
                [0.012, 0.032],
            );
        }
    }
}

/// Dark glass in leads, with two pairs of blue and mauve medallions and a band of four at the foot.
pub fn medallions(s: &mut Scene, f: Face, u: f32, half: f32, [sill, top]: [f32; 2], d: f32) {
    let (blue, mauve) = (C(0x5d6f93), C(0x8b7f9c));
    let tall = top - sill;
    for i in 1..6 {
        let at = u - half + half * i as f32 / 3.0;
        slab(
            s,
            LEADS,
            f,
            [at - 0.005, at + 0.005],
            [sill, sill + tall * 0.8],
            [d - 0.006, d],
        );
    }
    for i in 1..9 {
        let y = sill + tall * 0.85 * i as f32 / 9.0;
        slab(
            s,
            LEADS,
            f,
            [u - half, u + half],
            [y - 0.005, y + 0.005],
            [d - 0.006, d + 0.002],
        );
    }
    for (side, y) in [(-0.45, 0.42), (0.45, 0.42), (-0.4, 0.78), (0.4, 0.78)] {
        let at = [u + side * half, sill + tall * y];
        disc(s, mauve, f, at, half * 0.24, d + 0.006);
        disc(s, blue, f, at, half * 0.15, d + 0.011);
    }
    panel(
        s,
        C(0x3b3f5c),
        f,
        [u - half, u + half],
        [sill + 0.03, sill + 0.03 + half * 0.5],
        d + 0.006,
    );
    for i in 0..4 {
        disc(
            s,
            mauve,
            f,
            [u + half * (i as f32 * 0.5 - 0.75), sill + 0.03 + half * 0.25],
            half * 0.2,
            d + 0.011,
        );
    }
}

/// The large window: three lights below, with two rows of small tracery and a blue pattern, and six narrow ones in its head.
pub fn large(s: &mut Scene, f: Face, u: f32, inside: bool) {
    let ([sill, top], half, rise) = LARGE;
    let (glass, frame, blue) = if inside {
        (C(0xc3c9bd), C(0x4b3220), C(0x5f8fb8))
    } else {
        (DARK_GLASS, WHITE, C(0x40688c))
    };
    let spring = top - rise;
    poly(s, glass, f, &outline(u, half, [sill, top], rise), 0.012);
    band(
        s,
        frame,
        f,
        &arch(u, half - 0.12, spring, rise - 0.12, 8),
        &arch(u, half + 0.03, spring, rise + 0.03, 8),
        [0.0, 0.09],
    );
    for side in [-1.0, 1.0] {
        let at = u + side * (half - 0.045);
        slab(s, frame, f, [at - 0.075, at + 0.075], [sill, spring], [0.0, 0.09]);
    }
    slab(
        s,
        frame,
        f,
        [u - half - 0.15, u + half + 0.15],
        [sill - 0.26, sill],
        [0.0, 0.075],
    );
    if !inside {
        for out in [0.06, 0.3] {
            band(
                s,
                RAISED,
                f,
                &arch(u, half + out, spring, rise + out, 8),
                &arch(u, half + out + 0.2, spring, rise + out + 0.2, 8),
                [0.0, 0.03 + out * 0.12],
            );
        }
    }
    let third = (half * 2.0 - 0.12) / 3.0;
    let reach = |x: f32| spring + (rise - 0.1) * (1.0 - (x.abs() / (half - 0.1)).powf(1.7)).max(0.0);
    for side in [-1.0, 1.0] {
        let x = side * third / 2.0;
        slab(
            s,
            frame,
            f,
            [u + x - 0.055, u + x + 0.055],
            [sill, reach(x)],
            [0.012, 0.08],
        );
        let x = side * third;
        slab(
            s,
            frame,
            f,
            [u + x - 0.03, u + x + 0.03],
            [spring + 0.36, reach(x)],
            [0.012, 0.06],
        );
    }
    slab(
        s,
        frame,
        f,
        [u - 0.03, u + 0.03],
        [spring + 0.36, reach(0.0)],
        [0.012, 0.06],
    );
    for i in [-1.0, 0.0, 1.0] {
        let at = u + i * third;
        band(
            s,
            frame,
            f,
            &arch(at, third / 2.0 - 0.07, spring - 0.05, 0.36, 6),
            &arch(at, third / 2.0 + 0.01, spring - 0.05, 0.44, 6),
            [0.012, 0.07],
        );
        let low = [sill + 0.08, sill + 0.98];
        panel(s, blue, f, [at - third / 2.0 + 0.1, at + third / 2.0 - 0.1], low, 0.016);
        for (du, dy) in [(-0.21, 0.24), (0.21, 0.24), (-0.21, 0.66), (0.21, 0.66)] {
            ring(s, LEADS, f, [at + du, sill + 0.08 + dy], 0.13, 0.16, [0.016, 0.026]);
            disc(s, C(0x9db6b4), f, [at + du, sill + 0.08 + dy], 0.08, 0.022);
        }
        slab(
            s,
            frame,
            f,
            [at - third / 2.0, at + third / 2.0],
            [low[1], low[1] + 0.05],
            [0.012, 0.05],
        );
        poly(
            s,
            C(0x6d8f86),
            f,
            &[
                [at, spring - 0.75],
                [at + 0.13, spring - 0.45],
                [at, spring - 0.12],
                [at - 0.13, spring - 0.45],
            ],
            0.02,
        );
    }
}

/// A gable: brick over a wall, with a white coping on its slopes.
fn gable(s: &mut Scene, f: Face, middle: f32) {
    let (top, half) = (RIDGE + 0.45, (RIDGE + 0.45 - WALLS) / PITCH);
    prism(
        s,
        BRICK,
        f,
        &[[middle - half, WALLS], [middle + half, WALLS], [middle, top]],
        [-THICK, 0.0],
    );
    for side in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [middle + side * (half + 0.12), WALLS],
            [middle, top + 0.12],
            0.24,
            [-THICK - 0.06, 0.1],
        );
    }
}

/// The white cap and the thinner upper part of a pier.
fn pier(s: &mut Scene, f: Face, u: f32) {
    prism(
        s,
        WHITE,
        f,
        &[
            [u - HALF - 0.05, BELT + 0.1],
            [u + HALF + 0.05, BELT + 0.1],
            [u, BELT + 0.72],
        ],
        [0.0, PROUD + 0.03],
    );
    slab(
        s,
        WHITE,
        f,
        [u - HALF - 0.06, u + HALF + 0.06],
        [BELT - 0.1, BELT + 0.1],
        [0.0, PROUD + 0.07],
    );
    slab(
        s,
        BRICK,
        f,
        [u - HALF, u + HALF],
        [BELT + 0.1, TOWER - 0.5],
        [0.0, 0.15],
    );
    slab(
        s,
        WHITE,
        f,
        [u - HALF - 0.05, u + HALF + 0.05],
        [TOWER - 0.5, TOWER - 0.28],
        [0.0, 0.22],
    );
}

pub fn draw(s: &mut Scene) {
    vault::draw(s);
    gable(s, SITE.facing(NAVE[1]), MIDDLE);
    gable(s, SITE.behind(NAVE[3]), -MIDDLE);
    gable(s, SITE.left(CROSS[0]), -CENTRE);
    gable(s, SITE.right(CROSS[2]), CENTRE);
    front(s);
    blocks(s);
    sides(s);
    tower(s);
    SITE.chimney(s, BRICK, [8.3, 29.35], [0.6, 0.3], [46.6, 48.7]);
}

fn front(s: &mut Scene) {
    // The gable behind the porch: a row of seven blind arches over small bricks, and the half-round window.
    let f = SITE.facing(NAVE[1]);
    for i in -3i32..=3 {
        let u = MIDDLE + i as f32 * 0.486;
        let top = [46.7, 46.2, 45.6, 45.05][i.unsigned_abs() as usize];
        poly(s, C(0x5e2b20), f, &outline(u, 0.13, [44.5, top], 0.16), 0.008);
        band(
            s,
            RAISED,
            f,
            &arch(u, 0.13, top - 0.16, 0.16, 6),
            &arch(u, 0.2, top - 0.16, 0.23, 6),
            [0.0, 0.05],
        );
    }
    for i in 0..12 {
        let u = MIDDLE - 1.7 + i as f32 * 3.4 / 11.0;
        slab(s, RAISED, f, [u - 0.06, u + 0.06], [44.05, 44.2], [0.0, 0.06]);
    }
    slab(s, RAISED, f, [MIDDLE - 1.84, MIDDLE + 1.84], [44.2, 44.28], [0.0, 0.08]);
    let half = |r: f32| circle(MIDDLE, 42.35, r, 0.0, std::f32::consts::PI, 16);
    poly(s, C(0x8fa3ab), f, &half(1.2), 0.012);
    band(s, WHITE, f, &half(1.08), &half(1.23), [0.0, 0.08]);
    band(s, RAISED, f, &half(1.27), &half(1.55), [0.0, 0.06]);
    slab(s, WHITE, f, [MIDDLE - 1.23, MIDDLE + 1.23], [42.27, 42.37], [0.0, 0.1]);
    for i in 0..5 {
        let a = (i as f32 + 0.5) / 5.0 * std::f32::consts::PI;
        ring(
            s,
            WHITE,
            f,
            [MIDDLE + 0.79 * a.cos(), 42.35 + 0.79 * a.sin()],
            0.19,
            0.24,
            [0.012, 0.05],
        );
    }
    band(s, WHITE, f, &half(0.42), &half(0.48), [0.012, 0.05]);
    // The front of the porch: its small white gable between stairs of white stone, a cross and a lantern.
    let f = SITE.facing(PORTAL[1]);
    prism(
        s,
        BRICK,
        f,
        &[[MIDDLE - 1.2, 41.0], [MIDDLE + 1.2, 41.0], [MIDDLE, 42.45]],
        [-THICK, 0.0],
    );
    for side in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [MIDDLE + side * 1.3, 41.02],
            [MIDDLE, 42.6],
            0.26,
            [-THICK - 0.05, 0.12],
        );
        for (from, to, y) in [(1.2, 1.5, 41.0), (1.5, 1.85, 41.25)] {
            let across = [MIDDLE + side * from, MIDDLE + side * to];
            let across = [across[0].min(across[1]), across[0].max(across[1])];
            if y > 41.0 {
                slab(s, BRICK, f, across, [41.0, y], [-THICK, 0.0]);
            }
            slab(s, WHITE, f, across, [y, y + 0.17], [-THICK - 0.03, 0.08]);
        }
        crate::city::world::facade::wall_lantern(s, f, MIDDLE + side * 1.72, 38.75);
    }
    let out = SITE.turned(-Vec2::Y);
    cross(s, IRON, f.p(MIDDLE, 40.75, 0.12), out, 0.62);
    slab(s, IRON, f, [MIDDLE - 0.02, MIDDLE + 0.02], [40.72, 40.78], [0.0, 0.14]);
    let p = f.p(MIDDLE, 0.0, 0.2);
    lathe(
        s,
        C(0x6f4a2a),
        [p.x, p.z],
        &[(40.3, 0.05), (40.36, 0.1), (40.62, 0.13), (40.72, 0.03)],
        6,
        0.0,
    );
    // The flat roof of the porch with its hatch.
    SITE.level(
        s,
        C(0x77736b),
        &[[PORTAL[0], 0.5], [PORTAL[2], 0.5], [PORTAL[2], 3.4], [PORTAL[0], 3.4]],
        40.6,
        true,
    );
    SITE.cuboid(s, C(0x5b5953), [MIDDLE - 0.6, MIDDLE + 0.6], [40.6, 40.85], [1.3, 2.5]);
    // White boards and thin columns beside the doors, a plaque and a pipe.
    for side in [-1.0, 1.0] {
        let at = MIDDLE + side * (DOORWAY[0] + 0.09);
        slab(
            s,
            WHITE,
            f,
            [at - 0.09, at + 0.09],
            [FLOOR, FLOOR + DOORWAY[1]],
            [0.0, 0.05],
        );
        let p = f.p(MIDDLE + side * (DOORWAY[0] + 0.24), 0.0, 0.08);
        lathe(
            s,
            WHITE,
            [p.x, p.z],
            &[
                (FLOOR, 0.08),
                (FLOOR + 0.08, 0.055),
                (FLOOR + 1.95, 0.045),
                (FLOOR + 2.1, 0.08),
            ],
            8,
            0.0,
        );
    }
    slab(
        s,
        C(0x5c4a2c),
        f,
        [MIDDLE + 1.5, MIDDLE + 1.84],
        [37.25, 37.55],
        [0.0, 0.03],
    );
    slab(
        s,
        C(0xb06a44),
        f,
        [MIDDLE - 1.8, MIDDLE - 1.7],
        [34.9, 40.4],
        [0.0, 0.1],
    );
    slab(
        s,
        C(0xb06a44),
        f,
        [MIDDLE - 1.85, MIDDLE - 1.62],
        [40.1, 40.45],
        [0.0, 0.2],
    );
    // The black awning: a pointed arch, closed in front, on two thin posts.
    let (near, far) = (-1.45, PORTAL[1] - 0.01);
    let line = arch(MIDDLE, 1.65, 38.12, 2.4, 10);
    for w in line.windows(2) {
        let corners = [
            SITE.p3(w[0][0], w[0][1], near),
            SITE.p3(w[1][0], w[1][1], near),
            SITE.p3(w[1][0], w[1][1], far),
            SITE.p3(w[0][0], w[0][1], far),
        ];
        sheet3(
            s,
            C(0x17181a),
            &corners,
            SITE.p3(MIDDLE, 38.2, -0.6) + (corners[0] + corners[1] - SITE.p3(MIDDLE, 38.2, near) * 2.0) * 200.0,
        );
        let below = corners.map(|c| c - Vec3::Y * 0.02);
        sheet3(s, C(0x101113), &below, SITE.p3(MIDDLE, 38.2, -0.6));
    }
    let f = SITE.facing(near);
    prism(s, C(0x17181a), f, &line, [-0.02, 0.0]);
    slab(
        s,
        C(0x17181a),
        f,
        [MIDDLE - 1.65, MIDDLE + 1.65],
        [37.95, 38.14],
        [-0.02, 0.004],
    );
    s.letters(Mat::Trim, "1085", f.p(MIDDLE, 38.4, 0.012), f.right, f.out, 0.024);
    for side in [-1.0, 1.0] {
        SITE.cuboid(
            s,
            IRON,
            [MIDDLE + side * 1.6 - 0.02, MIDDLE + side * 1.6 + 0.02],
            [35.9, 38.1],
            [near + 0.02, near + 0.06],
        );
    }
}

fn blocks(s: &mut Scene) {
    let f = SITE.facing(0.0);
    for block in [SW, SE] {
        let [u0, v0, u1, v1] = block;
        let line = [[u0, v1], [u0, v0], [u1, v0], [u1, v1]];
        SITE.run(s, WHITE, &line, [0.0, 0.09], [BELT - 0.08, BELT + 0.08]);
        SITE.run(s, WHITE, &line, [-0.42, 0.1], [TOWER - 0.02, TOWER + 0.12]);
        SITE.run(s, WHITE, &line, [-0.42, 0.18], [TOWER + 0.12, TOWER + 0.26]);
        SITE.level(
            s,
            C(0x6a6b67),
            &[
                [u0 + 0.3, v0 + 0.3],
                [u1 - 0.3, v0 + 0.3],
                [u1 - 0.3, v1],
                [u0 + 0.3, v1],
            ],
            TOWER + 0.05,
            true,
        );
        let middle = (u0 + u1) / 2.0 - 0.15 * (MIDDLE - u0).signum();
        window(s, f, middle, 0.5, [36.95, 39.45], 0.42, Glass::Wreath);
        for at in [-0.62, 0.62] {
            window(s, f, middle + at, 0.37, [42.6, 45.1], 0.7, Glass::Clear);
        }
        // A sunk panel between them.
        slab(
            s,
            RAISED,
            f,
            [middle - 1.05, middle + 1.05],
            [41.55, 41.63],
            [0.0, 0.04],
        );
        slab(s, RAISED, f, [middle - 1.05, middle + 1.05], [40.4, 40.48], [0.0, 0.04]);
        for side in [-1.0, 1.0] {
            slab(
                s,
                RAISED,
                f,
                [middle + side * 1.05 - 0.04, middle + side * 1.05 + 0.04],
                [40.4, 41.63],
                [0.0, 0.039],
            );
        }
    }
    for u in FRONT_PIERS {
        pier(s, f, u);
    }
    // The western block on Orange Street: a round window with a star of six points, a white stone below it, and a sunk
    // panel at the foot.
    let f = SITE.left(SW[0]);
    let at = [-1.9, 38.5];
    disc(s, DARK_GLASS, f, at, 0.42, 0.012);
    ring(s, WHITE, f, at, 0.4, 0.5, [0.0, 0.07]);
    ring(s, RAISED, f, at, 0.54, 0.76, [0.0, 0.05]);
    for turn in [0.0, 1.0] {
        let corner = |i: usize| {
            let a = std::f32::consts::PI * (0.5 + turn + i as f32 * 2.0 / 3.0);
            [at[0] + 0.39 * a.cos(), at[1] + 0.39 * a.sin()]
        };
        for i in 0..3 {
            bar(
                s,
                WHITE,
                f,
                corner(i),
                corner((i + 1) % 3),
                0.035,
                [0.012, 0.04 + turn * 0.004],
            );
        }
    }
    slab(s, C(0xdedbd0), f, [-2.25, -1.55], [36.72, 37.3], [0.0, 0.03]);
    slab(s, C(0x5d231b), f, [-2.35, -1.45], [35.42, 35.86], [0.0, 0.01]);
    for at in [-1.3, -2.5] {
        window(s, f, at, 0.37, [42.6, 45.1], 0.7, Glass::Clear);
    }
    // The wooden hatch at the right of the steps.
    let [u0, v0, u1, v1] = HATCH;
    slope_box(s, C(0x8a7a63), [u0, v0, u1, v1], [34.95, 35.35]);
}

/// A low box with a sloping lid, higher at the wall `v1`.
fn slope_box(s: &mut Scene, lid: Ink, [u0, v0, u1, v1]: [f32; 4], [low, high]: [f32; 2]) {
    let stone = C(0x8d8a80);
    SITE.cuboid(s, stone, [u0, u1], [34.2, low - 0.01], [v0, v1]);
    SITE.slope(
        s,
        [lid, lid],
        &[[u0, low, v0], [u1, low, v0], [u1, high, v1], [u0, high, v1]],
    );
    for (u, f) in [(u0, SITE.left(u0)), (u1, SITE.right(u1))] {
        let at = |v: f32| if u == u0 { -v } else { v };
        poly(
            s,
            stone,
            f,
            &[[at(v0), low - 0.02], [at(v1), low - 0.02], [at(v1), high]],
            0.0,
        );
    }
}

fn sides(s: &mut Scene) {
    let (west, east) = (SITE.left(CROSS[0]), SITE.right(CROSS[2]));
    large(s, west, -CENTRE, false);
    large(s, east, CENTRE, false);
    let (sizes, half) = SMALL;
    for (f, places) in [
        (SITE.left(NAVE[0]), WEST_WINDOWS.map(|v| -v).to_vec()),
        (SITE.right(NAVE[2]), EAST_WINDOWS.to_vec()),
    ] {
        for at in places {
            window(
                s,
                f,
                at,
                half,
                sizes,
                0.45,
                if at.abs() == FIRST {
                    Glass::Medallions
                } else {
                    Glass::Wreath
                },
            );
        }
        let way = if f.out.dot(SITE.turned(Vec2::X)) < 0.0 {
            -1.0
        } else {
            1.0
        };
        let at = way * 22.2;
        prism(
            s,
            WHITE,
            f,
            &[
                [at - 0.31, 39.0],
                [at + 0.31, 39.0],
                [at + 0.31, 39.1],
                [at - 0.31, 39.1],
            ],
            [0.0, 0.5],
        );
        let slope = [
            f.p(at - 0.31, 39.1, 0.5),
            f.p(at + 0.31, 39.1, 0.5),
            f.p(at + 0.31, 39.42, 0.0),
            f.p(at - 0.31, 39.42, 0.0),
        ];
        sheet3(s, WHITE, &slope, slope[0] + Vec3::Y * 900.0);
        // White battlements over the brick.
        for [from, to] in [
            [NAVE[1] + 0.5, CROSS[1]],
            [CROSS[3], if way < 0.0 { NW[1] } else { NAVE[3] }],
        ] {
            let count = ((to - from) / 0.72) as usize;
            for i in 0..count {
                let v = from + (to - from) * (i as f32 + 0.5) / count as f32;
                slab(
                    s,
                    BRICK,
                    f,
                    [way * v - 0.19, way * v + 0.19],
                    [41.3, 41.62],
                    [-THICK, 0.0],
                );
                slab(
                    s,
                    WHITE,
                    f,
                    [way * v - 0.24, way * v + 0.24],
                    [41.62, 41.76],
                    [-THICK - 0.05, 0.08],
                );
            }
            let across = [(way * from).min(way * to), (way * from).max(way * to)];
            slab(s, WHITE, f, across, [41.24, 41.34], [-THICK - 0.03, 0.06]);
        }
        // A pipe with its box.
        let at = way * (CROSS[3] + 0.28);
        slab(s, COPPER, f, [at - 0.055, at + 0.055], [35.0, 40.7], [0.02, 0.13]);
        slab(s, COPPER, f, [at - 0.17, at + 0.17], [40.7, 41.1], [0.0, 0.26]);
    }
    // White pinnacles at the corners of the side gables.
    for u in [CROSS[0] + 0.3, CROSS[2] - 0.3] {
        for v in [CROSS[1] + 0.3, CROSS[3] - 0.3] {
            SITE.cuboid(s, BRICK, [u - 0.34, u + 0.34], [40.0, 42.0], [v - 0.34, v + 0.34]);
            SITE.cuboid(s, WHITE, [u - 0.42, u + 0.42], [42.0, 42.18], [v - 0.42, v + 0.42]);
            let p = SITE.at(u, v);
            lathe(
                s,
                WHITE,
                [p.x, p.y],
                &[
                    (42.18, 0.42),
                    (42.6, 0.36),
                    (44.1, 0.09),
                    (44.15, 0.17),
                    (44.3, 0.17),
                    (44.38, 0.07),
                    (44.5, 0.16),
                    (44.65, 0.02),
                ],
                4,
                std::f32::consts::FRAC_PI_4,
            );
        }
    }
    for ([a, b], u, deep) in COVERS {
        cover(s, [a, b], u, deep);
    }
}

/// A sloping cover of clouded glass in a grey frame, over the windows of the basement.
fn cover(s: &mut Scene, [a, b]: [f32; 2], u: f32, deep: f32) {
    let (low, high) = (35.3, 35.72);
    let grey = C(0x77756c);
    SITE.cuboid(s, grey, [u - deep, u], [34.3, low - 0.01], [a, b]);
    let glass = C(0xa9aa9b);
    SITE.slope(
        s,
        [glass, glass],
        &[[u - deep, low, a], [u - deep, low, b], [u, high, b], [u, high, a]],
    );
    let count = ((b - a) / 0.75).round() as usize;
    for i in 0..=count {
        let v = a + 0.025 + (b - a - 0.05) * i as f32 / count as f32;
        bar(
            s,
            grey,
            SITE.facing(v),
            [u - deep, low + 0.02],
            [u, high + 0.02],
            0.05,
            [-0.025, 0.025],
        );
    }
    for (v, f) in [(a, SITE.facing(a)), (b, SITE.behind(b))] {
        let at = |u: f32| if v == a { u } else { -u };
        poly(
            s,
            grey,
            f,
            &[[at(u - deep), low - 0.02], [at(u), low - 0.02], [at(u), high]],
            0.0,
        );
    }
}

fn tower(s: &mut Scene) {
    let [u0, v0, u1, v1] = NW;
    let line = [[u1, v1], [u0, v1], [u0, v0], [NAVE[0], v0]];
    SITE.run(s, WHITE, &line, [0.0, 0.09], [BELT - 0.08, BELT + 0.08]);
    let line = [[u1, v0], [u1, v1], [u0, v1], [u0, v0], [u1, v0]];
    SITE.run(s, WHITE, &line, [-0.3, 0.2], [TOWER - 0.02, TOWER + 0.14]);
    SITE.hip(
        s,
        SHINGLE,
        [u0 - 0.2, v0 - 0.2, u1 + 0.2, v1 + 0.2],
        [3.7, 27.1, 4.1, 27.6],
        [TOWER + 0.15, TOWER + 0.75],
    );
    let f = SITE.left(u0);
    for (_, v) in &side_piers()[2..] {
        pier(s, f, -v);
    }
    for (_, v) in &side_piers()[..2] {
        pier(s, SITE.left(SW[0]), -v);
    }
    for at in [-0.6, 0.6] {
        window(s, f, -SIDE_DOOR + at, 0.37, [42.6, 45.1], 0.7, Glass::Clear);
        band(
            s,
            RAISED,
            f,
            &arch(-SIDE_DOOR + at, 0.4, 40.75, 0.42, 8),
            &arch(-SIDE_DOOR + at, 0.52, 40.75, 0.54, 8),
            [0.0, 0.05],
        );
    }
    // The red awning, round like a quarter of a barrel, over the cream door.
    let (a, b) = (-SIDE_DOOR - 0.85, -SIDE_DOOR + 0.85);
    let red = C(0x97402f);
    let curve: Vec<[f32; 2]> = (0..=8)
        .map(|i| i as f32 / 8.0 * std::f32::consts::FRAC_PI_2)
        .map(|t| [1.05 * t.sin(), 38.35 + 1.75 * t.cos()])
        .collect();
    for w in curve.windows(2) {
        let corners = [
            f.p(a, w[0][1], w[0][0]),
            f.p(b, w[0][1], w[0][0]),
            f.p(b, w[1][1], w[1][0]),
            f.p(a, w[1][1], w[1][0]),
        ];
        sheet3(s, red, &corners, f.p((a + b) / 2.0, 900.0, 900.0));
        sheet3(
            s,
            C(0x6d2e22),
            &corners.map(|c| c - Vec3::Y * 0.02),
            f.p((a + b) / 2.0, 38.0, 0.0),
        );
    }
    slab(s, red, f, [a, b], [38.12, 38.36], [1.03, 1.055]);
    for (at, side) in [(a, -1.0), (b, 1.0)] {
        let mut end: Vec<Vec3> = curve.iter().map(|&[d, y]| f.p(at, y, d)).collect();
        end.push(f.p(at, 38.35, 0.0));
        sheet3(s, red, &end, f.p(at + side * 900.0, 38.8, 0.4));
    }
    for side in [-1.0, 1.0] {
        let at = -SIDE_DOOR + side * 0.61;
        slab(s, CREAM, f, [at - 0.06, at + 0.06], [LOW, LOW + 2.27], [0.0, 0.05]);
    }
    slab(
        s,
        CREAM,
        f,
        [-SIDE_DOOR - 0.55, -SIDE_DOOR + 0.55],
        [LOW + 2.15, LOW + 2.27],
        [0.0, 0.05],
    );
    // The back is plain, as nothing tells of its windows.
    slab(
        s,
        WHITE,
        SITE.behind(NAVE[3]),
        [-NAVE[2], -u1 - 0.1],
        [WALLS - 0.05, WALLS + 0.05],
        [0.0, 0.06],
    );
}

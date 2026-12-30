//! What was built round the old school in 2002-03: two long wings, the part that joins them, the hall and the
//! gymnasium. Only the west end of the north wing is in a photo; the other walls are made up to match.

use super::*;

const LOWER: [f32; 2] = [32.4, 34.5];
const UPPER: [f32; 2] = [36.5, 38.6];

pub fn draw(s: &mut Scene) {
    wing(s, NORTH_WING);
    wing(s, SOUTH_WING);
    for [x0, z0, x1, z1] in BAYS {
        cube(s, NEW_BRICK, [x0, x1], [27.0, WING_EAVES], [z0, z1]);
    }
    for (plan, top) in [
        (BUMP, 39.8),
        (CONNECTOR, 39.6),
        (GYM, 37.0),
        (NORTH_ROOM, 36.1),
        (HALL, 36.0),
    ] {
        let [x0, z0, x1, z1] = plan;
        // Where a slope covers it, the walls stop under that.
        let walls = if plan == CONNECTOR { 37.0 } else { top - 0.12 };
        cube(s, NEW_BRICK, [x0, x1], [27.0, walls], [z0, z1]);
        if plan != HALL && plan != CONNECTOR {
            cube(
                s,
                M(Mat::Roof),
                [x0 - 0.12, x1 + 0.12],
                [walls, top],
                [z0 - 0.12, z1 + 0.12],
            );
        }
    }
    connector(s);
    gym(s);
    // The metal shed by the lane.
    let [x0, z0, x1, z1] = SHED;
    cube(s, C(0xb9b4a4), [x0, x1], [30.0, 34.5], [z0, z1]);
    cube(
        s,
        M(Mat::Roof),
        [x0 - 0.1, x1 + 0.1],
        [34.5, 34.6],
        [z0 - 0.1, z1 + 0.1],
    );
}

/// The pale bands that run round the newer walls.
fn bands(s: &mut Scene, f: Face, [a, b]: [f32; 2], top: f32) {
    for (low, high, proud) in [(31.95, 32.1, 0.05), (35.4, 35.65, 0.05), (top - 0.45, top - 0.05, 0.08)] {
        slab(s, STONE, f, [a, b], [low, high], [0.0, proud]);
    }
}

/// Two windows side by side on both floors.
fn pair(s: &mut Scene, f: Face, u: f32) {
    for [low, high] in [LOWER, UPPER] {
        for side in [-0.55, 0.55] {
            window(s, f, u + side, [low, high], 0.95, (2, 4));
        }
        slab(s, STONE, f, [u - 1.15, u + 1.15], [low - 0.14, low], [0.0, 0.1]);
    }
}

fn wing(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4]) {
    cube(s, NEW_BRICK, [x0, x1], [27.0, WING_EAVES], [z0, z1]);
    let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let north = z0 < 1340.0;
    for (out, z) in [(Vec3::NEG_Z, z0), (Vec3::Z, z1)] {
        let f = Face::new(Vec3::new(0.0, 0.0, z), out);
        let sign = f.right.x;
        let span = |a: f32, b: f32| if sign > 0.0 { [a, b] } else { [-b, -a] };
        bands(s, f, span(x0, BAYS[0][0]), WING_EAVES);
        // The low room stands against the north side past the bay.
        if !(north && out.z < 0.0) {
            bands(s, f, span(BAYS[0][2], x1), WING_EAVES);
            pair(s, f, sign * -935.6);
            pair(s, f, sign * -931.6);
        }
        for x in [-971.2, -967.2, -963.2, -959.2, -955.2] {
            pair(s, f, sign * x);
        }
    }
    for (x, out) in [(x0, Vec3::NEG_X), (x1, Vec3::X)] {
        let f = Face::new(Vec3::new(x, 0.0, zm), out);
        let h = (z1 - z0) / 2.0;
        bands(s, f, [-h, h], WING_EAVES);
        for u in [-6.4, -3.6, 3.6, 6.4] {
            for [low, high] in [LOWER, UPPER] {
                window(s, f, u, [low, high], 0.95, (2, 4));
                slab(s, STONE, f, [u - 0.6, u + 0.6], [low - 0.14, low], [0.0, 0.1]);
            }
        }
        // A door under a small green canopy, in a strip of darker brick, and a gable over it.
        let y = map::ground(Vec2::new(x + out.x, zm));
        slab(s, C(0x7f3c31), f, [-1.3, 1.3], [27.0, WING_EAVES], [0.0, 0.04]);
        slab(s, GREEN, f, [-0.95, 0.95], [y, y + 2.35], [0.04, 0.08]);
        for side in [-0.45, 0.45] {
            panel(s, PANE, f, [side - 0.33, side + 0.33], [y + 0.95, y + 2.05], 0.09);
        }
        let canopy = |u: f32, v: f32, d: f32| f.p(u, y + v, d);
        sheet3(
            s,
            C(0x2f7a5c),
            &[
                canopy(-1.35, 3.25, 0.05),
                canopy(1.35, 3.25, 0.05),
                canopy(1.35, 2.65, 1.25),
                canopy(-1.35, 2.65, 1.25),
            ],
            f.p(0.0, y + 40.0, 0.6),
        );
        slab(s, C(0x2f7a5c), f, [-1.35, 1.35], [y + 2.5, y + 2.65], [1.17, 1.25]);
        window(s, f, 0.0, UPPER, 1.5, (4, 4));
        prism(
            s,
            NEW_BRICK,
            f,
            &[[-1.9, WING_EAVES], [1.9, WING_EAVES], [0.0, WING_EAVES + 1.1]],
            [-1.2, 0.02],
        );
        for side in [-1.0, 1.0] {
            bar(
                s,
                STONE,
                f,
                [side * 2.1, WING_EAVES - 0.05],
                [0.0, WING_EAVES + 1.18],
                0.18,
                [-1.2, 0.12],
            );
        }
    }
    // The roof: a slope on every side, up to a flat deck.
    let (e, d) = (WING_EAVES, WING_DECK);
    let (a, b) = (
        [x0 - 0.35, z0 - 0.35, x1 + 0.35, z1 + 0.35],
        [x0 + 4.8, z0 + 4.4, x1 - 5.0, z1 - 3.7],
    );
    let low = [[a[0], a[1]], [a[2], a[1]], [a[2], a[3]], [a[0], a[3]]];
    let high = [[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]];
    for i in 0..4 {
        let k = (i + 1) % 4;
        roof(
            s,
            TIN,
            &[
                [low[i][0], e, low[i][1]],
                [low[k][0], e, low[k][1]],
                [high[k][0], d, high[k][1]],
                [high[i][0], d, high[i][1]],
            ],
        );
    }
    cube(s, M(Mat::Roof), [b[0], b[2]], [d - 0.05, d], [b[1], b[3]]);
    cube(s, PIPE, [a[0], a[2]], [e - 0.14, e - 0.01], [a[1], a[3]]);
    // The cross gables over the bays.
    let bay = (BAYS[0][0], BAYS[0][2]);
    let middle = (bay.0 + bay.1) / 2.0;
    let (outer, inner) = if north {
        ((BAYS[0][1], z0 + 4.2), (BAYS[1][3], z1 - 3.7))
    } else {
        ((BAYS[2][1], z0 + 4.2), (BAYS[3][3], z1 - 3.7))
    };
    for (z, end) in [outer, inner] {
        let out = if z < end { Vec3::NEG_Z } else { Vec3::Z };
        let over = z + out.z * 0.35;
        for x in [bay.0 - 0.35, bay.1 + 0.35] {
            roof(
                s,
                TIN,
                &[
                    [x, e, over],
                    [middle, 41.9, over],
                    [middle, 41.9, end],
                    [x, e, end - out.z * -2.0],
                ],
            );
        }
        let f = Face::new(Vec3::new(middle, 0.0, z), out);
        let h = (bay.1 - bay.0) / 2.0;
        poly(s, NEW_BRICK, f, &[[-h, e - 0.02], [h, e - 0.02], [0.0, 41.85]], 0.01);
        // The connector hides the middle ones.
        if (z - xm).is_finite() && !(1335.0..1375.0).contains(&z) {
            bands(s, f, [-h, h], e);
            pair(s, f, -2.6);
            pair(s, f, 2.6);
        }
    }
}

fn connector(s: &mut Scene) {
    let [x0, z0, x1, z1] = CONNECTOR;
    let top = 39.9;
    // Its west part is flat, and the rest slopes down to the yards on the east.
    let flat = -947.6;
    cube(s, NEW_BRICK, [x0, flat], [37.0, top - 0.1], [z0, z1]);
    cube(s, M(Mat::Roof), [x0 - 0.1, flat], [top - 0.1, top], [z0, z1]);
    roof(
        s,
        TIN,
        &[
            [flat, top, z0],
            [flat, top, z1],
            [x1 + 0.3, 37.0, z1],
            [x1 + 0.3, 37.0, z0],
        ],
    );
    for (z, out) in [(z0, Vec3::NEG_Z), (z1, Vec3::Z)] {
        tri(
            s,
            NEW_BRICK,
            [
                Vec3::new(flat, 37.0, z),
                Vec3::new(x1, 37.0, z),
                Vec3::new(flat, top, z),
            ],
            out,
        );
    }
    let west = Face::new(Vec3::new(x0, 0.0, 0.0), Vec3::NEG_X);
    for [a, b] in [[1336.4, BUMP[1]], [BUMP[3], 1374.1]] {
        bands(s, west, [a, b], top);
        pair(s, west, (a + b) / 2.0);
    }
    let bump = Face::new(Vec3::new(BUMP[0], 0.0, 0.0), Vec3::NEG_X);
    for [a, b] in [[BUMP[1], LINK[1]], [LINK[3], BUMP[3]]] {
        bands(s, bump, [a, b], 39.6);
        pair(s, bump, (a + b) / 2.0);
    }
    let east = Face::new(Vec3::new(x1, 0.0, 0.0), Vec3::X);
    for z in [1338.4, 1342.4, 1369.2, 1372.4] {
        window(s, east, -z, UPPER.map(|y| y - 1.7), 0.95, (2, 4));
    }
    // The hall behind, under a gabled roof.
    let [x0, z0, x1, z1] = HALL;
    let (zm, back) = ((z0 + z1) / 2.0, flat + 0.4);
    for z in [z0 - 0.35, z1 + 0.35] {
        roof(
            s,
            TIN,
            &[[x1, 35.95, z], [x0, 35.95, z], [back, 38.1, zm], [x1, 38.1, zm]],
        );
    }
    for (z, out) in [(z0, Vec3::NEG_Z), (z1, Vec3::Z)] {
        let f = Face::new(Vec3::new(0.0, 0.0, z), out);
        for x in [-936.4, -932.4, -928.4] {
            window(s, f, f.right.x * x, [32.6, 35.0], 1.3, (2, 4));
        }
    }
    tri(
        s,
        NEW_BRICK,
        [
            Vec3::new(x1, 35.8, z0),
            Vec3::new(x1, 35.8, z1),
            Vec3::new(x1, 38.05, zm),
        ],
        Vec3::X,
    );
}

fn gym(s: &mut Scene) {
    let [x0, z0, x1, z1] = GYM;
    let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    for (out, at, half) in [
        (Vec3::NEG_Z, Vec3::new(xm, 0.0, z0), (x1 - x0) / 2.0),
        (Vec3::Z, Vec3::new(xm, 0.0, z1), (x1 - x0) / 2.0),
        (Vec3::X, Vec3::new(x1, 0.0, zm), (z1 - z0) / 2.0),
    ] {
        let f = Face::new(at, out);
        slab(s, STONE, f, [-half, half], [31.6, 31.85], [0.0, 0.05]);
        slab(s, STONE, f, [-half, half], [36.0, 36.3], [0.0, 0.06]);
        let count = (half / 2.4) as i32;
        for i in -count..=count {
            slab(
                s,
                C(0x8a4436),
                f,
                [i as f32 * 2.4 - 0.25, i as f32 * 2.4 + 0.25],
                [28.0, 36.0],
                [0.0, 0.1],
            );
        }
        for i in (-count..count).step_by(2) {
            window(s, f, (i as f32 + 0.5) * 2.4, [34.0, 35.6], 1.5, (4, 2));
        }
    }
    let f = Face::new(Vec3::new(x1, 0.0, 1356.0), Vec3::X);
    let y = map::ground(Vec2::new(x1 + 1.0, 1356.0));
    for side in [-0.5, 0.5] {
        slab(s, GREEN, f, [side - 0.48, side + 0.48], [y, y + 2.2], [0.1, 0.15]);
    }
    slab(s, M(Mat::Steel), f, [-1.7, 1.7], [y + 2.7, y + 2.82], [0.1, 1.9]);
}

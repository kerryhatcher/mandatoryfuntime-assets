//! The roofs, with their wide eaves on brackets, and the chimneys.

use super::*;

const GREY: Ink = C(0x5a5856);
const SKY: Vec3 = Vec3::new(-660.0, 900.0, 650.0);

fn face(s: &mut Scene, paint: Ink, corners: &[[f32; 3]]) {
    let corners: Vec<Vec3> = corners.iter().map(|&c| Vec3::from(c)).collect();
    sheet3(s, paint, &corners, SKY);
}

/// The board under the eaves, and the moulding on their edge, along the wall from `u0` to `u1`.
fn eaves(s: &mut Scene, f: Face, u: [f32; 2], top: f32, out: f32) {
    slab(s, TAN, f, u, [top - 0.5, top - 0.18], [0.0, 0.06]);
    slab(
        s,
        TAN,
        f,
        [u[0] - out, u[1] + out],
        [top - 0.18, top - 0.01],
        [-0.05, out],
    );
}

pub fn draw(s: &mut Scene) {
    let low = EAVES;
    let out = 0.5;
    // The part behind the porch, with a gable to the north.
    let (x0, x1, ridge, high) = (BACK - out, -657.4 + out, -661.2, 41.9);
    for x in [x0, x1] {
        face(
            s,
            GREY,
            &[
                [x, low, NORTH - out],
                [x, low, 649.5],
                [ridge, high, 649.5],
                [ridge, high, NORTH - out],
            ],
        );
    }
    eaves(s, west(BACK), [NORTH, DOOR[0]], low, out);
    eaves(s, east(-657.4), [-DOOR[0], -NORTH], low, out);
    eaves(s, north(NORTH), [657.4, -BACK], low, out);
    prism(
        s,
        BOARD,
        north(NORTH),
        &[[657.4, low - 0.1], [-BACK, low - 0.1], [-ridge, high - 0.12]],
        [-0.2, 0.0],
    );
    rake(s, north(NORTH), -ridge, (x1 - x0) / 2.0, [low, high], out);
    // The part behind the tower, hipped at the back.
    let [x0, z0, x1, z1] = [BACK - 0.1, DOOR[0] - 0.2, EAST + out, SOUTH + out];
    let (a, b, z, high) = (-661.0, -657.8, 652.9, 42.55);
    face(
        s,
        GREY,
        &[[x0, low + 0.01, z0], [x1, low + 0.01, z0], [b, high, z], [a, high, z]],
    );
    face(
        s,
        GREY,
        &[[x0, low + 0.01, z1], [x1, low + 0.01, z1], [b, high, z], [a, high, z]],
    );
    face(s, GREY, &[[x1, low + 0.01, z0], [x1, low + 0.01, z1], [b, high, z]]);
    face(s, GREY, &[[x0, low + 0.01, z0], [x0, low + 0.01, z1], [a, high, z]]);
    eaves(s, south(SOUTH), [WING, EAST], low, out);
    eaves(s, east(EAST), [-SOUTH, -DOOR[0]], low, out);
    eaves(s, north(DOOR[0]), [-EAST, 657.4 - out], low, out - 0.3);
    // The wing, with its pediment.
    let (half, high) = ((SOUTH - DOOR[1]) / 2.0 + out, 42.15);
    for way in [-1.0, 1.0] {
        let z = GABLE + way * half;
        face(
            s,
            GREY,
            &[
                [WING - out, low + 0.02, z],
                [-660.0, low + 0.02, z],
                [-660.0, high, GABLE],
                [WING - out, high, GABLE],
            ],
        );
    }
    eaves(s, west(WING), [DOOR[1] + 0.3, SOUTH], low, out);
    prism(
        s,
        TAN,
        west(WING),
        &[[DOOR[1], low - 0.05], [SOUTH, low - 0.05], [GABLE, high - 0.15]],
        [-0.2, 0.0],
    );
    rake(s, west(WING), GABLE, half, [low, high], out);
    tower(s);
    behind(s);
    for (x, z, top) in [(-659.6, 644.6, 43.4), (-660.6, 654.0, 43.7)] {
        cube(
            s,
            M(Mat::RedBrick),
            [x - 0.4, x + 0.4],
            [41.0, top],
            [z - 0.65, z + 0.65],
        );
        cube(
            s,
            M(Mat::RedBrick),
            [x - 0.47, x + 0.47],
            [top - 0.25, top - 0.12],
            [z - 0.72, z + 0.72],
        );
    }
}

/// The sloping mouldings of a gable.
fn rake(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2], out: f32) {
    for way in [-1.0, 1.0] {
        bar(
            s,
            TAN,
            f,
            [u + way * half, low - 0.06],
            [u, high - 0.06],
            0.14,
            [-0.1, out],
        );
        bar(
            s,
            TAN,
            f,
            [u + way * (half - 0.75), low - 0.02],
            [u, high - 0.26],
            0.14,
            [0.0, 0.07],
        );
    }
}

fn tower(s: &mut Scene) {
    let [x0, z0, x1, z1] = [LINE, DOOR[0], -663.2, DOOR[1]];
    let (low, out) = (TOWER_EAVES, 0.75);
    let peak = [(x0 + x1) / 2.0, 45.45, (z0 + z1) / 2.0];
    let foot = [
        [x0 - out, z0 - out],
        [x1 + out, z0 - out],
        [x1 + out, z1 + out],
        [x0 - out, z1 + out],
    ]
    .map(|[x, z]| [x, low, z]);
    for i in 0..4 {
        face(s, GREY, &[foot[i], foot[(i + 1) % 4], peak]);
    }
    cube(
        s,
        TAN,
        [x0 - out, x1 + out],
        [low - 0.16, low - 0.005],
        [z0 - out, z1 + out],
    );
    cube(
        s,
        TAN,
        [x0 - out + 0.12, x1 + out - 0.12],
        [low - 0.22, low - 0.16],
        [z0 - out + 0.12, z1 + out - 0.12],
    );
    for (f, u) in [
        (west(x0), [z0, z1]),
        (east(x1), [-z1, -z0]),
        (north(z0), [-x1, -x0]),
        (south(z1), [x0, x1]),
    ] {
        slab(s, TAN, f, u, [low - 0.62, low - 0.5], [0.0, 0.05]);
        // Small brackets, close together.
        for i in 0..11 {
            let at = u[0] + (i as f32 + 0.5) * (u[1] - u[0]) / 11.0;
            slab(s, TAN, f, [at - 0.05, at + 0.05], [low - 0.34, low - 0.22], [0.0, 0.5]);
            slab(s, TAN, f, [at - 0.05, at + 0.05], [low - 0.5, low - 0.34], [0.0, 0.24]);
        }
    }
}

/// The low parts at the back.
fn behind(s: &mut Scene) {
    face(
        s,
        GREY,
        &[
            [-657.4, 36.95, NORTH - 0.3],
            [-657.4, 36.95, DOOR[0]],
            [EAST + 0.02, 35.75, DOOR[0]],
            [EAST + 0.02, 35.75, NORTH - 0.3],
        ],
    );
    poly(
        s,
        BOARD,
        north(NORTH),
        &[[-EAST, 35.5], [657.4, 35.5], [657.4, 36.9], [-EAST, 35.7]],
        0.0,
    );
    face(
        s,
        C(0xdfddd5),
        &[
            [EAST - 0.1, 35.9, 641.3],
            [-651.5, 35.9, 641.3],
            [-651.5, 35.9, 657.6],
            [EAST - 0.1, 35.9, 657.6],
        ],
    );
    for (z, f) in [(641.6, north(641.6)), (SOUTH, south(SOUTH))] {
        let u = if z < 650.0 { [651.62, -EAST] } else { [EAST, -651.62] };
        slab(s, TAN, f, u, [35.6, 35.88], [0.0, 0.28]);
    }
    let red = C(0x7c4442);
    let (x0, x1, ridge, low, high) = (-651.85, -645.45, -648.65, 35.75, 38.05);
    for x in [x0, x1] {
        face(
            s,
            red,
            &[
                [x, low + 0.1, 640.6],
                [x, low + 0.1, 657.9],
                [ridge, high, 657.9],
                [ridge, high, 640.6],
            ],
        );
    }
    prism(
        s,
        BOARD,
        north(640.9),
        &[
            [645.8, 35.6],
            [651.6, 35.6],
            [651.6, 35.85],
            [-ridge, high - 0.1],
            [645.8, 35.85],
        ],
        [-0.2, 0.0],
    );
    prism(
        s,
        BOARD,
        south(657.6),
        &[
            [-651.6, 35.6],
            [-645.8, 35.6],
            [-645.8, 35.85],
            [ridge, high - 0.1],
            [-651.6, 35.85],
        ],
        [-0.2, 0.0],
    );
    // A light roof on posts over the drive.
    cube(s, C(0xdfddd5), [-645.7, -643.4], [35.1, 35.22], [641.4, 651.4]);
    for z in [641.7, 646.4, 651.1] {
        cube(s, BOARD, [-643.7, -643.55], [FOOT, 35.1], [z - 0.07, z + 0.07]);
    }
}

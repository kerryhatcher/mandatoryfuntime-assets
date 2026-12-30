// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The yard: its concrete and yellow lines, the fence, the vehicles, and the lawn on the avenue.

use super::*;

const YARD: &[[f32; 2]] = &[
    [-1055.2, 404.0],
    [-1053.2, 416.3],
    [-1051.0, 430.0],
    [-1055.2, 435.6],
    [-1041.3, 482.6],
    [-1029.6, 479.6],
    [-1026.0, 479.0],
    [-1024.0, 484.6],
    [-1013.0, 481.4],
    [-1014.4, 478.6],
    [-989.6, 472.0],
    [-1007.0, 470.0],
    [-1026.3, 404.0],
];
const LAWN: &[[f32; 2]] = &[
    [-1041.4, 483.2],
    [-1028.8, 479.6],
    [-1026.2, 479.4],
    [-1024.8, 482.4],
    [-1040.6, 487.0],
    [-1043.6, 484.8],
];
const HEDGE: [Vec2; 2] = [vec2(-1038.2, 485.9), vec2(-1025.6, 482.2)];
const FENCE: [Vec2; 4] = [
    vec2(-1055.6, 404.0),
    vec2(-1053.6, 416.3),
    vec2(-1051.4, 429.8),
    vec2(-1055.6, 435.4),
];
/// The wall at the top of the drop, west of the sheds.
const WALL: [Vec2; 2] = [vec2(-1055.6, 435.4), vec2(-1052.5, 446.4)];

/// Cars: where each is, and which way it points.
const CARS: [(Vec2, f32); 23] = [
    (vec2(-1039.7, 408.8), 92.0),
    (vec2(-1038.9, 411.6), 92.0),
    (vec2(-1037.4, 414.4), 92.0),
    (vec2(-1037.3, 417.1), 92.0),
    (vec2(-1036.1, 419.8), 92.0),
    (vec2(-1035.8, 422.8), 92.0),
    (vec2(-1035.4, 425.6), 92.0),
    (vec2(-1035.2, 428.4), 92.0),
    (vec2(-1034.5, 431.4), 92.0),
    (vec2(-1028.8, 431.4), 92.0),
    (vec2(-1027.8, 434.6), 92.0),
    (vec2(-1045.0, 430.2), 145.0),
    (vec2(-1015.7, 453.8), 10.0),
    (vec2(-1012.9, 452.4), 10.0),
    (vec2(-1010.1, 452.2), 10.0),
    (vec2(-1007.6, 451.6), 10.0),
    (vec2(-1004.9, 450.9), 10.0),
    (vec2(-1015.0, 460.0), 10.0),
    (vec2(-1011.6, 459.0), 10.0),
    (vec2(-1006.8, 457.6), 10.0),
    (vec2(-1004.0, 457.2), 10.0),
    (vec2(-1003.3, 470.0), 10.0),
    (vec2(-997.8, 469.5), 10.0),
];
/// Mail vans: where each is, and which way it points.
const VANS: [(Vec2, f32); 8] = [
    (vec2(-1052.3, 407.0), 130.0),
    (vec2(-1050.9, 411.2), 130.0),
    (vec2(-1050.2, 414.0), 130.0),
    (vec2(-1049.2, 416.9), 130.0),
    (vec2(-1048.4, 421.8), 130.0),
    (vec2(-1046.7, 426.6), 130.0),
    (vec2(-1033.4, 434.5), 92.0),
    (vec2(-1010.7, 473.6), 10.0),
];
/// The truck backed up by the dock, a skip, and drums by the wall, in the frame or the block.
const TRUCK: [f32; 4] = [14.6, 13.2, 25.2, 15.7];
const SKIP: [f32; 4] = [-1033.9, 406.9, -1031.3, 413.8];
/// Yellow posts before the dock.
const GUARDS: [f32; 4] = [3.9, 8.1, 9.2, 11.4];
const DRUMS: [f32; 4] = [13.6, 18.6, 16.8, 19.8];

const SHRUBS: [Vec2; 3] = [
    vec2(-1042.3, 484.7),
    vec2(-1041.0, 485.8),
    vec2(-1040.9, 484.2),
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Concrete, YARD, 1);
    s.lay(tile, Mat::Lawn, LAWN, 2);
    let mut line =
        |a: Vec2, b: Vec2, wide: f32| s.lay(tile, Mat::YellowPaint, &Model::band(a, b, wide), 3);
    for i in 0..11 {
        let p = vec2(-1042.4 + i as f32 * 0.62, 407.4 + i as f32 * 2.8);
        line(p, p + vec2(5.4, 0.2), 0.1);
    }
    for i in 0..5 {
        let p = vec2(-1014.4 + i as f32 * 2.85, 450.0 - i as f32 * 0.7);
        line(p, p + vec2(2.6, 12.6), 0.1);
    }
    // The hatched place where trucks turn.
    let edge = [
        vec2(-1029.1, 460.3),
        vec2(-1017.4, 457.1),
        vec2(-1016.6, 463.1),
        vec2(-1021.6, 465.3),
        vec2(-1024.6, 469.3),
        vec2(-1025.9, 473.3),
        vec2(-1029.1, 460.3),
    ];
    for w in edge.windows(2) {
        line(w[0], w[1], 0.16);
    }
    for (a, b) in [
        ([-1028.0, 460.2], [-1020.6, 464.6]),
        ([-1025.0, 459.4], [-1018.6, 463.8]),
        ([-1022.0, 458.6], [-1017.2, 462.2]),
        ([-1028.4, 463.2], [-1022.8, 466.4]),
        ([-1027.6, 466.4], [-1024.4, 468.4]),
        ([-1026.8, 469.6], [-1025.2, 470.8]),
    ] {
        line(a.into(), b.into(), 0.5);
    }
    // Arrows in and out of the gate, and the edges of the drive.
    for (tail, tip) in [
        ([-1022.4, 477.6], [-1021.8, 480.0]),
        ([-1017.6, 479.0], [-1018.2, 476.6]),
        ([-1005.2, 462.1], [-1007.6, 462.8]),
        ([-1006.8, 467.2], [-1004.4, 466.6]),
    ] {
        let (tail, tip) = (Vec2::from(tail), Vec2::from(tip));
        let along = (tip - tail).normalize();
        line(tail, tip - along * 0.8, 0.22);
        for (back, wide) in [(0.7, 0.8), (0.4, 0.45), (0.15, 0.2)] {
            line(
                tip - along * (back + 0.15),
                tip - along * (back - 0.13),
                wide,
            );
        }
    }
    line(vec2(-1025.9, 473.3), vec2(-1024.3, 480.0), 0.16);
}

/// The square vans of the postal service: white, with a stripe and no word on them.
fn van(s: &mut Scene, at: Vec2, heading: f32) {
    let along = Vec2::from_angle((90.0 - heading).to_radians());
    let (long, side) = (
        Vec3::new(along.x, 0.0, along.y),
        Vec3::new(along.y, 0.0, -along.x),
    );
    let base = up(at, 0.0);
    let mut part = |paint: Ink, ahead: f32, y: f32, across: f32, size: [f32; 3]| {
        block(
            s,
            paint,
            base + long * ahead + side * across + Vec3::Y * y,
            long,
            size.into(),
        )
    };
    part(M(Mat::WhiteCar), -0.4, 1.32, 0.0, [3.3, 1.85, 1.86]);
    part(M(Mat::WhiteCar), 1.65, 0.82, 0.0, [0.85, 0.85, 1.8]);
    part(M(Mat::Glass), 1.28, 1.62, 0.0, [0.08, 0.72, 1.6]);
    for across in [-0.935, 0.935] {
        part(M(Mat::Glass), 0.8, 1.68, across, [0.8, 0.62, 0.03]);
        part(M(Mat::Navy), -0.9, 1.12, across, [2.2, 0.12, 0.02]);
        part(M(Mat::RedCloth), -0.9, 0.99, across, [2.2, 0.07, 0.02]);
        for ahead in [-1.35, 1.45] {
            part(
                M(Mat::Rubber),
                ahead,
                0.33,
                across * 0.93,
                [0.66, 0.66, 0.22],
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    outdoors::fence(s, &FENCE, 2.1, (0.16, 0.014), Mat::Steel);
    for (a, b) in outdoors::pieces(&WALL, 1.5) {
        let along = (b - a).normalize();
        let p = (a + b) / 2.0;
        let top = [along.perp(), -along.perp()]
            .map(|side| map::ground(p + side))
            .into_iter()
            .fold(f32::MIN, f32::max)
            + 0.9;
        block(
            s,
            C(0xcfccc2),
            Vec3::new(p.x, (top + 27.0) / 2.0, p.y),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(a.distance(b) + 0.02, top - 27.0, 0.28),
        );
    }
    for (p, heading) in CARS {
        s.car(p.into(), heading);
    }
    for (p, heading) in VANS {
        van(s, p, heading);
    }
    // The truck, with its cab toward the wall.
    let [u0, v0, u1, v1] = TRUCK;
    let g = map::ground(FRAME.at((u0 + u1) / 2.0, (v0 + v1) / 2.0));
    boxed(
        s,
        M(Mat::WhiteCar),
        [u0 + 2.8, v0, u1, v1],
        [g + 1.0, g + 3.8],
    );
    boxed(
        s,
        M(Mat::WhiteCar),
        [u0 + 0.9, v0 + 0.15, u0 + 2.6, v1 - 0.15],
        [g + 0.5, g + 2.7],
    );
    boxed(
        s,
        M(Mat::WhiteCar),
        [u0, v0 + 0.25, u0 + 0.9, v1 - 0.25],
        [g + 0.5, g + 1.5],
    );
    boxed(
        s,
        M(Mat::Glass),
        [u0 + 0.84, v0 + 0.3, u0 + 0.9, v1 - 0.3],
        [g + 1.6, g + 2.4],
    );
    boxed(
        s,
        M(Mat::Metal),
        [u0 + 0.6, v0 + 0.5, u1 - 0.1, v1 - 0.5],
        [g + 0.55, g + 0.95],
    );
    for u in [0.9, 7.6, 8.8] {
        for v in [v0 + 0.05, v1 - 0.4] {
            boxed(
                s,
                M(Mat::Rubber),
                [u0 + u - 0.45, v, u0 + u + 0.45, v + 0.35],
                [g - 0.02, g + 0.9],
            );
        }
    }
    // The skip.
    let [x0, z0, x1, z1] = SKIP;
    let g = map::ground(vec2((x0 + x1) / 2.0, (z0 + z1) / 2.0));
    let rust = C(0x6e4334);
    for x in [x0, x1 - 0.08] {
        cube(s, rust, [x, x + 0.08], [g, g + 1.5], [z0, z1]);
    }
    for z in [z0, z1 - 0.08] {
        cube(s, rust, [x0 + 0.08, x1 - 0.08], [g, g + 1.5], [z, z + 0.08]);
    }
    cube(
        s,
        C(0x8b7355),
        [x0 + 0.08, x1 - 0.08],
        [g, g + 1.0],
        [z0 + 0.08, z1 - 0.08],
    );
    for i in 0..4 {
        let p = FRAME.at(DRUMS[0] + 0.4 + i as f32 * 0.8, 19.2);
        let g = map::ground(p);
        lathe(
            s,
            C([0x4b4f52, 0x9a9d9e, 0x9a9d9e, 0xa8743a][i]),
            [p.x, p.y],
            &[(g - 0.05, 0.3), (g + 0.88, 0.3), (g + 0.88, 0.0)],
            12,
            0.0,
        );
    }
    for v in GUARDS {
        let p = FRAME.at(18.7, v);
        s.mat(Mat::Yellow)
            .block(up(p, 0.5), Vec3::X, Vec3::new(0.14, 1.1, 0.14));
    }
    // Yellow plates at the doors of the sheds, flush with the ground.
    for v in [-10.2, -5.5] {
        let p = FRAME.at(11.0, v);
        block(
            s,
            M(Mat::Yellow),
            up(p, 0.0),
            Vec3::new(FRAME.u.x, 0.0, FRAME.u.y),
            Vec3::new(2.4, 0.08, 1.8),
        );
    }
    for (a, b) in outdoors::pieces(&HEDGE, 0.9) {
        let along = (b - a).normalize();
        s.mat(Mat::DarkLeaf).block(
            up((a + b) / 2.0, 0.4),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(a.distance(b) + 0.05, 0.9, 0.75),
        );
    }
    for p in SHRUBS {
        shrub(s, p, 0.6, Mat::DarkLeaf);
    }
}

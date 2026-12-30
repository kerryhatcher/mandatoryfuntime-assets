//! The store: plain walls under a hipped roof that comes forward over the walk in front.

use super::*;

pub const WALLS: [f32; 4] = [-8.9, -2.0, 18.0, 8.3];
/// The eaves of the hipped roof, without the part that comes forward.
pub const ROOF: [f32; 4] = [-9.6, -2.6, 18.7, 9.0];
/// Where the roof comes forward: from and to along the front, and how far.
const PORCH: [f32; 3] = [-7.0, 15.4, -4.2];
pub const FOOT: f32 = 31.5;
pub const EAVE: f32 = 35.9;
const PORCH_EAVE: f32 = 35.6;
pub const RIDGE_HIGH: f32 = 38.5;
/// The floor inside.
const FLOOR: f32 = 33.05;

const SHINGLE: Ink = C(0x4b4d50);
const WALL: Ink = C(0xcbbfa6);
const TRIM: Ink = C(0xe8e4da);
const NAVY: Ink = C(0x1f3855);

/// The four slopes of the roof.
pub fn slopes() -> [([Vec3; 4], Vec3); 4] {
    let [u0, v0, u1, v1] = ROOF;
    let half = (v1 - v0) / 2.0;
    let (a, b, middle) = (u0 + half, u1 - half, (v0 + v1) / 2.0);
    let rise = Vec3::Y * half;
    let fall = RIDGE_HIGH - EAVE;
    let (ridge_a, ridge_b) = (at(a, RIDGE_HIGH, middle), at(b, RIDGE_HIGH, middle));
    let corner = |u, v| at(u, EAVE, v);
    [
        (
            [corner(u0, v0), corner(u1, v0), ridge_b, ridge_a],
            (rise - way(0.0, 1.0) * fall).normalize(),
        ),
        (
            [corner(u0, v1), corner(u1, v1), ridge_b, ridge_a],
            (rise + way(0.0, 1.0) * fall).normalize(),
        ),
        (
            [corner(u0, v0), corner(u0, v1), ridge_a, ridge_a],
            (rise - way(1.0, 0.0) * fall).normalize(),
        ),
        (
            [corner(u1, v0), corner(u1, v1), ridge_b, ridge_b],
            (rise + way(1.0, 0.0) * fall).normalize(),
        ),
    ]
}

pub fn draw(s: &mut Scene) {
    let [u0, v0, u1, v1] = WALLS;
    boxed(s, WALL, WALLS, [FOOT, EAVE]);
    boxed(
        s,
        C(0x8a8378),
        [u0 - 0.02, v0 - 0.02, u1 + 0.02, v1 + 0.02],
        [FOOT, FLOOR + 0.6],
    );

    for (corners, _) in slopes() {
        let count = if corners[2] == corners[3] { 3 } else { 4 };
        sheet3(s, SHINGLE, &corners[..count], corners[0] + Vec3::Y * 500.0);
    }
    let [r0, w0, r1, w1] = ROOF;
    // The underside of the eaves, and the board along their edge.
    boxed(s, TRIM, ROOF, [EAVE - 0.06, EAVE - 0.02]);
    for plan in [
        [r0, w0, r1, w0 + 0.06],
        [r0, w1 - 0.06, r1, w1],
        [r0, w0, r0 + 0.06, w1],
        [r1 - 0.06, w0, r1, w1],
    ] {
        boxed(s, TRIM, plan, [EAVE - 0.24, EAVE - 0.01]);
    }
    // The part over the walk carries the slope on down.
    let [p0, p1, out] = PORCH;
    let porch = [
        at(p0, PORCH_EAVE, out),
        at(p1, PORCH_EAVE, out),
        at(p1, EAVE + 0.12, w0 + 0.2),
        at(p0, EAVE + 0.12, w0 + 0.2),
    ];
    sheet3(s, SHINGLE, &porch, porch[0] + Vec3::Y * 500.0);
    let under = porch.map(|p| p - Vec3::Y * 0.1);
    sheet3(s, TRIM, &under, under[0] - Vec3::Y * 500.0);
    boxed(
        s,
        TRIM,
        [p0, out - 0.03, p1, out + 0.03],
        [PORCH_EAVE - 0.5, PORCH_EAVE + 0.02],
    );
    for u in [p0, p1] {
        tri(
            s,
            TRIM,
            [
                at(u, PORCH_EAVE, out),
                at(u, EAVE + 0.12, w0 + 0.2),
                at(u, PORCH_EAVE, w0 + 0.2),
            ],
            way(if u == p0 { -1.0 } else { 1.0 }, 0.0),
        );
    }

    // The front: glass from end to end of the porch, with a pair of doors.
    let f = Face::new(at(4.2, FLOOR, v0), way(0.0, -1.0));
    // `f.right` runs the other way from `u`, or the same: the front is laid out the same from its middle both ways.
    slab(s, M(Mat::Metal), f, [-9.4, 9.4], [0.0, 2.5], [0.0, 0.04]);
    for i in 0..10 {
        let a = -9.3 + i as f32 * 1.86;
        if (4..6).contains(&i) {
            continue;
        }
        slab(s, WALL, f, [a, a + 1.86], [0.0, 0.7], [0.0, 0.06]);
        let glass = if s.random() < 0.8 { M(Mat::LitWindow) } else { PANE };
        panel(s, glass, f, [a + 0.05, a + 1.81], [0.75, 2.44], 0.05);
    }
    for side in [-1.0f32, 1.0] {
        let (a, b) = (side * 0.04, side * 1.2);
        panel(s, M(Mat::LitWindow), f, [a.min(b), a.max(b)], [0.1, 2.15], 0.05);
        slab(
            s,
            M(Mat::Steel),
            f,
            [(side * 0.14).min(side * 0.18), (side * 0.14).max(side * 0.18)],
            [0.8, 1.3],
            [0.05, 0.12],
        );
    }

    // The low porch hides the wall above the doors. Letter its front edge.
    let fascia = Face::new(at((p0 + p1) / 2.0, PORCH_EAVE, out), way(0.0, -1.0));
    slab(s, NAVY, fascia, [-3.4, 3.4], [-0.47, -0.02], [0.03, 0.1]);
    s.letters(
        Mat::LitSign,
        "FIREFLY FILL-UP",
        fascia.p(0.0, -0.245, 0.12),
        fascia.right,
        fascia.out,
        0.05,
    );
    // Posts at the outer edge of the porch.
    for u in posts() {
        let y = map::ground(FRAME.at(u, out + 0.25));
        boxed(
            s,
            TRIM,
            [u - 0.09, out + 0.16, u + 0.09, out + 0.34],
            [y - 0.2, PORCH_EAVE - 0.05],
        );
    }
    // Two steel doors at the back.
    let f = Face::new(at(6.0, FLOOR, v1), way(0.0, 1.0));
    for u in [-7.0, 6.0] {
        slab(s, C(0x7d7a72), f, [u - 0.5, u + 0.5], [0.0, 2.1], [0.0, 0.05]);
    }
    // On the roof: a vent and a box.
    let [vent, unit] = [at(15.0, 37.0, 1.6), at(12.2, 38.4, 2.4)];
    cube(
        s,
        M(Mat::Steel),
        [vent.x - 0.25, vent.x + 0.25],
        [vent.y - 0.6, vent.y + 0.5],
        [vent.z - 0.25, vent.z + 0.25],
    );
    block(s, C(0xd8d2c2), unit, way(1.0, 0.0), Vec3::new(0.9, 1.2, 1.5));
}

/// Along the front, where the posts of the porch stand.
pub fn posts() -> [f32; 4] {
    [-6.8, 0.6, 7.8, 15.2]
}

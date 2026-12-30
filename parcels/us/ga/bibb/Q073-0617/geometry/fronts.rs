//! What makes the three best known fronts their own, the signs, the roofs' machines and the ground.

use super::{blocks::*, *};

const BRICK: Ink = C(0x9a5a44);
const SAND: Ink = C(0xc9b79c);
const LATTICE: Ink = C(0x5a4038);
/// The middle of the round drive before the Luce Tower.
const CIRCLE: Vec2 = Vec2::new(-194.0, 839.6);
const SHELTER: Vec2 = Vec2::new(-170.0, 846.0);
const SIGN: Vec2 = Vec2::new(-171.0, 856.0);
/// The canopy over the door of the Luce Tower: two places on the wall, and how far it comes out.
const DOOR: [Vec2; 2] = [Vec2::new(-203.4, 822.5), Vec2::new(-217.0, 836.0)];
const DEEP: f32 = 7.0;

/// The way out from the wall at the door.
fn out() -> Vec2 {
    -(DOOR[1] - DOOR[0]).normalize().perp()
}

fn canopy_posts() -> [Vec2; 3] {
    [0.08, 0.5, 0.92].map(|t| DOOR[0].lerp(DOOR[1], t) + out() * (DEEP - 0.7))
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::RedPaver, &round(CIRCLE, 14.0, 32), 2);
    s.lay(tile, Mat::Concrete, &round(CIRCLE, 6.4, 24), 3);
    s.lay(tile, Mat::Mulch, &round(CIRCLE, 6.0, 24), 4);
    s.lay_path(
        tile,
        Mat::RedPaver,
        &[CIRCLE + vec2(-6.0, 10.0), vec2(-203.0, 860.0)],
        7.0,
        2,
    );
    s.lay_path(
        tile,
        Mat::RedPaver,
        &[CIRCLE + vec2(10.0, 8.0), vec2(-179.0, 860.0)],
        7.0,
        2,
    );
}

pub fn draw(s: &mut Scene) {
    luce(s);
    surgery(s);
    children(s);
    roofs(s);
    signs(s);
}

fn luce(s: &mut Scene) {
    for w in CURVE.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let way = (b - a).normalize();
        let mid = (a + b) / 2.0;
        let f = Face::new(
            Vec3::new(mid.x, 0.0, mid.y),
            Vec3::new(-way.perp().x, 0.0, -way.perp().y),
        );
        let h = a.distance(b) / 2.0;
        // Brick in the middle floors, between ledges of pale stone.
        panel(s, BRICK, f, [-h, h], [22.2, 39.0], 0.015);
        for (y, deep) in [(22.0, 0.3), (26.2, 0.16), (39.1, 0.3), (47.2, 0.35)] {
            slab(s, SAND, f, [-h, h], [y - 0.18, y + 0.18], [0.0, deep]);
        }
        // A band of iron panels under the windows of the third floor.
        for i in 0..4 {
            let u = -h + h * (i as f32 * 2.0 + 1.0) / 4.0;
            bar(s, LATTICE, f, [u - 0.6, 25.1], [u + 0.6, 26.0], 0.07, [0.02, 0.06]);
            bar(s, LATTICE, f, [u - 0.6, 26.0], [u + 0.6, 25.1], 0.07, [0.02, 0.06]);
        }
        for u in [-h + 0.5, 0.0, h - 0.5] {
            slab(s, SAND, f, [u - 0.45, u + 0.45], [LUCE_FOOT - 1.0, 21.8], [0.0, 0.4]);
        }
    }
    // The names on the roof, on frames that follow the curve.

    for (text, a, b) in [("MACON MEDICAL CENTER", 6, 8), ("MAIN ENTRANCE", 2, 5)] {
        let (a, b) = (Vec2::from(CURVE[a]), Vec2::from(CURVE[b]));
        let normal = -(b - a).normalize().perp();
        let mid = (a + b) / 2.0;
        let f = Face::new(Vec3::new(mid.x, 0.0, mid.y), Vec3::new(normal.x, 0.0, normal.y));

        let span = text.len() as f32 * 0.54;
        slab(
            s,
            M(Mat::Navy),
            f,
            [-span, span],
            [LUCE_TOP + 1.02, LUCE_TOP + 2.55],
            [1.53, 1.65],
        );
        s.letters(Mat::LitSign, text, f.p(0.0, LUCE_TOP + 1.8, 1.7), f.right, f.out, 0.17);
        let half = text.len() as f32 * 0.5;
        slab(
            s,
            M(Mat::Steel),
            f,
            [-half, half],
            [LUCE_TOP + 0.9, LUCE_TOP + 1.05],
            [1.5, 1.6],
        );
    }
    // The canopy, held by masts, with the name of the tower on its edge.
    let mid = (DOOR[0] + DOOR[1]) / 2.0;
    let f = Face::new(Vec3::new(mid.x, 0.0, mid.y), Vec3::new(out().x, 0.0, out().y));
    let half = DOOR[0].distance(DOOR[1]) / 2.0;
    slab(s, SAND, f, [-half, half], [18.6, 19.9], [-1.0, DEEP]);
    s.letters(
        Mat::Charcoal,
        "ALBERT LUCE JR. HEART INSTITUTE",
        f.p(0.0, 19.25, DEEP + 0.03),
        f.right,
        f.out,
        0.09,
    );
    for p in canopy_posts() {
        let y = map::ground(p);
        lathe(s, SAND, p.into(), &[(y - 0.3, 0.45), (18.6, 0.45)], 12, 0.0);
        ink(s, M(Mat::Trim), |b| {
            b.block(Vec3::new(p.x, 21.4, p.y), Vec3::X, Vec3::new(0.14, 3.2, 0.14))
        });
        let wall = Vec3::new(p.x, 22.9, p.y);
        let back = Vec3::new(p.x - out().x * (DEEP - 0.8), 20.0, p.y - out().y * (DEEP - 0.8));
        strut(s, M(Mat::Steel), wall, back, 0.06);
    }
    let y = map::ground(mid + out() * 0.6);
    panel(s, PANE, f, [-4.0, 4.0], [y, y + 3.0], 0.45);
    for i in 0..=4 {
        let u = -4.0 + i as f32 * 2.0;
        slab(s, M(Mat::Steel), f, [u - 0.05, u + 0.05], [y, y + 3.0], [0.4, 0.52]);
    }
}

/// A thin bar between any two places.
pub fn strut(s: &mut Scene, paint: Ink, a: Vec3, b: Vec3, wide: f32) {
    let way = (b - a).normalize();
    let up = way.any_orthonormal_vector();
    ink(s, paint, |batch| {
        batch.tilted_block((a + b) / 2.0, way, up, Vec3::new(a.distance(b), wide, wide))
    });
}

fn small_window(s: &mut Scene, f: Face, u: f32, y: f32) {
    slab(s, C(0xb3a288), f, [u - 0.6, u + 0.6], [y - 0.06, y + 1.26], [0.0, 0.03]);
    panel(s, PANE, f, [u - 0.52, u + 0.52], [y, y + 1.2], 0.035);
}

fn surgery(s: &mut Scene) {
    let [x0, z0, x1, z1] = SURGERY;
    let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let north = Face::new(Vec3::new(xm, 0.0, z0), Vec3::NEG_Z);
    let floors = [32.9, 37.1, 41.3, 45.5, 49.7];
    for f in [
        Face::new(Vec3::new(x1, 0.0, zm), Vec3::X),
        Face::new(Vec3::new(x0, 0.0, zm), Vec3::NEG_X),
    ] {
        for (i, y) in (0..10).flat_map(|i| floors.map(|y| (i, y))) {
            small_window(s, f, (i as f32 - 4.5) * 2.85, y);
        }
    }
    let south = Face::new(Vec3::new(xm, 0.0, z1), Vec3::Z);
    for (i, y) in (0..17).flat_map(|i| floors.map(|y| (i, y))) {
        let u = (i as f32 - 8.0) * 3.8;
        // Clear of the tower of lifts at the back.
        if !(-20.0..-10.0).contains(&u) && (xm + u < -353.4 || xm + u > -347.8) {
            small_window(s, south, u, y);
        }
    }
    for i in 0..17 {
        small_window(s, north, (i as f32 - 8.0) * 3.8, floors[4]);
    }
    // The wall of glass, and the lattice of pipes that stands out from it.
    let (half, low, high) = (30.4, 31.9, 48.4);
    slab(
        s,
        M(Mat::Steel),
        north,
        [-half - 0.2, half + 0.2],
        [low - 0.2, high + 0.2],
        [0.0, 0.06],
    );
    panel(s, C(0x5d6a70), north, [-half, half], [low, high], 0.08);
    for i in 0..=40 {
        let u = -half + half * i as f32 / 20.0;
        slab(s, M(Mat::Steel), north, [u - 0.03, u + 0.03], [low, high], [0.08, 0.13]);
    }
    for i in 1..11 {
        let y = low + (high - low) * i as f32 / 11.0;
        slab(
            s,
            M(Mat::Steel),
            north,
            [-half, half],
            [y - 0.03, y + 0.03],
            [0.08, 0.12],
        );
    }
    let bays = 6;
    let wide = half * 2.0 / bays as f32;
    let middle = (low + high) / 2.0;
    for i in 0..bays {
        let u = -half + wide * i as f32;
        for [a, b] in [
            [[u, middle], [u + wide / 2.0, high]],
            [[u + wide / 2.0, high], [u + wide, middle]],
            [[u, middle], [u + wide / 2.0, low]],
            [[u + wide / 2.0, low], [u + wide, middle]],
        ] {
            strut(s, LATTICE, north.p(a[0], a[1], 0.6), north.p(b[0], b[1], 0.6), 0.22);
        }
    }
    for i in 0..=bays * 2 {
        let u = -half + wide / 2.0 * i as f32;
        strut(s, LATTICE, north.p(u, middle, 0.0), north.p(u, middle, 0.6), 0.12);
    }
    // The columns that hold it up over the roof of the emergency room.
    for i in 0..9 {
        let x = x0 + 1.0 + (x1 - x0 - 2.0) * i as f32 / 8.0;
        for z in [z0 + 1.2, z1 - 1.2] {
            cube(s, SAND, [x - 0.4, x + 0.4], [26.7, SURGERY_FOOT], [z - 0.4, z + 0.4]);
        }
    }
    // The name on the roof, on its scaffold.
    let top = SURGERY_TOP;
    let f = Face::new(Vec3::new(-350.0, 0.0, z0 + 0.8), Vec3::NEG_Z);

    slab(s, M(Mat::Navy), f, [-10.7, 10.7], [top + 2.2, top + 3.8], [-0.02, 0.08]);
    s.letters(
        Mat::LitSign,
        "MACON MEDICAL CENTER",
        f.p(0.0, top + 3.0, 0.1),
        f.right,
        f.out,
        0.17,
    );
    for i in 0..=6 {
        let u = -9.6 + i as f32 * 3.2;
        slab(s, M(Mat::Steel), f, [u - 0.05, u + 0.05], [top, top + 4.2], [-0.1, 0.0]);
        strut(s, M(Mat::Steel), f.p(u, top + 4.0, -0.1), f.p(u, top, -2.6), 0.07);
    }
    for y in [top + 1.8, top + 4.2] {
        slab(s, M(Mat::Steel), f, [-9.6, 9.6], [y - 0.05, y + 0.05], [-0.1, 0.0]);
    }
    lathe(
        s,
        C(0xb9b6ae),
        [-355.3, 707.2],
        &[(top - 0.1, 6.4), (58.6, 6.4), (58.7, 0.0)],
        24,
        0.0,
    );
    // The helipad.
    cube(s, C(0x3a3d42), [-392.4, -377.6], [top, top + 0.5], [706.6, 721.8]);
    let (x, z, y) = (-385.0, 714.2, [top + 0.5, top + 0.52]);
    for r in [
        [x - 5.6, x + 5.6, z - 1.9, z + 1.9],
        [x - 1.9, x + 1.9, z - 5.6, z - 1.9],
        [x - 1.9, x + 1.9, z + 1.9, z + 5.6],
    ] {
        cube(s, M(Mat::WhitePaint), [r[0], r[1]], y, [r[2], r[3]]);
    }
    for r in [
        [x - 1.3, x - 0.8, z - 1.6, z + 1.6],
        [x + 0.8, x + 1.3, z - 1.6, z + 1.6],
        [x - 0.8, x + 0.8, z - 0.25, z + 0.25],
    ] {
        cube(
            s,
            M(Mat::RedCloth),
            [r[0], r[1]],
            [top + 0.52, top + 0.54],
            [r[2], r[3]],
        );
    }
}

fn children(s: &mut Scene) {
    let (a, b) = (Vec2::from(WAVE[4]), Vec2::from(WAVE[10]));
    let normal = (b - a).normalize().perp();
    let mid = (a + b) / 2.0;
    let f = Face::new(Vec3::new(mid.x, 0.0, mid.y), Vec3::new(normal.x, 0.0, normal.y));
    s.letters(
        Mat::Trim,
        "BEVERLY KNIGHT OLSON CHILDREN'S HOSPITAL",
        f.p(0.0, CHILDREN_TOP + 1.2, 0.0),
        f.right,
        f.out,
        0.14,
    );
    slab(
        s,
        M(Mat::Steel),
        f,
        [-17.0, 17.0],
        [CHILDREN_TOP + 0.6, CHILDREN_TOP + 0.7],
        [-0.1, -0.02],
    );
    // The pale stair tower: a slot of glass, and a round sign.
    let north = Face::new(Vec3::new(-465.9, 0.0, 698.4), Vec3::NEG_Z);
    slab(s, M(Mat::Steel), north, [-3.2, -1.6], [24.0, 44.0], [0.0, 0.05]);
    panel(s, PANE, north, [-3.05, -1.75], [24.2, 43.8], 0.06);
    ring(s, M(Mat::LitSign), north, [2.0, 43.6], 1.35, 1.65, [0.0, 0.1]);
}

/// Machines on the roofs, and the bays that are painted on the top of each deck.
fn roofs(s: &mut Scene) {
    for [x, z, w, d, y] in [
        [-479.0, 714.0, 7.0, 4.0, 43.2],
        [-478.0, 736.0, 6.0, 11.0, 43.2],
        [-478.0, 756.0, 9.0, 5.0, 43.2],
        [-458.0, 736.0, 5.0, 12.0, 43.2],
        [-442.0, 734.0, 8.0, 7.0, 36.2],
        [-428.0, 734.0, 5.0, 9.0, 36.2],
        [-398.0, 784.0, 8.0, 6.0, 29.2],
        [-370.0, 789.0, 5.0, 4.0, 29.2],
        [-304.0, 840.0, 6.0, 5.0, 29.4],
        [-264.6, 783.0, 6.0, 8.0, 43.9],
        [-264.6, 821.0, 6.0, 5.0, 39.8],
        [-218.0, 772.0, 9.0, 7.0, 32.3],
        [-120.0, 905.0, 7.0, 9.0, 27.6],
        [-110.0, 932.0, 9.0, 6.0, 27.6],
        [-630.0, 757.0, 8.0, 6.0, 41.5],
        [-540.0, 712.0, 6.0, 5.0, 40.7],
    ] {
        cube(
            s,
            M(Mat::Steel),
            [x - w / 2.0, x + w / 2.0],
            [y - 0.1, y + 2.2],
            [z - d / 2.0, z + d / 2.0],
        );
    }
    for i in 0..5 {
        let x = -395.0 + i as f32 * 5.2;
        lathe(
            s,
            C(0x5a5d60),
            [x, 736.1],
            &[(31.9, 1.9), (32.7, 1.9), (32.7, 1.6), (32.2, 1.5)],
            14,
            0.0,
        );
    }
    for ([x0, z0, x1, z1], y) in [
        ([-439.6, 874.0, -343.4, 930.0], 35.2),
        ([-314.2, 607.6, -250.8, 665.2], 28.0),
        ([-225.8, 701.8, -185.6, 739.0], 30.5),
        ([-305.4, 950.6, -253.2, 1022.4], 29.6),
        ([-56.4, 876.0, 6.6, 942.0], 14.5),
    ] {
        let bays = ((x1 - x0) / 2.75) as usize;
        for i in 0..=bays {
            let x = x0 + i as f32 * 2.75;
            for z in [z0 + 2.6, z1 - 2.6, (z0 + z1) / 2.0] {
                cube(s, M(Mat::WhitePaint), [x, x + 0.1], [y - 0.02, y], [z - 2.5, z + 2.5]);
            }
        }
    }
}

fn signs(s: &mut Scene) {
    // Each deck by its colour, at its way in.
    for (x, z, out, y, rgb, name) in [
        (-300.0, 666.2, Vec3::Z, 19.0, 0xb23a34, "RED DECK"),
        (-205.0, 700.8, Vec3::NEG_Z, 18.0, 0xd97b2c, "ORANGE DECK"),
        (-420.0, 873.0, Vec3::NEG_Z, 26.4, 0x3f8f55, "GREEN DECK"),
        (-319.7, 975.0, Vec3::NEG_X, 27.6, 0x7a4f9a, "PURPLE DECK"),
        (-30.0, 875.0, Vec3::NEG_Z, 12.0, 0x2f62a8, "BLUE DECK"),
    ] {
        let f = Face::new(Vec3::new(x, 0.0, z), out);
        slab(s, C(rgb), f, [-4.4, 4.4], [y - 0.75, y + 0.75], [0.0, 0.3]);
        s.letters(Mat::Trim, name, f.p(0.0, y, 0.32), f.right, f.out, 0.11);
    }
    let f = Face::new(Vec3::new(-98.0, 0.0, 879.4), Vec3::NEG_Z);
    s.letters(
        Mat::Trim,
        "PEYTON ANDERSON CANCER CENTER",
        f.p(0.0, 26.8, 0.03),
        f.right,
        f.out,
        0.12,
    );

    // The blue sign and the bus shelter at the corner of First Street.
    let y = map::ground(SIGN);
    let f = Face::new(Vec3::new(SIGN.x + 0.18, y, SIGN.y), Vec3::X);
    slab(s, C(0x1f3766), f, [-0.9, 0.9], [-0.2, 3.3], [-0.36, 0.0]);
    slab(s, C(0xb23a34), f, [-0.8, 0.8], [2.0, 2.3], [0.0, 0.02]);
    s.letters(Mat::Trim, "EMERGENCY", f.p(0.0, 2.15, 0.025), f.right, f.out, 0.024);
    for (i, words) in ["CHILDREN'S", "SURGERY CTR.", "MAIN ENTRANCE", "HEART INSTITUTE"]
        .into_iter()
        .enumerate()
    {
        s.letters(
            Mat::Trim,
            words,
            f.p(0.0, 1.7 - i as f32 * 0.32, 0.005),
            f.right,
            f.out,
            0.016,
        );
    }
    let y = map::ground(SHELTER);
    let [x, z] = SHELTER.to_array();
    cube(
        s,
        M(Mat::Trim),
        [x - 0.9, x - 0.7],
        [y - 0.2, y + 2.3],
        [z - 1.8, z + 1.8],
    );
    for (px, pz) in [(-0.8, -1.7), (-0.8, 1.7), (0.8, -1.7), (0.8, 1.7)] {
        cube(
            s,
            M(Mat::Metal),
            [x + px - 0.05, x + px + 0.05],
            [y - 0.2, y + 2.4],
            [z + pz - 0.05, z + pz + 0.05],
        );
    }
    let peak = [Vec3::new(x, y + 3.1, z - 1.2), Vec3::new(x, y + 3.1, z + 1.2)];
    let corner = |dx: f32, dz: f32| Vec3::new(x + dx, y + 2.4, z + dz);
    let above = Vec3::new(x, y + 60.0, z);
    for slope in [
        vec![corner(-1.3, -2.2), corner(-1.3, 2.2), peak[1], peak[0]],
        vec![corner(1.3, -2.2), corner(1.3, 2.2), peak[1], peak[0]],
        vec![corner(-1.3, -2.2), corner(1.3, -2.2), peak[0]],
        vec![corner(-1.3, 2.2), corner(1.3, 2.2), peak[1]],
    ] {
        sheet3(s, C(0xc9713c), &slope, above);
        let under: Vec<Vec3> = slope.iter().map(|p| *p - Vec3::Y * 0.05).collect();
        sheet3(s, M(Mat::Pine), &under, Vec3::new(x, y - 60.0, z));
    }
    for i in 0..9 {
        let p = CIRCLE + Vec2::from_angle(i as f32 * 0.7) * 3.6;
        outdoors::shrub(s, p, 0.9, if i % 2 == 0 { Mat::Maroon } else { Mat::DarkLeaf });
    }
}

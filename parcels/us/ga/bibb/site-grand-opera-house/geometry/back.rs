//! Behind the proscenium: the stage and the fly loft over it, the dressing rooms beside it, and the basement
//! under it. Sizes are from the county's existing-conditions sheets and the theatre's technical package.

use super::*;

/// The inner faces of the stage house: its two sides and its back.
const WEST: f32 = -75.3;
const EAST: f32 = -48.1;
const BACK: f32 = -116.1;
/// The stairwell between the stage and the basement, with two flights side by side along x.
const STAIR: [f32; 4] = [-66.9, -115.7, -63.0, -113.3];
/// The underside of the stage.
const SOFFIT: f32 = STAGE - 0.3;

type Leaf = (&'static str, f32, f32, f32, Vec2, Vec2);

/// The doors of one leaf inside: the id, the hinge, the floor, the way along the shut door and the way it opens.
/// Each fills an opening a metre wide.
pub(super) fn doors() -> Vec<Leaf> {
    let [x, nx, z, nz] = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
    let b = BASEMENT;
    vec![
        ("goh-women-basement", -69.6, -107.8, b, z, nx),
        ("goh-men-basement", -69.6, -110.7, b, z, nx),
        ("goh-wardrobe", -69.6, -114.0, b, z, nx),
        ("goh-electrics", -70.15, -103.0, b, z, nx),
        ("goh-mechanical", -61.5, -103.0, b, x, nz),
        ("goh-passage", -63.2, -105.0, b, z, x),
        ("goh-radiators", -58.0, -105.0, b, z, x),
        ("goh-store", -59.4, -105.9, b, x, nz),
        ("goh-womens-dressing", -65.3, -107.2, b, z, x),
        ("goh-womens-shower", -65.3, -109.4, b, z, nx),
        ("goh-mens-shower", -65.3, -111.6, b, z, nx),
        ("goh-mens-dressing", -65.3, -113.2, b, z, x),
        ("goh-star-1", -72.2, -105.3, STAGE, z, nx),
        ("goh-star-2", -72.2, -107.5, STAGE, z, nx),
        ("goh-star-3", -72.2, -109.7, STAGE, z, nx),
        ("goh-stage-toilet", -72.2, -114.2, STAGE, z, nx),
    ]
}

/// The openings of the doors in a wall that lies on this line.
fn openings(vertical: bool, at: f32, floor: f32) -> Vec<[f32; 4]> {
    let on = doors().into_iter().filter(|d| {
        (d.3 - floor).abs() < 0.1
            && (d.4 == Vec2::Y) == vertical
            && (if vertical { d.1 } else { d.2 } - at).abs() < 0.01
    });
    on.map(|d| {
        let from = if vertical { d.2 } else { d.1 };
        [from, from + 1.0, floor, floor + 2.2]
    })
    .collect()
}

pub(super) fn build(m: &mut Model) {
    stage(m);
    basement(m);
    stairs(m);
    lamps(m);
}

fn stage(m: &mut Model) {
    let s = STAGE;
    let floor = |m: &mut Model, r: [f32; 4]| m.floor(rect(r), s, 0.3, Mat::Charcoal, Mat::Cream);
    let [x0, z0, x1, z1] = STAIR;
    // The stage round the stairwell, on to the proscenium, and its apron out over the pit.
    floor(m, [WEST, BACK, x0, -99.4]);
    floor(m, [x1, BACK, EAST, -99.4]);
    floor(m, [x0, BACK, x1, z0]);
    floor(m, [x0, z1, x1, -99.4]);
    floor(m, [WEST, -99.4, EAST, -98.9]);
    floor(m, [XC - 5.715, -99.0, XC + 5.715, -98.3]);
    m.show(
        Mat::OakFloor,
        rect([XC - 5.75, -98.34, XC + 5.75, -98.28]),
        s - 0.35,
        s + 0.02,
    );
    for (a, b) in [([x0, z0], [x1, z0]), ([x0, z1], [x1, z1]), ([x1, z0], [x1, z1])] {
        rail(m, Mat::Metal, a.into(), b.into(), s, s);
    }
    // The star dressing rooms along the First Street side, and a toilet and a closet behind them.
    let height = (s, s + 3.0);
    along_z(
        m,
        Mat::Cream,
        -72.2,
        (BACK, -103.7),
        0.12,
        height,
        &openings(true, -72.2, s),
    );
    for z in [-103.7, -106.0, -108.0, -112.4, -115.0] {
        along_x(m, Mat::Cream, z, (WEST, -72.2), 0.12, height, &[]);
    }
    m.show(Mat::Trim, rect([WEST, BACK, -72.2, -103.7]), s + 3.0, s + 3.1);
    for z in [-104.8, -107.0, -110.4] {
        m.solid(Mat::OakFloor, rect([-75.25, z - 0.7, -74.75, z + 0.7]), s, s + 0.8);
        m.show(Mat::Glass, rect([-75.29, z - 0.65, -75.24, z + 0.65]), s + 1.0, s + 2.0);
        for i in 0..6 {
            let at = z - 0.6 + 0.24 * i as f32;
            m.show(
                Mat::SignGlow,
                rect([-75.26, at - 0.03, -75.21, at + 0.03]),
                s + 2.05,
                s + 2.11,
            );
        }
    }
    // The cyclorama, 40 ft 6 in behind the proscenium.
    m.solid(Mat::Trim, rect([XC - 7.0, -111.7, XC + 7.0, -111.6]), s + 0.1, s + 10.5);
    // Black borders and legs.
    for behind in [3.0, 5.3, 8.7] {
        let z = -99.4 - behind;
        m.show(
            Mat::Metal,
            rect([XC - 6.25, z - 0.03, XC + 6.25, z + 0.03]),
            s + 9.4,
            s + 9.46,
        );
        m.show(
            Mat::DarkCloth,
            rect([XC - 6.25, z - 0.02, XC + 6.25, z + 0.02]),
            s + 8.0,
            s + 9.4,
        );
        for side in [-1.0, 1.0] {
            let (a, b) = (XC + side * 6.0, XC + side * 7.6);
            m.show(
                Mat::DarkCloth,
                rect([a.min(b), z - 0.7, a.max(b), z - 0.66]),
                s,
                s + 8.6,
            );
        }
    }
    // The other pipes of the fly system, hauled up, and their ropes.
    for i in 0..12 {
        let z = -100.3 - 0.95 * i as f32;
        let y = s + 13.0 + (i % 4) as f32 * 1.3;
        m.show(
            Mat::Steel,
            rect([XC - 6.25, z - 0.03, XC + 6.25, z + 0.03]),
            y,
            y + 0.06,
        );
        for x in [XC - 5.5, XC, XC + 5.5] {
            m.show(Mat::Bark, rect([x - 0.01, z - 0.01, x + 0.01, z + 0.01]), y, s + 21.8);
        }
    }
    // The grid at 71 ft 6 in.
    let grid = s + 21.8;
    for i in 0..19 {
        let z = BACK + 0.4 + 0.9 * i as f32;
        m.show(Mat::Steel, rect([-71.4, z, -52.1, z + 0.18]), grid - 0.08, grid);
    }
    for x in [-71.4, -66.6, XC, -56.8, -52.2] {
        m.show(Mat::Metal, rect([x, BACK, x + 0.14, -99.4]), grid - 0.25, grid - 0.08);
    }
    // The fly gallery on the First Street side, 22 ft up, and the counterweights on the wall.
    let gallery = s + 6.7;
    m.show(Mat::Pine, rect([-70.0, -114.5, -68.5, -99.6]), gallery - 0.15, gallery);
    m.show(
        Mat::Steel,
        rect([-68.56, -114.5, -68.5, -99.6]),
        gallery + 1.0,
        gallery + 1.06,
    );
    for i in 0..11 {
        let z = -114.4 + 1.47 * i as f32;
        m.show(Mat::Steel, rect([-68.56, z, -68.5, z + 0.05]), gallery, gallery + 1.0);
        m.show(
            Mat::Metal,
            rect([-75.25, z, -75.05, z + 0.35]),
            s + 2.0 + (i * 7 % 5) as f32,
            s + 3.4 + (i * 7 % 5) as f32,
        );
        m.show(Mat::Steel, rect([-75.2, z + 0.15, -75.16, z + 0.19]), s + 3.2, grid);
    }
    // Flats of the movable sound shell, the trap downstage on the First Street side, and the ghost light.
    for i in 0..3 {
        let x = -55.0 + 2.1 * i as f32;
        m.solid(Mat::Cream, rect([x, -115.0, x + 2.0, -114.85]), s, s + 4.5);
    }
    m.show(
        Mat::Metal,
        rect([XC - 4.3, -102.0, XC - 3.1, -100.9]),
        s - 0.01,
        s + 0.005,
    );
    m.solid(Mat::Metal, rect([XC - 0.05, -100.6, XC + 0.05, -100.5]), s, s + 1.3);
    m.show(
        Mat::SignGlow,
        rect([XC - 0.08, -100.63, XC + 0.08, -100.47]),
        s + 1.3,
        s + 1.5,
    );
}

fn basement(m: &mut Model) {
    let b = BASEMENT;
    m.floor(rect([WEST, -116.7, EAST, -99.4]), b, 0.4, Mat::Concrete, Mat::Charcoal);
    // Each wall: whether it runs along z, its line, and from and to.
    let walls: [(bool, f32, f32, f32); 18] = [
        (true, -69.6, BACK, -105.9),
        (false, -105.9, WEST, -69.6),
        (false, -108.65, WEST, -69.6),
        (false, -111.65, WEST, -69.6),
        (true, -70.15, -105.9, -99.4),
        (true, -63.2, -105.9, -99.4),
        (false, -103.0, -63.2, -58.0),
        (true, -58.0, -105.9, -99.4),
        (true, -67.9, -113.3, -105.9),
        (false, -107.6, -67.9, -65.3),
        (false, -109.85, -67.9, -65.3),
        (false, -112.1, -67.9, -65.3),
        (true, -65.3, -113.3, -105.9),
        (false, -110.6, -65.3, -59.7),
        (true, -59.7, BACK, -105.9),
        (false, -113.3, -67.9, -63.0),
        (true, -63.0, BACK, -113.3),
        (false, -105.9, -68.0, -48.1),
    ];
    for (vertical, at, from, to) in walls {
        let mut gaps = openings(vertical, at, b);
        // The ways from the passage to the dressing rooms, which have no doors.
        if (vertical, at) == (true, -67.9) {
            gaps.extend([[-107.4, -106.1, b, b + 2.3], [-113.2, -112.2, b, b + 2.3]]);
        }
        if vertical {
            along_z(m, Mat::Cream, at, (from, to), 0.14, (b, SOFFIT), &gaps);
        } else {
            along_x(m, Mat::Cream, at, (from, to), 0.14, (b, SOFFIT), &gaps);
        }
    }
    // The green room: sofas and a table.
    for r in [[-67.6, -105.7, -65.4, -105.0], [-65.0, -100.2, -63.5, -99.5]] {
        m.solid(Mat::BlueCloth, rect(r), b, b + 0.5);
    }
    m.solid(Mat::Pine, rect([-67.4, -103.4, -65.8, -102.6]), b, b + 0.75);
    // The electrics and break room's board, the wardrobe's washers and dryer, and the plant.
    m.solid(Mat::PaintGrey, rect([-75.2, -104.5, -74.7, -100.5]), b, b + 2.0);
    for i in 0..4 {
        let x = -74.9 + 0.85 * i as f32;
        m.solid(
            Mat::Trim,
            rect([x, -116.0, x + 0.7, -115.3]),
            b,
            b + if i == 0 { 1.8 } else { 0.95 },
        );
    }
    m.solid(Mat::Steel, rect([-60.5, -101.8, -58.8, -100.0]), b, b + 1.6);
    m.solid(Mat::Steel, rect([-49.0, -104.5, -48.3, -100.5]), b, b + 1.1);
    // Toilets and basins.
    for z in [-106.6, -107.4, -109.3, -110.1] {
        m.solid(Mat::Trim, rect([-75.2, z - 0.25, -74.6, z + 0.2]), b, b + 0.45);
    }
    for z in [-106.17, -108.93] {
        for x in [-72.4, -71.4] {
            m.solid(Mat::Stone, rect([x, z - 0.19, x + 0.5, z + 0.19]), b + 0.7, b + 0.85);
        }
    }
    // Dressing counters with mirrors.
    for (z0, z1) in [(-110.4, -106.3), (-116.0, -110.8)] {
        m.solid(Mat::OakFloor, rect([-60.3, z0, -59.8, z1]), b, b + 0.8);
        m.show(Mat::Glass, rect([-59.8, z0 + 0.1, -59.77, z1 - 0.1]), b + 1.0, b + 2.0);
    }
    // Stores.
    for (x, z) in [(-52.0, -114.5), (-50.5, -110.0), (-53.0, -108.0), (-57.0, -114.8)] {
        m.solid(Mat::Bark, rect([x - 0.6, z - 0.5, x + 0.6, z + 0.5]), b, b + 1.2);
    }
}

fn stairs(m: &mut Model) {
    let (s, b) = (STAGE, BASEMENT);
    let half = (s + b) / 2.0;
    let [x0, z0, x1, z1] = STAIR;
    let turn = x1 - 1.1;
    let [south, north] = [z0 + 0.6, z1 - 0.6];
    flight(
        m,
        Vec2::new(x0, north),
        Vec2::new(turn, north),
        1.15,
        (s, half),
        Mat::Concrete,
    );
    m.floor(rect([turn, z0, x1, z1]), half, 0.25, Mat::Concrete, Mat::Cream);
    flight(
        m,
        Vec2::new(turn, south),
        Vec2::new(x0, south),
        1.15,
        (half, b),
        Mat::Concrete,
    );
    let middle = (z0 + z1) / 2.0;
    rail(
        m,
        Mat::Metal,
        Vec2::new(x0, middle - 0.04),
        Vec2::new(turn, middle - 0.04),
        b,
        half,
    );
    rail(
        m,
        Mat::Metal,
        Vec2::new(x0, middle + 0.04),
        Vec2::new(turn, middle + 0.04),
        s,
        half,
    );
    // The six steps from the green room up into the pit.
    let [a, c] = [-66.9, -65.7];
    flight(
        m,
        Vec2::new(-66.3, -101.2),
        Vec2::new(-66.3, -99.6),
        1.2,
        (b, PIT),
        Mat::Concrete,
    );
    m.floor(rect([a, -99.6, c, -98.9]), PIT, 0.25, Mat::Concrete, Mat::Cream);
    for x in [a, c] {
        rail(m, Mat::Metal, Vec2::new(x, -101.2), Vec2::new(x, -99.6), b, PIT);
    }
}

fn lamps(m: &mut Model) {
    let mut light = |x: f32, y: f32, z: f32, lumens: f32, reach: f32| m.light(Vec2::new(x, z), y, lumens, reach);
    let low = BASEMENT + 2.8;
    for (x, z) in [
        (-66.5, -102.5),
        (-72.5, -102.5),
        (-72.5, -111.0),
        (-68.7, -110.0),
        (-62.5, -108.0),
        (-62.5, -113.0),
        (-54.0, -111.0),
        (-55.0, -102.0),
    ] {
        light(x, low, z, 40_000.0, 8.0);
    }
    light(-73.7, STAGE + 2.7, -106.0, 25_000.0, 5.0);
    light(-73.7, STAGE + 2.7, -111.0, 25_000.0, 5.0);
    light(XC, STAGE + 7.5, -103.0, 150_000.0, 16.0);
    light(XC, STAGE + 7.5, -109.0, 100_000.0, 14.0);
    light(-53.0, STAGE + 4.0, -113.0, 50_000.0, 10.0);
    light(XC, STAGE + 17.0, -107.0, 60_000.0, 14.0);
}

pub(super) fn draw(s: &mut Scene) {
    // The fly loft's brick, which the stage sees: bare inner faces of the walls.
    let (low, high) = (STAGE, 16.0);
    for (x, out) in [(WEST + 0.01, Vec3::X), (EAST - 0.01, Vec3::NEG_X)] {
        s.mat(Mat::RedBrick).quad(
            [
                Vec3::new(x, low, BACK),
                Vec3::new(x, low, -99.4),
                Vec3::new(x, high, -99.4),
                Vec3::new(x, high, BACK),
            ],
            out,
        );
    }
}

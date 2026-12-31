//! Draws the Fickling Building.

use super::*;

/// The joints across the panels.
const JOINTS: [f32; 3] = [4.1, 7.7, 11.1];
/// The offices: the height of each storey, and how many there are.
const STOREY: f32 = 3.85;
const STOREYS: usize = 11;
/// The end of the stair block on the north side, and of the open levels next to it.
const OPEN: (f32, f32) = (41.0, 76.0);

/// The four sides of the tower: right, seen from outside, and out.
fn sides() -> [(Vec3, Vec3); 4] {
    [Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z, Vec3::X].map(|out| (Vec3::Y.cross(out), out))
}

/// The ground's lowest point round the base, and some more, so that no wall ends above it.
fn foot() -> f32 {
    outline(BASE).iter().map(|&p| map::ground(p.into())).fold(0.0, f32::min) - 1.0
}

/// Upright grooves in a wall from `a` to `b`, and level joints. Outwards is as `outward` has it.
fn grooves(s: &mut Scene, a: Vec2, b: Vec2, (y0, y1): (f32, f32), every: f32, joints: &[f32]) {
    let (a, b) = (Vec3::new(a.x, 0.0, a.y), Vec3::new(b.x, 0.0, b.y));
    let (out, along, length) = (outward(a, b) * 0.03, (b - a).normalize(), a.distance(b));
    let count = (length / every).round();
    let mut line = |from: Vec3, to: Vec3, wide: Vec3| {
        s.mat(Mat::TowerWall).quad(
            [from - wide, to - wide, to + wide, from + wide].map(|p| p + out),
            out.normalize(),
        );
    };
    for i in 1..count as usize {
        let at = a + along * length * i as f32 / count;
        line(at + Vec3::Y * y0, at + Vec3::Y * y1, along * 0.025);
    }
    for &y in joints {
        line(a + Vec3::Y * y, b + Vec3::Y * y, Vec3::Y * 0.03);
    }
}

/// A slab along a ramp, from `low` to `high` above it.
fn sloping(s: &mut Scene, mat: Mat, [x0, z0, x1, z1]: [f32; 4], (y0, y1): (f32, f32), low: f32, high: f32) {
    let (from, to) = (Vec3::new((x0 + x1) / 2.0, y0, z0), Vec3::new((x0 + x1) / 2.0, y1, z1));
    let along = (to - from).normalize();
    let up = along.cross(Vec3::X).normalize();
    let up = if up.y < 0.0 { -up } else { up };
    s.mat(mat).tilted_block(
        (from + to) / 2.0 + up * (low + high) / 2.0,
        along,
        up,
        Vec3::new(from.distance(to), high - low, x1 - x0),
    );
}

/// Its large parts, which are also what is seen from afar.
pub(super) fn shell(s: &mut Scene) {
    let [x0, z0, x1, z1] = BASE;
    let foot = foot();
    // The shops, the wall behind the open levels, and the way in.
    s.fill(Mat::Concrete, SHOPS, foot, SOFFIT);
    s.fill(Mat::Concrete, [SHOPS[2], z0 + 0.3, x1, HOLES[0][1]], foot, SOFFIT);
    s.fill(Mat::Concrete, [SHOPS[2], HOLES[0][1], x1 - 0.3, LANE[1]], foot, 1.8);
    s.fill(Mat::Concrete, [LANE[2], HOLES[0][1], x1, z1], foot, SOFFIT);
    // Panels on both streets and round the stairs, and a plain wall towards the brick deck.
    s.fill(Mat::Trim, [x0, z1 - 0.3, x1, z1], SOFFIT, PARAPET);
    s.fill(Mat::Trim, [x0, z0, x0 + 0.3, z1 - 0.3], SOFFIT, PARAPET);
    s.fill(Mat::Trim, [x0 + 0.3, z0, OPEN.0, z0 + 0.3], SOFFIT, STAIRS_TOP);
    s.fill(
        Mat::Trim,
        [OPEN.0 - 0.3, z0 + 0.3, OPEN.0, STAIRS[3]],
        SOFFIT,
        STAIRS_TOP,
    );
    s.fill(Mat::Trim, [OPEN.1, z0, x1, z0 + 0.3], SOFFIT, PARAPET);
    s.fill(Mat::Stone, [x1 - 0.3, z0 + 0.3, x1, z1 - 0.3], SOFFIT, PARAPET);
    // The floors, and the ramps that come up through them.
    for (plan, low, high) in slabs() {
        s.fill(FLOORS, plan, low + COAT, high);
        s.fill(CEILINGS, plan, low, low + COAT);
    }
    for ([x0, z0, x1, z1], heights) in ramps() {
        sloping(s, RAMPS, [x0, z0, x1, z1], heights, -RAMP, 0.0);
    }
    for (plan, heights) in ramp_lines() {
        sloping(s, Mat::YellowPaint, plan, heights, 0.0, 0.01);
    }

    // The tower's legs, the beams on them, and its core.
    let at = |right: Vec3, out: Vec3, along: f32, deep: f32, y: f32| {
        Vec3::new(TOWER.x, y, TOWER.y) + right * along + out * deep
    };
    for leg in legs() {
        s.fill(Mat::Trim, post(leg, 1.1), DECK, 13.2);
    }
    for (right, out) in sides() {
        s.mat(Mat::Trim).block(
            at(right, out, 0.0, HALF - 0.5, 14.2),
            right,
            Vec3::new(FACE * 2.0, 2.0, 1.0),
        );
        // From the ends of that beam back to the next one's.
        s.mat(Mat::Trim).block(
            at(right, out, FACE - 0.5, (HALF + FACE) / 2.0 - 1.0, 14.2),
            right,
            Vec3::new(1.0, 2.0, HALF - FACE),
        );
        s.mat(Mat::Trim).block(
            at(right, out, 0.5 - FACE, (HALF + FACE) / 2.0 - 1.0, 14.2),
            right,
            Vec3::new(1.0, 2.0, HALF - FACE),
        );
    }
    s.fill(Mat::Stone, core(), LEVELS[0], OFFICES);
    let plan = tower();
    s.mat(Mat::Stone).sheet(&plan, OFFICES, false);
    s.mat(Mat::Stone).sheet(&plan, TOWER_TOP - 1.5, true);

    // Its faces: a frame of ribs and bands, with the windows set back in it.
    let bay = FACE * 2.0 / 9.0;
    for (side, (right, out)) in sides().into_iter().enumerate() {
        for i in 0..10 {
            let along = (bay * i as f32 - FACE).clamp(0.2 - FACE, FACE - 0.2);
            s.mat(Mat::Trim).block(
                at(right, out, along, HALF - 0.25, (OFFICES + TOWER_TOP) / 2.0),
                right,
                Vec3::new(0.4, TOWER_TOP - OFFICES, 0.5),
            );
        }
        for storey in 0..STOREYS {
            let y = OFFICES + STOREY * storey as f32;
            let top = if storey == STOREYS - 1 { TOWER_TOP } else { y + STOREY };
            s.mat(Mat::Trim).block(
                at(right, out, 0.0, HALF - 0.28, (y + 2.8 + top) / 2.0),
                right,
                Vec3::new(FACE * 2.0, top - y - 2.8, 0.36),
            );
            for i in 0..9 {
                let along = bay * (i as f32 + 0.5) - FACE;
                let lit = chance(IVec2::new(side as i32 * 16 + i, storey as i32), 577) < 0.2;
                let (u, v, middle) = (right * bay / 2.0, Vec3::Y, at(right, out, along, HALF - 0.4, y));
                s.mat(Mat::TowerWall).quad(
                    [middle - u, middle + u, middle + u + v * 0.7, middle - u + v * 0.7],
                    out,
                );
                s.mat(if lit { Mat::LitWindow } else { Mat::Glass }).quad(
                    [
                        middle - u + v * 0.7,
                        middle + u + v * 0.7,
                        middle + u + v * 2.8,
                        middle - u + v * 2.8,
                    ],
                    out,
                );
            }
        }
    }
    // The corners between the faces, and the inside of the wall round the roof.
    for (i, (a, b)) in edges(&plan).enumerate() {
        let out = outward(a, b);
        let mut wall = |y0: f32, y1: f32, out: Vec3| {
            s.mat(Mat::Trim).quad(
                [a + Vec3::Y * y0, b + Vec3::Y * y0, b + Vec3::Y * y1, a + Vec3::Y * y1],
                out,
            )
        };
        if i % 4 != 3 {
            wall(OFFICES, TOWER_TOP, out);
        }
        wall(TOWER_TOP - 1.5, TOWER_TOP, -out);
    }
    let (penthouse, top) = PENTHOUSE;
    s.fill(Mat::Stone, penthouse, TOWER_TOP - 1.5, top);

    // The bridge.
    s.fill(Mat::Stone, BRIDGE, 3.5, 4.4);
    s.fill(Mat::Stone, BRIDGE, 5.7, 6.3);
    s.fill(
        Mat::Bark,
        [BRIDGE[0] + 0.1, BRIDGE[1], BRIDGE[2] - 0.1, BRIDGE[3]],
        4.4,
        5.7,
    );
}

pub(super) fn contents(s: &mut Scene) {
    shell(s);
    street_level(s);
    base(s);
    north_side(s);
    parking(s);
    parking_roof(s);
    tower_details(s);
}

/// The covered walk, the shops and the drive lane.
fn street_level(s: &mut Scene) {
    let foot = foot();
    for at in columns() {
        s.fill(Mat::Stone, post(at, 0.9), foot, SOFFIT);
    }
    // Dark glass between metal posts, with doors here and there. The last part on Mulberry Street is concrete.
    let [x0, z0, _, z1] = SHOPS;
    let fronts = [
        (Vec3::new(x0, 0.0, z1), Vec3::X, Vec3::Z, 33.6),
        (Vec3::new(x0, 0.0, z1), Vec3::NEG_Z, Vec3::NEG_X, z1 - z0 - 2.4),
    ];
    for (side, (from, along, out, length)) in fronts.into_iter().enumerate() {
        let panes = (length / 1.6_f32).round() as usize;
        let wide = length / panes as f32;
        for i in 0..panes {
            let middle = from + along * wide * (i as f32 + 0.5) + out * 0.04;
            let ground = map::ground((middle + out).xz());
            let lit = chance(IVec2::new(i as i32 / 6, side as i32), 5770) < 0.4;
            let (low, high) = (ground + 0.15, SOFFIT - 0.35);
            s.mat(if lit { Mat::LitWindow } else { Mat::Glass }).block(
                middle.with_y((low + high) / 2.0),
                along,
                Vec3::new(wide, high - low, 0.06),
            );
            s.mat(Mat::Metal).block(
                (middle - along * wide / 2.0).with_y((ground + SOFFIT) / 2.0),
                along,
                Vec3::new(0.09, SOFFIT - ground, 0.16),
            );
            s.mat(Mat::Metal)
                .block(middle.with_y(ground + 2.2), along, Vec3::new(wide, 0.08, 0.14));
            if i % 6 == 3 {
                // A door: its frame and its handle.
                s.mat(Mat::Metal)
                    .block(middle.with_y(ground + 0.12), along, Vec3::new(wide, 0.24, 0.12));
                s.mat(Mat::Steel).block(
                    (middle + along * wide * 0.35 + out * 0.08).with_y(ground + 1.05),
                    along,
                    Vec3::new(0.04, 0.5, 0.05),
                );
            }
        }
        s.mat(Mat::Metal).block(
            (from + along * length / 2.0 + out * 0.04).with_y(SOFFIT - 0.18),
            along,
            Vec3::new(length, 0.36, 0.12),
        );
    }

    // The booth in the drive lane, under a small roof, and the lamps over the lane.
    let [x0, z0, x1, z1] = BOOTH;
    let ground = map::ground(vec2(x1, z1));
    s.fill(Mat::RedBrick, BOOTH, ground - 0.5, ground + 0.9);
    s.fill(
        Mat::Glass,
        [x0 + 0.05, z0 + 0.05, x1 - 0.05, z1 - 0.05],
        ground + 0.9,
        ground + 2.2,
    );
    for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] {
        s.fill(Mat::Putty, post(vec2(x, z), 0.12), ground, ground + 2.2);
    }
    s.fill(
        Mat::Copper,
        [x0 - 0.3, z0 - 0.3, x1 + 0.3, z1 + 0.3],
        ground + 2.2,
        ground + 2.4,
    );
    s.fill(Mat::Orange, [76.4, -62.6, 76.8, -62.1], ground, ground + 1.2);
    // Its island and the kerbs are yellow, and so are the marks on the hump to the left of it.
    s.fill(
        Mat::YellowPaint,
        [x0 - 0.1, z0 - 2.2, x1 + 0.1, z1 + 0.5],
        ground - 0.3,
        ground + 0.15,
    );
    for (x0, x1) in [(LANE[0], LANE[0] + 0.15), (LANE[2] - 0.15, LANE[2])] {
        s.fill(
            Mat::YellowPaint,
            [x0, -63.0, x1, LANE[3] + 0.5],
            ground - 0.3,
            ground + 0.15,
        );
    }
    let hump = [LANE[0] + 0.15, -59.6, x0 - 0.1, -59.2];
    s.fill(Mat::Rubber, hump, ground - 0.3, ground + 0.06);
    for i in 0..5 {
        let x = hump[0] + 0.1 + 0.34 * i as f32;
        s.fill(
            Mat::YellowPaint,
            [x, hump[1], x + 0.16, hump[3]],
            ground - 0.3,
            ground + 0.065,
        );
    }
    // The wall on the left is brick. The lamps go up with the ramp.
    s.fill(
        Mat::RedBrick,
        [LANE[0], HOLES[0][1], LANE[0] + 0.05, LANE[3] - 0.3],
        foot,
        SOFFIT,
    );
    for i in 0..3 {
        let z = -61.0 - 6.5 * i as f32;
        s.fill(
            Mat::LitGlass,
            [76.4, z - 0.6, 76.6, z + 0.6],
            SOFFIT - 0.06,
            SOFFIT - 0.01,
        );
    }
    let sign = Vec3::new(75.6, 3.35, BASE[3] + 0.06);
    s.letters(Mat::Maroon, "P A R K I N G", sign, Vec3::X, Vec3::Z, 0.09);

    // The terrace with its rail, the steps next to it, and the rail at the corner.
    let [x0, z0, x1, z1] = TERRACE;
    let level = map::ground(vec2(SHOPS[0], STEPS[3])).max(map::ground(vec2(x0, z0)) + 0.7);
    s.fill(Mat::RedPaver, TERRACE, foot, level);
    let [_, sz0, _, sz1] = STEPS;
    for i in 0..4 {
        let part = i as f32 / 4.0;
        s.fill(
            Mat::RedPaver,
            [x0 + 0.35 * i as f32, sz0, x1, sz1],
            foot,
            level - 0.7 * (0.75 - part),
        );
    }
    rail(s, vec2(x0 + 0.1, z1), vec2(x0 + 0.1, z0 + 0.8), level);
    rail(s, vec2(x0 + 0.1, z1 - 0.1), vec2(x0 + 1.4, z1 - 0.1), level);
    rail(
        s,
        vec2(RAIL[0], RAIL[1]),
        vec2(RAIL[2], RAIL[1]),
        map::ground(vec2(38.0, -57.0)),
    );

    for at in TREES {
        let base = on_ground(at.into());
        s.mat(Mat::Bark)
            .block(base + Vec3::Y * 0.9, Vec3::X, Vec3::new(0.14, 1.8, 0.14));
        s.mat(Mat::DarkLeaf)
            .tuft(base + Vec3::Y * 2.6, Vec3::new(1.4, 1.3, 1.4));
    }
}

/// A white handrail with a post every metre and a half.
fn rail(s: &mut Scene, a: Vec2, b: Vec2, ground: f32) {
    let (a, b) = (Vec3::new(a.x, ground, a.y), Vec3::new(b.x, ground, b.y));
    let (along, length) = ((b - a).normalize(), a.distance(b));
    s.mat(Mat::Trim)
        .block((a + b) / 2.0 + Vec3::Y * 0.95, along, Vec3::new(length, 0.06, 0.06));
    let count = (length / 1.5).ceil();
    for i in 0..=count as usize {
        s.mat(Mat::Trim).block(
            a + along * length * i as f32 / count + Vec3::Y * 0.47,
            along,
            Vec3::new(0.05, 0.94, 0.05),
        );
    }
}

/// The ribbed panels of the parking levels.
fn base(s: &mut Scene) {
    let [x0, z0, x1, z1] = BASE;
    grooves(s, vec2(x1, z1), vec2(x0, z1), (SOFFIT, PARAPET), 0.6, &JOINTS);
    grooves(s, vec2(x0, z1), vec2(x0, z0), (SOFFIT, PARAPET), 0.6, &JOINTS);
    grooves(s, vec2(x0, z0), vec2(OPEN.0, z0), (SOFFIT, PARAPET + 0.4), 0.6, &JOINTS);
}

/// The side towards the bridge, where the parking levels are open.
fn north_side(s: &mut Scene) {
    let [_, z0, x1, _] = BASE;
    let foot = foot();
    s.fill(Mat::Stone, [SHOPS[0], z0 + 0.1, x1, z0 + 0.4], foot, LEVELS[0]);
    for i in 0..6 {
        let x = 33.4 + 9.2 * i as f32;
        s.fill(Mat::Stone, [x - 0.45, z0 - 0.25, x + 0.45, z0 + 0.4], foot, SOFFIT);
    }
    // A window and a louvre in the stair block.
    s.fill(Mat::Bark, [36.0, z0 - 0.05, 38.6, z0], 8.5, 10.5);
    s.fill(Mat::Trim, [37.26, z0 - 0.09, 37.34, z0], 8.5, 10.5);
    s.fill(Mat::Charcoal, [36.0, z0 - 0.05, 38.6, z0], 4.7, 6.9);
    for i in 0..9 {
        s.fill(
            Mat::Stone,
            [36.0, z0 - 0.12, 38.6, z0],
            4.78 + 0.24 * i as f32,
            4.88 + 0.24 * i as f32,
        );
    }
    // Upright fins in front of the open levels, with rails behind them.
    let count = (OPEN.1 - OPEN.0).round() as usize;
    for i in 0..count {
        let x = OPEN.0 + 0.5 + i as f32;
        s.fill(Mat::Trim, [x - 0.07, z0 - 0.4, x + 0.07, z0], 3.0, PARAPET);
    }
    for y in [3.95, 4.45, 7.65, 8.15, 11.45, 11.95] {
        s.fill(Mat::Trim, [OPEN.0, z0, OPEN.1, z0 + 0.06], y - 0.04, y + 0.04);
    }
    s.fill(Mat::Stone, [OPEN.0, z0, OPEN.1, z0 + 0.3], DECK - 0.5, DECK);
    s.fill(Mat::Stone, [OPEN.0, z0, OPEN.1, z0 + 0.3], LEVELS[1] - 0.5, LEVELS[1]);
    // Uprights between the windows of the bridge, on both sides.
    for i in 0..=6 {
        let z = (BRIDGE[1] + 2.0 * i as f32).min(BRIDGE[3] - 0.15);
        s.fill(Mat::Stone, [BRIDGE[0], z, BRIDGE[2], z + 0.15], 4.4, 5.7);
    }
}

/// What stands on the parking levels, and the low walls along the ramps.
fn parking(s: &mut Scene) {
    for at in inner_columns() {
        s.fill(COLUMNS, post(at, 0.8), LEVELS[0], DECK - 0.5);
    }
    for (plan, y) in RAILS {
        s.fill(COLUMNS, plan, y - 0.5, y + RAIL_HEIGHT);
    }
    for (plan, heights) in ramp_sides() {
        sloping(s, COLUMNS, plan, heights, -RAMP, RAIL_HEIGHT);
    }
    // The stairs' inner wall and their door, and the lifts.
    let [x0, _, x1, z1] = STAIRS;
    let [_, _, east, _] = core();
    s.fill(Mat::Stone, [x0 + 0.3, z1 - 0.3, x1, z1], LEVELS[0], DECK - 0.5);
    for y in LEVELS {
        s.fill(Mat::Maroon, [38.6, z1, 39.6, z1 + 0.04], y, y + 2.1);
    }
    for y in [LEVELS[0], LEVELS[1], DECK] {
        for z in [TOWER.y - 1.5, TOWER.y + 1.5] {
            s.fill(Mat::Metal, [east, z - 0.65, east + 0.03, z + 0.65], y, y + 2.25);
            for side in [-0.27, 0.27] {
                s.fill(
                    Mat::Steel,
                    [east, z + side - 0.26, east + 0.05, z + side + 0.26],
                    y,
                    y + 2.1,
                );
            }
        }
    }
    // Lamps under each ceiling, but not where a ramp goes through it.
    for (hole, ceiling) in [(HOLES[1], LEVELS[1] - 0.5), (HOLES[2], DECK - 0.5)] {
        for (i, j) in (0..5).flat_map(|i| (0..6).map(move |j| (i, j))) {
            let at = vec2(38.4 + 9.2 * i as f32, -106.0 + 8.5 * j as f32);
            if ![hole, core()].iter().any(|area| near_box(area, at, 0.8)) {
                s.fill(
                    Mat::LitGlass,
                    [at.x - 0.6, at.y - 0.07, at.x + 0.6, at.y + 0.07],
                    ceiling - 0.07,
                    ceiling - 0.01,
                );
            }
        }
    }
    for (at, heading, _) in stalls().filter(|(at, ..)| at.y < DECK) {
        for side in [-1.4, 1.4] {
            let line = if heading % 180.0 == 0.0 {
                [at.x + side - 0.05, at.z - 2.4, at.x + side + 0.05, at.z + 2.4]
            } else {
                [at.x - 2.4, at.z + side - 0.05, at.x + 2.4, at.z + side + 0.05]
            };
            s.fill(Mat::WhitePaint, line, at.y, at.y + 0.01);
        }
    }
    for (at, heading) in cars() {
        s.car_on(at, Vec3::Y, heading);
    }
}

/// What stands on the parking roof, round the tower.
fn parking_roof(s: &mut Scene) {
    let [_, z0, x1, _] = BASE;
    s.fill(Mat::Stone, RAMP_END, DECK - 0.5, PARAPET);
    let [machines @ .., (shed, height)] = ON_ROOF;
    for ([x0, z0, x1, z1], height) in machines {
        s.fill(Mat::PaintGrey, [x0, z0, x1, z1], DECK, DECK + height);
        s.fill(
            Mat::Metal,
            [x0 + 0.3, z0 + 0.4, x1 - 0.3, z1 - 0.4],
            DECK + height,
            DECK + height + 0.1,
        );
    }
    s.fill(Mat::Trim, shed, DECK, DECK + height);
    for i in 0..14 {
        let x = 41.2 + 2.75 * i as f32;
        s.fill(
            Mat::WhitePaint,
            [x - 0.05, z0 + 0.6, x + 0.05, z0 + 5.8],
            DECK,
            DECK + 0.03,
        );
    }
    for i in 0..5 {
        let z = -58.5 - 2.75 * i as f32;
        s.fill(
            Mat::WhitePaint,
            [x1 - 5.8, z - 0.05, x1 - 0.5, z + 0.05],
            DECK,
            DECK + 0.03,
        );
    }
}

/// The signs, the corners and the fans of the tower.
fn tower_details(s: &mut Scene) {
    let centre = Vec3::new(TOWER.x, 0.0, TOWER.y);
    for (right, out) in sides() {
        s.letters(
            Mat::RedCloth,
            "RIVER RAFTER REALTY",
            centre + out * (HALF + 0.08) + Vec3::Y * 59.1,
            right,
            out,
            0.23,
        );
        // An upright in the middle of each window.
        for i in 0..9 {
            let along = FACE * 2.0 / 9.0 * (i as f32 - 4.0);
            let middle =
                centre + right * along + out * (HALF - 0.38) + Vec3::Y * (OFFICES + STOREY * STOREYS as f32 / 2.0);
            s.mat(Mat::Metal)
                .block(middle, right, Vec3::new(0.06, STOREY * STOREYS as f32, 0.06));
        }
    }
    let joints: Vec<f32> = (0..STOREYS)
        .flat_map(|n| [2.8, 3.85].map(|y| OFFICES + STOREY * n as f32 + y))
        .collect();
    for (i, (a, b)) in edges(&tower()).enumerate() {
        if i % 4 != 3 {
            grooves(s, a.xz(), b.xz(), (OFFICES, TOWER_TOP), 0.55, &joints);
        }
    }
    let ([_, _, x1, _], top) = PENTHOUSE;
    for z in [-80.0, -74.5] {
        s.fill(Mat::Stone, [x1 - 5.2, z - 2.4, x1 - 0.4, z + 2.4], top, top + 0.3);
        s.fill(
            Mat::Metal,
            [x1 - 4.6, z - 1.8, x1 - 1.0, z + 1.8],
            top + 0.3,
            top + 0.36,
        );
    }
}

/// The floor of the covered walk, the forecourt and the lane.
pub(super) fn ground(s: &mut Scene, tile: IVec2) {
    for (mat, [x0, z0, x1, z1]) in [
        (Mat::RedPaver, [32.9, SHOPS[3], 73.6, -50.8]),
        (Mat::RedPaver, [32.9, SHOPS[1], SHOPS[0], SHOPS[3]]),
        (Mat::Asphalt, LANE),
    ] {
        s.paint_in(tile, mat, &rect(x0, z0, x1, z1), 3);
    }
}

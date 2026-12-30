//! Lays out the amphitheater: bowl, stage, roof, seats, lawn, suites, the buildings behind and the gates.

use glam::{Vec2, Vec3};

use crate::{
    batch::contains,
    city::{
        Mat,
        world::kit::{Model, Slab},
    },
};

/// The point that the rows of seats are drawn round, on the stage.
pub const MIDDLE: Vec2 = Vec2::new(-3385.0, 5143.0);
/// The floor of the pit, the foot of the lawn's crest, and the top of it.
pub const PIT: f32 = -1.3;
const CREST: f32 = 1.9;
const STAGE: f32 = 0.1;
const DECK: f32 = 4.0;
/// How far the bowl reaches, and the parts of it that have seats and lawn.
const BOWL: f32 = 66.0;
const SEATS: (f32, f32) = (148.0, 258.0);

fn polar(r: f32, angle: f32) -> Vec2 {
    MIDDLE + Vec2::from_angle(angle.to_radians()) * r
}

/// The part of a ring between two radii and two angles, as a four-sided outline.
fn sector(r0: f32, r1: f32, a0: f32, a1: f32) -> Vec<[f32; 2]> {
    [polar(r0, a0), polar(r1, a0), polar(r1, a1), polar(r0, a1)]
        .map(Into::into)
        .to_vec()
}

/// Cuts a span of angles into steps of at most `most` degrees.
fn steps(a0: f32, a1: f32, most: f32) -> impl Iterator<Item = (f32, f32)> {
    let count = ((a1 - a0) / most).ceil().max(1.0);
    let each = (a1 - a0) / count;
    (0..count as i32).map(move |i| (a0 + each * i as f32, a0 + each * (i + 1) as f32))
}

/// The bowl, whose ground is cut away.
pub fn bowl() -> Vec<[f32; 2]> {
    (0..36).map(|i| polar(BOWL, i as f32 * 10.0).into()).collect()
}

/// A sloping sector of floor: `y0` at `r0`, and `y1` at `r1`.
#[allow(clippy::too_many_arguments)]
fn terrace(m: &mut Model, r0: f32, r1: f32, (a0, a1): (f32, f32), (y0, y1): (f32, f32), thick: f32, top: Mat) {
    for (a0, a1) in steps(a0, a1, 8.0) {
        let out = Vec2::from_angle(((a0 + a1) / 2.0).to_radians());
        // The plane through the middle of both arcs' chords.
        let half = ((a1 - a0) / 2.0).to_radians().cos();
        let near = MIDDLE + out * r0 * half;
        let slope = out * (y1 - y0) / ((r1 - r0) * half);
        m.slabs.push(Slab {
            plan: sector(r0, r1, a0, a1),
            at: Vec3::new(near.x, y0, near.y),
            slope,
            thick,
            top,
            under: Mat::Concrete,
        });
    }
}

/// The height of the seating at a radius.
fn seating(r: f32) -> f32 {
    PIT + (CREST - PIT) * ((r - 45.0) / 17.0).clamp(0.0, 1.0)
}

/// Rows of seats between two radii, in sections with aisles between them.
fn rows(m: &mut Model, radii: (f32, f32), apart: f32, sections: &[(f32, f32)], mat: Mat) {
    let mut r = radii.0;
    while r <= radii.1 {
        for &(a0, a1) in sections {
            for (a0, a1) in steps(a0, a1, 5.0) {
                let y = seating(r);
                // The seat, and its back towards the lawn.
                m.solid(mat, sector(r, r + 0.4, a0, a1), y - 0.1, y + 0.46);
                m.show(mat, sector(r + 0.34, r + 0.42, a0, a1), y + 0.46, y + 0.9);
            }
        }
        r += apart;
    }
}

/// Words that face the stage, at a radius and an angle.
fn sign(m: &mut Model, text: &str, r: f32, angle: f32, y: f32, pixel: f32) {
    let out = -Vec2::from_angle(angle.to_radians());
    m.sign(text, Mat::LitSign, polar(r, angle), y, out, pixel);
}

fn bowl_and_lawn(m: &mut Model) {
    m.floor(bowl(), PIT, 0.3, Mat::Concrete, Mat::Concrete);
    let (first, last) = SEATS;
    terrace(m, 45.0, 62.0, (first, last), (PIT, CREST), 0.4, Mat::Concrete);
    terrace(m, 62.0, BOWL, (first, last), (CREST, CREST), 3.2, Mat::Concrete);
    // Seven sections, with an aisle between each and at both ends.
    let sections: Vec<(f32, f32)> = (0..7)
        .map(|i| {
            let each = (last - first) / 7.0;
            (first + each * i as f32 + 1.2, first + each * (i + 1) as f32 - 1.2)
        })
        .collect();
    rows(m, (47.0, 60.6), 1.35, &sections, Mat::Charcoal);
    for (i, &(a0, a1)) in sections.iter().enumerate() {
        sign(m, &format!("{}", 207 - i), 61.8, (a0 + a1) / 2.0, CREST + 0.3, 0.05);
    }
    // The boxes and the lower sections, then the folding chairs of the pit, all on the flat.
    let low: Vec<(f32, f32)> = sections
        .iter()
        .filter(|s| !(s.0 < 203.0 && s.1 > 203.0))
        .copied()
        .collect();
    rows(m, (33.0, 43.0), 1.5, &low, Mat::DarkCloth);
    rows(
        m,
        (21.0, 29.0),
        1.6,
        &[
            (162.0, 175.0),
            (179.0, 192.0),
            (196.0, 210.0),
            (214.0, 227.0),
            (231.0, 244.0),
        ],
        Mat::PaintGrey,
    );
    // The mix platform in the middle.
    m.solid(Mat::Charcoal, sector(34.0, 41.0, 199.0, 207.0), PIT, PIT + 1.1);

    // The lawn falls from the crest to the concourse, with two walks across it.
    let lawn = [(150.0, 179.0), (183.0, 213.0), (217.0, 256.0)];
    for span in lawn {
        terrace(m, BOWL, 96.0, span, (CREST, 0.4), 2.4, Mat::Lawn);
        terrace(m, 96.0, 101.0, span, (0.4, -0.05), 0.7, Mat::Lawn);
    }
    for span in [(179.0, 183.0), (213.0, 217.0)] {
        terrace(m, BOWL, 96.0, span, (CREST, 0.4), 2.4, Mat::Concrete);
        terrace(m, 96.0, 101.0, span, (0.4, -0.05), 0.7, Mat::Concrete);
    }
    for angle in [164.0, 197.0, 236.0] {
        sign(m, "LAWN", BOWL + 0.1, angle, CREST + 0.6, 0.07);
    }

    // A wall holds the ground back round the rest of the bowl, open at the two ways down.
    let ways = [112.0, 282.0];
    for (a0, a1) in steps(SEATS.1, SEATS.0 + 360.0, 6.0) {
        if !ways
            .iter()
            .any(|w| (a0..a1).contains(w) || (a0..a1).contains(&(w + 360.0)))
        {
            m.solid(Mat::Concrete, sector(BOWL - 0.3, BOWL, a0, a1), PIT, 0.9);
        }
    }
    for angle in ways {
        m.ramp(
            polar(BOWL - 16.0, angle),
            polar(BOWL, angle),
            7.6,
            PIT,
            0.0,
            0.3,
            Mat::Concrete,
            Mat::Concrete,
        );
    }
}

/// A point of the aerial photo that the outlines were traced on, at 0.14 m a pixel.
fn traced(x: f32, y: f32) -> [f32; 2] {
    [-3520.0 + x * 0.14, 5020.0 + y * 0.14]
}

fn outline(points: &[(f32, f32)]) -> Vec<[f32; 2]> {
    points.iter().map(|&(x, y)| traced(x, y)).collect()
}

const ROOF: [(f32, f32); 7] = [
    (895.0, 522.0),
    (955.0, 608.0),
    (1108.0, 828.0),
    (1020.0, 1048.0),
    (650.0, 1105.0),
    (615.0, 918.0),
    (735.0, 635.0),
];
const ROOF_HEIGHT: f32 = 15.0;

fn stage_and_roof(m: &mut Model) {
    // The stage, a little below the middle of the arcs, 22 m wide and 18 deep, with steps at its north side.
    let stage = |x0: f32, z0: f32, x1: f32, z1: f32| {
        [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
            .map(|(x, z)| [MIDDLE.x + x, MIDDLE.y + z])
            .to_vec()
    };
    m.floor(
        stage(-6.0, -11.0, 12.0, 11.0),
        STAGE,
        STAGE - PIT,
        Mat::OakFloor,
        Mat::Charcoal,
    );
    m.ramp(
        MIDDLE + Vec2::new(3.0, -16.0),
        MIDDLE + Vec2::new(3.0, -11.0),
        2.4,
        PIT,
        STAGE,
        0.3,
        Mat::Charcoal,
        Mat::Charcoal,
    );
    // The black house round the back and sides of the stage.
    m.solid(Mat::Charcoal, stage(12.0, -13.0, 13.0, 13.0), PIT, 11.0);
    for z in [-13.0, 11.0] {
        m.solid(Mat::Charcoal, stage(4.0, z, 12.0, z + 2.0), PIT, 11.0);
    }
    // The band's things, and the screens beside the stage.
    for (x, z) in [(6.0, -5.0), (7.0, 0.0), (6.0, 5.0), (1.0, -7.0), (1.0, 7.0)] {
        m.solid(Mat::Charcoal, stage(x, z - 0.6, x + 1.2, z + 0.6), STAGE, STAGE + 1.0);
    }
    for z in [-19.0, 15.0] {
        m.show(Mat::LitGlass, stage(1.0, z, 1.4, z + 4.0), 5.0, 8.0);
        m.solid(Mat::Steel, stage(1.4, z + 1.8, 1.8, z + 2.2), PIT, 9.0);
    }
    // The truss of lamps over the front of the stage.
    for x in [-5.0, 2.0, 9.0] {
        m.show(Mat::Steel, stage(x, -12.0, x + 0.4, 12.0), 10.4, 10.9);
        for z in -5..=5 {
            m.show(
                Mat::SignGlow,
                stage(x, z as f32 * 2.0 - 0.2, x + 0.4, z as f32 * 2.0 + 0.2),
                10.2,
                10.4,
            );
        }
    }
    for x in [-4.0, 6.0] {
        for z in [-6.0, 6.0] {
            m.light(MIDDLE + Vec2::new(x, z), 9.0, 500_000.0, 24.0);
        }
    }

    // The folded roof, in stripes, on steel legs.
    let roof = outline(&ROOF);
    m.show(Mat::Roof, roof.clone(), ROOF_HEIGHT - 0.4, ROOF_HEIGHT);
    for angle in [165.0, 188.0, 211.0, 234.0] {
        let along = Vec2::from_angle(f32::to_radians(angle));
        let end = (1..80)
            .map(|r| MIDDLE + along * r as f32)
            .take_while(|p| contains(&roof, *p))
            .last()
            .unwrap_or(MIDDLE);
        m.show(
            Mat::PaintGrey,
            Model::band(MIDDLE, end, 1.6),
            ROOF_HEIGHT,
            ROOF_HEIGHT + 0.5,
        );
        m.show(
            Mat::Steel,
            Model::band(MIDDLE, end, 0.3),
            ROOF_HEIGHT - 1.4,
            ROOF_HEIGHT - 1.1,
        );
    }
    for &(x, y) in &ROOF {
        // A little in from the corner, standing on the floor that is there.
        let corner = Vec2::from(traced(x, y));
        let p = corner + (MIDDLE - corner).normalize() * 1.0;
        for side in [Vec2::X, -Vec2::X] {
            let foot = p + side * 0.9;
            m.solid(
                Mat::Steel,
                Model::band(foot - Vec2::Y * 0.2, foot + Vec2::Y * 0.2, 0.4),
                PIT,
                ROOF_HEIGHT - 0.4,
            );
        }
        for low in [3.0, 6.5, 10.0, 13.0] {
            m.show(
                Mat::Steel,
                Model::band(p - Vec2::X * 0.9, p + Vec2::X * 0.9, 0.15),
                low,
                low + 0.2,
            );
        }
    }
    let out = Vec2::NEG_X;
    m.sign(
        "ATRIUM HEALTH AMPHITHEATER",
        Mat::LitSign,
        MIDDLE + Vec2::new(3.9, 0.0),
        12.6,
        out,
        0.2,
    );
}

/// The suite building at the back of the lawn: rooms for food and restrooms below, and nine suites above.
fn suites(m: &mut Model) {
    let (first, last) = (179.0, 228.0);
    let (near, far) = (97.0, 109.0);
    for (i, (a0, a1)) in (0..).zip(steps(first, last, 7.0)) {
        let middle = (a0 + a1) / 2.0;
        // Below: a wall on each side with a door to the outside, and a counter towards the lawn.
        m.wall(
            Mat::Trim,
            polar(far, a0),
            polar(far, a1),
            0.3,
            -0.5,
            DECK - 0.4,
            &[[4.0, 6.4, -0.5, 2.4]],
        );
        m.wall(
            Mat::Trim,
            polar(near, a0),
            polar(near, a1),
            0.3,
            -0.5,
            DECK - 0.4,
            &[[2.0, 8.0, 1.1, 2.4]],
        );
        m.wall(Mat::Trim, polar(near, a0), polar(far, a0), 0.2, -0.5, DECK - 0.4, &[]);
        m.solid(
            Mat::Pine,
            sector(near + 0.3, near + 0.9, a0 + 1.0, a1 - 1.0),
            -0.5,
            1.05,
        );
        let name = [
            "RESTROOMS",
            "GRAB & GO",
            "BEER & WINE",
            "BBQ",
            "RESTROOMS",
            "MERCH",
            "GRAB & GO",
        ][i % 7];
        m.sign(
            name,
            Mat::LitSign,
            polar(far + 0.3, middle),
            2.9,
            Vec2::from_angle(f32::to_radians(middle)),
            0.05,
        );
        sign(m, name, near - 0.3, middle, 2.9, 0.05);
        m.light(polar(103.0, middle), 2.9, 120_000.0, 11.0);
    }
    m.wall(
        Mat::Trim,
        polar(near, last),
        polar(far, last),
        0.2,
        -0.5,
        DECK - 0.4,
        &[],
    );
    // Above: the deck, its rail, the walls between the suites, and the roof.
    for (a0, a1) in steps(first, last, 49.0 / 9.0) {
        let i = ((a0 - first) / (49.0 / 9.0)).round() as i32;
        let middle = (a0 + a1) / 2.0;
        m.floor(sector(near - 2.0, far, a0, a1), DECK, 0.4, Mat::OakFloor, Mat::Trim);
        m.solid(
            Mat::Charcoal,
            sector(near - 2.0, near - 1.9, a0, a1),
            DECK + 1.0,
            DECK + 1.1,
        );
        for k in 0..=8 {
            let a = a0 + (a1 - a0) * k as f32 / 8.0;
            m.show(
                Mat::Charcoal,
                sector(near - 1.99, near - 1.91, a, a + 0.03),
                DECK,
                DECK + 1.0,
            );
        }
        // The front of each suite is open glass doors, and the back a corridor behind a wall.
        m.wall(
            Mat::Stucco,
            polar(104.0, a0),
            polar(104.0, a1),
            0.2,
            DECK,
            7.2,
            &[[3.0, 4.6, DECK - 0.1, DECK + 2.3]],
        );
        m.wall(
            Mat::Stucco,
            polar(near + 0.5, a0),
            polar(104.0, a0),
            0.15,
            DECK,
            7.2,
            &[],
        );
        m.wall(Mat::Trim, polar(far, a0), polar(far, a1), 0.3, DECK - 0.4, 7.2, &[]);
        m.solid(
            Mat::Pine,
            sector(101.5, 102.3, middle - 0.5, middle + 0.5),
            DECK,
            DECK + 1.0,
        );
        sign(m, &format!("SUITE {}", 9 - i), near + 0.4, middle, 6.7, 0.05);
        m.show(Mat::Roof, sector(near - 1.0, far + 0.5, a0, a1), 7.2, 7.6);
        m.light(polar(101.0, middle), 6.6, 100_000.0, 10.0);
        m.light(polar(106.5, middle), 6.6, 60_000.0, 8.0);
    }
    for angle in [first, last] {
        m.solid(
            Mat::Charcoal,
            Model::band(polar(near - 2.0, angle), polar(near + 0.5, angle), 0.1),
            DECK + 1.0,
            DECK + 1.1,
        );
    }
    // A flight up at each end, to the corridor.
    for (foot, head) in [(first - 8.0, first), (last + 8.0, last)] {
        m.ramp(
            polar(106.5, foot),
            polar(106.5, head),
            4.0,
            0.0,
            DECK,
            0.3,
            Mat::PaintGrey,
            Mat::Trim,
        );
        let side = Vec2::from_angle(f32::to_radians(head)) * 2.0;
        for side in [side, -side] {
            for i in 0..10 {
                let [a, b] = [i, i + 1].map(|i| polar(106.5, foot).lerp(polar(106.5, head), i as f32 / 10.0) + side);
                let y = DECK * i as f32 / 10.0;
                m.solid(Mat::Charcoal, Model::band(a, b, 0.1), y + 0.8, y + 1.4);
            }
        }
    }
}

/// A flat-roofed building behind the stage or beside the plaza.
struct Block {
    points: &'static [(f32, f32)],
    floor: f32,
    top: f32,
    /// The walls with doors, by the corner that each starts at.
    doors: &'static [usize],
    name: &'static str,
}

/// The long wing north of the stage, the dressing rooms behind it, and the long wing south of the plaza.
const BLOCKS: [Block; 3] = [
    Block {
        points: &[(972.0, 227.0), (1032.0, 212.0), (1105.0, 455.0), (1042.0, 468.0)],
        floor: 0.0,
        top: 4.4,
        doors: &[1, 3],
        name: "RESTROOMS",
    },
    Block {
        points: &[
            (1045.0, 625.0),
            (1165.0, 590.0),
            (1205.0, 715.0),
            (1100.0, 960.0),
            (1045.0, 1105.0),
            (935.0, 1250.0),
            (890.0, 1215.0),
            (850.0, 1130.0),
            (1025.0, 1055.0),
            (1110.0, 830.0),
        ],
        floor: PIT,
        top: 4.2,
        doors: &[1, 6, 8],
        name: "ARTISTS",
    },
    Block {
        points: &[
            (570.0, 1515.0),
            (762.0, 1340.0),
            (810.0, 1402.0),
            (575.0, 1665.0),
            (537.0, 1660.0),
        ],
        floor: 0.0,
        top: 4.4,
        doors: &[0, 2],
        name: "GRAB & GO",
    },
];

fn blocks(m: &mut Model) {
    for block in &BLOCKS {
        let corners: Vec<Vec2> = block.points.iter().map(|&(x, y)| traced(x, y).into()).collect();
        let middle = corners.iter().sum::<Vec2>() / corners.len() as f32;
        for (i, &a) in corners.iter().enumerate() {
            let b = corners[(i + 1) % corners.len()];
            let length = a.distance(b);
            let mut gaps = Vec::new();
            if block.doors.contains(&i) {
                let count = (length / 14.0).ceil();
                for k in 0..count as i32 {
                    let s = length * (k as f32 + 0.5) / count;
                    gaps.push([s - 1.2, s + 1.2, block.floor - 0.6, block.floor + 2.5]);
                }
                let along = (b - a) / length;
                let mut out = along.perp();
                if contains(
                    &corners.iter().map(|&p| p.into()).collect::<Vec<_>>(),
                    (a + b) / 2.0 + out,
                ) {
                    out = -out;
                }
                m.sign(
                    block.name,
                    Mat::LitSign,
                    (a + b) / 2.0 + out * 0.2,
                    block.floor + 3.1,
                    out,
                    0.07,
                );
            }
            m.wall(Mat::Charcoal, a, b, 0.3, block.floor - 0.5, block.top, &gaps);
        }
        m.show(
            Mat::Roof,
            corners.iter().map(|&p| p.into()).collect(),
            block.top,
            block.top + 0.3,
        );
        m.light(middle, block.floor + 3.4, 200_000.0, 18.0);
        m.light(corners[0].lerp(middle, 0.4), block.floor + 3.4, 150_000.0, 14.0);
    }
}

/// Gates of steel posts and a beam, and lamps on poles over the plazas and walks.
fn gates_and_lamps(m: &mut Model) {
    for (from, to) in [((318.0, 1385.0), (462.0, 1512.0)), ((180.0, 478.0), (132.0, 600.0))] {
        let (a, b) = (Vec2::from(traced(from.0, from.1)), Vec2::from(traced(to.0, to.1)));
        let count = (a.distance(b) / 3.0).floor() as i32;
        for i in 0..=count {
            let p = a.lerp(b, i as f32 / count as f32);
            m.solid(
                Mat::Steel,
                Model::band(p - Vec2::X * 0.15, p + Vec2::X * 0.15, 0.3),
                -0.3,
                4.2,
            );
        }
        m.show(Mat::Charcoal, Model::band(a, b, 0.8), 4.2, 5.2);
        let mut out = (b - a).normalize().perp();
        if (MIDDLE - a).dot(out) > 0.0 {
            out = -out;
        }
        m.sign("MAIN GATE", Mat::LitSign, (a + b) / 2.0 + out * 0.5, 4.7, out, 0.08);
    }
    let poles = [116.0, 135.0, 155.0, 175.0, 195.0, 215.0, 235.0, 252.0, 270.0].map(|a| polar(118.0, a));
    for p in poles
        .into_iter()
        .chain([polar(80.0, 125.0), polar(95.0, 112.0), polar(80.0, 268.0)])
    {
        m.solid(
            Mat::Charcoal,
            Model::band(p - Vec2::X * 0.1, p + Vec2::X * 0.1, 0.2),
            -0.5,
            5.0,
        );
        m.show(
            Mat::SignGlow,
            Model::band(p - Vec2::X * 0.3, p + Vec2::X * 0.3, 0.6),
            5.0,
            5.3,
        );
        m.light(p, 4.6, 250_000.0, 20.0);
    }
    for angle in [165.0, 200.0, 240.0] {
        m.light(polar(55.0, angle), 8.0, 400_000.0, 24.0);
        m.light(polar(30.0, angle), 7.0, 300_000.0, 20.0);
    }
}

/// The concrete round the lawn: the concourse and the plaza.
pub fn paving() -> Vec<Vec<[f32; 2]>> {
    let ring = steps(100.0, 265.0, 10.0).map(|(a0, a1)| sector(101.0, 128.0, a0, a1));
    let plaza = steps(100.0, 150.0, 10.0).map(|(a0, a1)| sector(BOWL, 101.0, a0, a1));
    let north = steps(256.0, 290.0, 10.0).map(|(a0, a1)| sector(BOWL, 101.0, a0, a1));
    ring.chain(plaza).chain(north).collect()
}

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let blocks = BLOCKS.iter().map(|block| (outline(block.points), block.top + 0.3));
    let suites = steps(179.0, 228.0, 10.0).map(|(a0, a1)| (sector(95.0, 109.5, a0, a1), 7.6));
    blocks
        .chain(suites)
        .chain([(outline(&ROOF), ROOF_HEIGHT + 0.5)])
        .collect()
}

pub fn build() -> Model {
    let mut m = Model::default();
    bowl_and_lawn(&mut m);
    stage_and_roof(&mut m);
    suites(&mut m);
    blocks(&mut m);
    gates_and_lamps(&mut m);
    m
}

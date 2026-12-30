//! Draws the grounds: the marble steps, areaway, walls, walks, lots, statues, signs, lamps and planting.

use std::f32::consts::PI;

use super::{
    BRICK,
    shapes::{
        Ink::{C, M},
        *,
    },
    *,
};

/// Lamp posts, black with white globes.
const LAMPS: [[f32; 2]; 8] = [
    [-365.0, 342.0],
    [-351.0, 342.0],
    [-373.5, 353.5],
    [-374.2, 372.0],
    [-374.6, 390.0],
    [-342.5, 352.0],
    [-341.5, 376.0],
    [-386.0, 346.0],
];
/// Broad trees: place, height, the crown's radius, and whether it keeps its dark leaves all year.
const TREES: [([f32; 2], f32, f32, bool); 17] = [
    ([-373.0, 341.5], 8.0, 3.6, false),
    ([-344.0, 341.5], 8.0, 3.6, false),
    ([-341.5, 370.0], 6.0, 2.4, true),
    ([-341.5, 383.0], 5.5, 2.2, true),
    ([-341.5, 396.0], 5.5, 2.2, true),
    ([-401.5, 355.0], 11.0, 4.5, true),
    // The grove in the south half.
    ([-384.0, 450.0], 12.0, 4.6, false),
    ([-377.0, 448.5], 14.0, 5.0, true),
    ([-369.0, 451.0], 11.0, 4.4, false),
    ([-364.0, 458.0], 13.0, 4.8, false),
    ([-373.0, 458.0], 15.0, 5.2, false),
    ([-382.0, 461.0], 12.0, 4.8, true),
    ([-367.0, 467.0], 11.0, 4.0, false),
    ([-378.0, 468.0], 10.0, 4.0, false),
    ([-403.0, 425.0], 8.0, 3.0, false),
    ([-411.0, 435.0], 9.0, 3.4, false),
    ([-340.5, 447.0], 7.0, 2.6, false),
];
/// Clipped round shrubs on the front banks: place and radius.
const SHRUBS: [([f32; 2], f32); 16] = [
    ([-365.0, 340.0], 0.7),
    ([-366.6, 339.6], 0.6),
    ([-365.4, 344.8], 0.8),
    ([-367.4, 342.8], 0.55),
    ([-369.2, 340.0], 0.6),
    ([-371.0, 344.0], 0.5),
    ([-350.8, 339.8], 0.7),
    ([-349.2, 340.4], 0.6),
    ([-350.6, 346.0], 0.75),
    ([-348.6, 344.6], 0.55),
    ([-347.0, 339.8], 0.6),
    ([-346.0, 346.0], 0.65),
    ([-365.0, 350.8], 0.7),
    ([-351.0, 350.6], 0.7),
    ([-348.8, 350.8], 0.6),
    ([-367.2, 350.6], 0.6),
];
/// Clipped hedges, as `[x0, x1, z0, z1]`.
const HEDGES: [[f32; 4]; 4] = [
    [-375.6, -374.8, 379.0, 397.0],
    [-343.6, -342.8, 355.0, 356.4],
    [-343.6, -342.8, 365.0, 376.0],
    [-412.0, -411.2, 362.0, 388.0],
];
/// The planter with the Holy Family, the bell, the historical marker and the Mass times.
const PLANTER: [f32; 2] = [-375.0, 350.5];
const BELL: [f32; 2] = [-378.8, 364.0];
const MARKER: [f32; 2] = [-366.6, 340.5];
const SIGN: [f32; 2] = [-350.6, 343.0];
const CHILLER: [f32; 2] = [-368.0, 402.5];
/// The retaining wall at the far side of the areaway, and the parapet's return by the tower.
pub(super) const AREAWAY: [[f32; 4]; 2] = [[-373.7, -372.3, 354.6, 398.0], [-372.3, -369.5, 354.6, 355.1]];
/// The low brick walls along Poplar Street, each side of the steps.
const CURBS: [[f32; 2]; 3] = [[-381.8, -364.2], [-352.0, -340.5], [-398.0, -385.2]];

/// The walks: what of, how wide, and the line.
const PAVING: [(Mat, f32, &[[f32; 2]]); 8] = [
    (
        Mat::Concrete,
        1.8,
        &[
            [-363.8, 344.0],
            [-369.0, 345.0],
            [-374.0, 346.5],
            [-379.5, 347.0],
            [-389.0, 347.0],
            [-393.0, 342.0],
            [-393.0, 336.5],
        ],
    ),
    (Mat::Concrete, 1.8, &[[-383.5, 347.0], [-383.5, 336.5]]),
    (Mat::RedPaver, 4.0, &[[-379.5, 345.0], [-379.5, 349.0]]),
    (Mat::RedPaver, 3.6, &[[-389.0, 345.2], [-389.0, 348.8]]),
    (
        Mat::Concrete,
        1.8,
        &[[-352.4, 344.0], [-347.5, 346.0], [-344.0, 350.0], [-338.8, 352.0]],
    ),
    (Mat::Concrete, 8.0, &[[-346.2, 358.0], [-339.6, 358.0]]),
    (Mat::Concrete, 3.0, &[[-412.0, 421.5], [-338.0, 421.5]]),
    (Mat::Concrete, 1.4, &[[-349.6, 411.0], [-338.6, 411.0]]),
];
/// The lots, as `[x0, x1, z0, z1]`.
const LOTS: [[f32; 4]; 5] = [
    [-399.0, -374.8, 379.0, 398.0],
    [-412.0, -373.0, 398.0, 402.4],
    [-408.0, -339.0, 423.0, 449.0],
    [-361.0, -340.0, 455.0, 469.5],
    [-420.0, -380.0, 472.0, 492.0],
];

pub(super) fn step_height(z: f32) -> f32 {
    let [z0, z1, y0, y1] = STEPS
        .iter()
        .map(|&([z0, z1], [y0, y1])| [z0, z1, y0, y1])
        .find(|s| z < s[1])
        .unwrap_or([0.0, 1.0, F, F]);
    y0 + (y1 - y0) * ((z - z0) / (z1 - z0)).clamp(0.0, 1.0)
}

fn chance(i: usize) -> f32 {
    ((i as u32).wrapping_mul(2_654_435_761).wrapping_add(12_345) >> 8) as f32 / (1u32 << 24) as f32
}

impl Scene {
    pub(super) fn stj_grounds(&mut self) {
        self.stj_steps();
        self.stj_areaway();
        self.stj_yard();
        self.stj_planting();
    }

    fn stj_steps(&mut self) {
        let s = self;
        let [x0, x1] = STAIR_X;
        let marble = [VEINED, C(0xb9bdc4), C(0x9da1aa)];
        let mut n = 0;
        for (flight, &([z0, z1], [y0, y1])) in STEPS.iter().enumerate() {
            let risers = [9, 1, 16, 1][flight];
            let tread = (z1 - z0) / risers as f32;
            for i in 0..risers {
                let (a, rise) = (z0 + i as f32 * tread, (y1 - y0) / risers as f32);
                let top = if risers == 1 { y0 } else { y0 + (i as f32 + 0.6) * rise };
                // Slabs of veined marble, side by side.
                for k in 0..8 {
                    let (a_x, b_x) = (x0 + (x1 - x0) * k as f32 / 8.0, x0 + (x1 - x0) * (k + 1) as f32 / 8.0);
                    cube(s, marble[(n * 3 + k) % 3], [a_x, b_x], [16.5, top], [a, a + tread]);
                }
                // The nosing, which casts each step's line.
                cube(s, MARBLE, [x0, x1], [top - 0.04, top + 0.003], [a, a + 0.05]);
                n += 1;
            }
        }
        // The red inlay on the landing.
        cube(s, C(0x8c4a40), [X - 1.4, X + 1.4], [20.45, 20.47], [342.8, 345.3]);
        // Cheek walls: a sloped marble coping on rubble, with square posts.
        for (x, way) in [(x0, -1.0_f32), (x1, 1.0)] {
            let mut z = 338.5;
            while z < PORCH - 0.05 {
                let next = (z + 0.5).min(PORCH);
                let y = step_height((z + next) / 2.0);
                cube(s, RUBBLE, [x + way * 0.05, x + way * 0.35], [16.5, y + 0.2], [z, next]);
                z = next;
            }
            for i in 0..90 {
                let z = 339.0 + 13.6 * chance(i * 3 + 1);
                let y = 17.0 + (step_height(z) - 17.0) * chance(i * 3 + 2);
                let size = 0.16 + 0.2 * chance(i * 3);
                let shade = [C(0x75756f), C(0xa5a49e), C(0x5f605c)][i % 3];
                cube(
                    s,
                    shade,
                    [x + way * 0.34, x + way * 0.37],
                    [y, y + size * 0.7],
                    [z, z + size],
                );
            }
            for &([z0, z1], [y0, y1]) in &STEPS[..3] {
                let (a, b) = (
                    Vec3::new(x + way * 0.14, y0 + 0.55, z0),
                    Vec3::new(x + way * 0.14, y1 + 0.55, z1),
                );
                let along = (b - a).normalize();
                let up = Vec3::new(0.0, along.z, -along.y);
                ink(s, MARBLE, |batch| {
                    batch.tilted_block((a + b) / 2.0, along, up, Vec3::new(a.distance(b), 0.5, 0.36))
                });
            }
            for z in [338.7, 341.6, 346.5, 352.3] {
                let y = step_height(z);
                let px = x + way * 0.14;
                cube(s, MARBLE, [px - 0.24, px + 0.24], [16.5, y + 1.0], [z - 0.24, z + 0.24]);
                cube(s, VEINED, [px - 0.3, px + 0.3], [y + 1.0, y + 1.08], [z - 0.3, z + 0.3]);
                drum(s, MARBLE, [px, z], (y + 1.08, 0.36), (y + 1.34, 0.02), 4, PI / 4.0);
            }
        }
        // Iron handrails: one at each side and two that divide the flights.
        for x in [x0 + 0.25, x0 + 3.67, x1 - 3.67, x1 - 0.25] {
            for &([z0, z1], [y0, y1]) in [&STEPS[0], &STEPS[2]] {
                let (a, b) = (Vec3::new(x, y0 + 1.0, z0), Vec3::new(x, y1 + 1.0, z1));
                let along = (b - a).normalize();
                let up = Vec3::new(0.0, along.z, -along.y);
                ink(s, IRON, |batch| {
                    batch.tilted_block((a + b) / 2.0, along, up, Vec3::new(a.distance(b), 0.05, 0.05))
                });
                for k in 0..=3 {
                    let t = k as f32 / 3.0;
                    let (z, y) = (z0 + (z1 - z0) * t, y0 + (y1 - y0) * t);
                    cube(
                        s,
                        IRON,
                        [x - 0.025, x + 0.025],
                        [y - 0.1, y + 1.0],
                        [z - 0.025, z + 0.025],
                    );
                }
            }
        }
    }

    fn stj_areaway(&mut self) {
        let s = self;
        let [x0, x1, z0, z1] = AREAWAY[0];
        cube(s, BRICK, [x0, x1], [16.0, 23.45], [z0, z1]);
        cube(s, RUBBLE, [x0 - 0.1, x1 + 0.12], [23.45, 23.65], [z0, z1]);
        // Arched relieving niches, and hydrangeas in the planter above.
        let mut z = z0 + 2.0;
        while z < z1 - 1.0 {
            let f = Face::new(Vec3::new(x1, BASE, z), Vec3::X);
            let head = arch(0.0, 0.95, 2.2, 0.95, 8);
            let mut niche = vec![[-0.95, 0.2], [0.95, 0.2]];
            niche.extend(head.iter().rev().copied());
            poly(s, SHADE, f, &niche, 0.02);
            band(s, M(Mat::RedBrick), f, &head, &arch(0.0, 1.2, 2.2, 1.2, 8), [0.0, 0.1]);
            z += 3.0;
        }
        for i in 0..34 {
            let z = z0 + 0.8 + i as f32 * 1.27;
            let y = 23.75;
            s.mat(Mat::DarkLeaf)
                .tuft(Vec3::new(x0 + 0.5, y, z), Vec3::new(0.5, 0.35, 0.6));
            if i % 2 == 0 {
                s.tinted([0x8c9cd0, 0xc8a0c0, 0xe4e4e0][i % 3], |b| {
                    b.tuft(Vec3::new(x0 + 0.7, y + 0.25, z), Vec3::splat(0.2))
                });
            }
        }
        let [x0, x1, z0, z1] = AREAWAY[1];
        cube(s, BRICK, [x0, x1], [16.0, 23.45], [z0, z1]);
        cube(s, RUBBLE, [x0, x1], [23.45, 23.65], [z0 - 0.08, z1 + 0.08]);
        // The railing round the steps to the social hall, and its sign.
        for z in [398.0, 399.8] {
            let y = map::ground(Vec2::new(-373.0, z));
            cube(s, IRON, [-375.2, -370.6], [y + 0.95, y + 1.0], [z - 0.025, z + 0.025]);
            let mut x = -375.2;
            while x <= -370.55 {
                cube(
                    s,
                    IRON,
                    [x - 0.015, x + 0.015],
                    [y - 0.2, y + 0.95],
                    [z - 0.015, z + 0.015],
                );
                x += 0.22;
            }
        }
        let y = map::ground(Vec2::new(-373.2, 399.8));
        let f = Face::new(Vec3::new(-373.2, y, 399.86), Vec3::Z);
        panel(s, M(Mat::WhitePaint), f, [-0.55, 0.55], [0.3, 0.9], 0.01);
        s.letters(Mat::Metal, "SOCIAL", f.p(0.0, 0.74, 0.02), f.right, f.out, 0.022);
        s.letters(Mat::Metal, "HALL", f.p(0.0, 0.52, 0.02), f.right, f.out, 0.022);
    }

    fn stj_yard(&mut self) {
        let s = self;
        // The curb walls along the sidewalk, which follow the slope.
        for [x0, x1] in CURBS {
            let mut x = x0;
            while x < x1 - 0.05 {
                let next = (x + 1.5).min(x1);
                let y = map::ground(Vec2::new((x + next) / 2.0, 337.5));
                cube(s, M(Mat::RedBrick), [x, next], [y - 0.6, y + 0.5], [337.35, 337.75]);
                cube(s, M(Mat::Terracotta), [x, next], [y + 0.5, y + 0.57], [337.3, 337.8]);
                x = next;
            }
        }
        // The low wall on High Place.
        let mut z = 357.0;
        while z < 398.0 {
            let y = map::ground(Vec2::new(-412.2, z + 0.75));
            cube(s, RUBBLE, [-412.4, -411.9], [y - 0.6, y + 0.8], [z, z + 1.5]);
            z += 1.5;
        }
        for [x, z] in LAMPS {
            let y = on_ground([x, z]).y;
            lathe(
                s,
                IRON,
                [x, z],
                &[
                    (y - 0.2, 0.2),
                    (y + 0.45, 0.17),
                    (y + 0.6, 0.08),
                    (y + 3.2, 0.055),
                    (y + 3.3, 0.13),
                ],
                8,
                0.0,
            );
            lathe(
                s,
                M(Mat::LampPale),
                [x, z],
                &[(y + 3.3, 0.11), (y + 3.5, 0.21), (y + 3.72, 0.19), (y + 3.95, 0.07)],
                10,
                0.0,
            );
            drum(s, IRON, [x, z], (y + 3.95, 0.1), (y + 4.15, 0.01), 8, 0.0);
        }
        // The Holy Family, white, in a round brick planter of flowers.
        let y = on_ground(PLANTER).y;
        drum(s, M(Mat::RedBrick), PLANTER, (y - 0.6, 2.0), (y + 0.5, 2.0), 20, 0.0);
        drum(s, M(Mat::Mulch), PLANTER, (y + 0.45, 1.8), (y + 0.52, 1.8), 20, 0.0);
        for i in 0..60 {
            let (a, r) = (i as f32 * 2.4, 0.7 + 1.0 * chance(i * 5));
            let at = Vec3::new(PLANTER[0] + r * a.cos(), y + 0.62, PLANTER[1] + r * a.sin());
            s.mat([Mat::RedCloth, Mat::DarkLeaf, Mat::Purple, Mat::DarkLeaf][i % 4])
                .tuft(at, Vec3::new(0.17, 0.14, 0.17));
        }
        let stone = C(0xe8e6e0);
        drum(s, stone, PLANTER, (y + 0.5, 0.55), (y + 0.85, 0.5), 8, 0.0);
        for (dx, dz, h, wide) in [
            (-0.3, 0.05, 1.6, 0.2),
            (0.3, 0.0, 1.45, 0.18),
            (0.02, -0.28, 0.85, 0.12),
        ] {
            let at = [PLANTER[0] + dx, PLANTER[1] + dz];
            let y = y + 0.85;
            lathe(
                s,
                stone,
                at,
                &[
                    (y, wide * 1.3),
                    (y + h * 0.6, wide * 0.9),
                    (y + h * 0.76, wide),
                    (y + h * 0.82, 0.05),
                ],
                8,
                0.0,
            );
            lathe(
                s,
                stone,
                at,
                &[
                    (y + h * 0.8, 0.05),
                    (y + h * 0.87, 0.11),
                    (y + h * 0.96, 0.1),
                    (y + h, 0.02),
                ],
                8,
                0.0,
            );
        }
        // The old bell on its iron frame.
        let y = on_ground(BELL).y;
        cube(
            s,
            M(Mat::Concrete),
            [BELL[0] - 1.0, BELL[0] + 1.0],
            [y - 0.5, y + 0.12],
            [BELL[1] - 0.8, BELL[1] + 0.8],
        );
        lathe(
            s,
            C(0x3a4250),
            BELL,
            &[
                (y + 0.4, 0.62),
                (y + 0.5, 0.56),
                (y + 0.75, 0.42),
                (y + 1.15, 0.34),
                (y + 1.38, 0.26),
                (y + 1.48, 0.08),
            ],
            14,
            0.0,
        );
        for side in [-0.75, 0.75] {
            for lean in [-0.45, 0.45] {
                let (a, b) = (
                    Vec3::new(BELL[0] + side, y + 0.1, BELL[1] + lean),
                    Vec3::new(BELL[0] + side, y + 1.65, BELL[1]),
                );
                let along = (b - a).normalize();
                ink(s, IRON, |batch| {
                    batch.tilted_block(
                        (a + b) / 2.0,
                        along,
                        Vec3::X.cross(along).normalize(),
                        Vec3::new(a.distance(b), 0.08, 0.08),
                    )
                });
            }
        }
        cube(
            s,
            IRON,
            [BELL[0] - 0.8, BELL[0] + 0.8],
            [y + 1.55, y + 1.65],
            [BELL[1] - 0.05, BELL[1] + 0.05],
        );
        // The black historical marker, and the navy board of Mass times, both facing the street.
        let f = Face::new(on_ground(MARKER), Vec3::NEG_Z);
        slab(s, IRON, f, [-0.05, 0.05], [-0.3, 1.3], [-0.05, 0.05]);
        slab(s, C(0x161616), f, [-0.55, 0.55], [1.3, 2.25], [-0.05, 0.05]);
        disc(s, C(0x161616), f, [0.0, 2.28], 0.2, 0.051);
        for i in 0..8 {
            let v = 2.1 - i as f32 * 0.095;
            panel(s, C(0xc9c2a8), f, [-0.45, 0.45 - 0.2 * chance(i)], [v, v + 0.03], 0.052);
        }
        let f = Face::new(on_ground(SIGN), Vec3::NEG_Z);
        let navy = C(0x1c2450);
        for u in [-0.55, 0.55] {
            slab(s, IRON, f, [u - 0.05, u + 0.05], [-0.3, 2.2], [-0.05, 0.05]);
        }
        slab(s, navy, f, [-0.68, 0.68], [0.7, 2.3], [0.0, 0.08]);
        prism(s, navy, f, &[[-0.68, 2.3], [0.68, 2.3], [0.0, 2.65]], [0.0, 0.08]);
        for (i, text) in [
            "ST JOSEPH",
            "CATHOLIC CHURCH",
            "MASS SCHEDULE",
            "SATURDAY VIGIL",
            "SUNDAY",
            "WEEKDAYS",
        ]
        .into_iter()
        .enumerate()
        {
            let v = 2.32 - i as f32 * 0.27;
            s.letters(
                Mat::WhitePaint,
                text,
                f.p(0.0, v, 0.095),
                f.right,
                f.out,
                if i < 3 { 0.0135 } else { 0.011 },
            );
        }
        // The chiller behind the church.
        let y = on_ground(CHILLER).y;
        cube(
            s,
            M(Mat::Steel),
            [CHILLER[0] - 1.9, CHILLER[0] + 1.9],
            [y - 0.4, y + 1.45],
            [CHILLER[1] - 1.1, CHILLER[1] + 1.1],
        );
        for (dx, dz) in [-1.25, 0.0, 1.25]
            .into_iter()
            .flat_map(|dx| [-0.52, 0.52].map(|dz| (dx, dz)))
        {
            drum(
                s,
                IRON,
                [CHILLER[0] + dx, CHILLER[1] + dz],
                (y + 1.45, 0.45),
                (y + 1.52, 0.45),
                12,
                0.0,
            );
        }
        // Posts of the handicapped stalls.
        for z in [382.0, 386.0, 390.0, 394.0] {
            let y = on_ground([-375.9, z]).y;
            cube(
                s,
                M(Mat::WhitePaint),
                [-375.98, -375.82],
                [y - 0.2, y + 1.15],
                [z - 0.08, z + 0.08],
            );
            cube(
                s,
                M(Mat::BlueCloth),
                [-376.02, -375.98],
                [y + 0.8, y + 1.25],
                [z - 0.16, z + 0.16],
            );
        }
    }

    fn stj_planting(&mut self) {
        let s = self;
        for (i, ([x, z], height, radius, evergreen)) in TREES.into_iter().enumerate() {
            let base = on_ground([x, z]);
            let leaf = if evergreen { Mat::DarkLeaf } else { Mat::FreshLeaf };
            let deep = (height - 2.0) / 2.0;
            let middle = height - deep;
            drum(
                s,
                M(Mat::Bark),
                [x, z],
                (base.y - 0.3, 0.22),
                (base.y + middle, 0.12),
                6,
                0.0,
            );
            for k in 0..9 {
                let turn = k as f32 * 2.4 + i as f32;
                let out = if k == 0 { 0.0 } else { radius * 0.55 };
                let lift = if k == 0 {
                    0.0
                } else {
                    deep * (chance(i * 11 + k) - 0.55)
                };
                let at = base + Vec3::new(out * turn.cos(), middle + lift, out * turn.sin());
                let size = radius * if k == 0 { 0.8 } else { 0.42 + 0.14 * chance(i * 7 + k) };
                s.mat(leaf).tuft(at, Vec3::new(size, size * 0.8, size));
            }
        }
        for (i, ([x, z], radius)) in SHRUBS.into_iter().enumerate() {
            let base = on_ground([x, z]);
            s.mat(Mat::Mulch)
                .tuft(base, Vec3::new(radius * 1.5, 0.08, radius * 1.5));
            s.mat(if i % 3 == 0 { Mat::FreshLeaf } else { Mat::DarkLeaf })
                .tuft(base + Vec3::Y * radius * 0.5, Vec3::new(radius, radius * 0.75, radius));
        }
        for [x0, x1, z0, z1] in HEDGES {
            let mut z = z0;
            while z < z1 - 0.05 {
                let next = (z + 1.5).min(z1);
                let y = map::ground(Vec2::new((x0 + x1) / 2.0, (z + next) / 2.0));
                cube(s, M(Mat::DarkLeaf), [x0, x1], [y - 0.3, y + 0.75], [z, next]);
                z = next;
            }
        }
    }

    pub(super) fn st_joseph_ground(&mut self, tile: IVec2) {
        let (low, high) = (tile.as_vec2() * map::TILE, (tile + 1).as_vec2() * map::TILE);
        if low.x > -336.0 || high.x < -420.0 || low.y > 505.0 || high.y < 334.0 {
            return;
        }
        for [x0, x1, z0, z1] in LOTS {
            self.paint_in(tile, Mat::Asphalt, &rect([x0, x1], [z0, z1]), 1);
        }
        for (mat, width, line) in PAVING {
            let layer = if mat == Mat::RedPaver { 3 } else { 2 };
            for ends in line.windows(2) {
                let (from, to) = (Vec2::from(ends[0]), Vec2::from(ends[1]));
                let longer = if line.len() > 2 { width * 0.3 } else { 0.0 };
                self.paint_in(
                    tile,
                    mat,
                    &turned(
                        ((from + to) / 2.0).into(),
                        heading(from, to),
                        width,
                        from.distance(to) + longer,
                    ),
                    layer,
                );
            }
        }
        // The areaway's brick floor.
        self.paint_in(tile, Mat::RedPaver, &rect([-372.3, -368.6], [355.1, 398.0]), 2);
        // Stall lines: facing rows in each lot.
        for ([x0, x1, ..], rows) in [
            (LOTS[0], [381.5, 395.5]),
            (LOTS[2], [426.0, 445.0]),
            (LOTS[3], [458.0, 466.0]),
            (LOTS[4], [475.0, 488.0]),
        ] {
            for z in rows {
                let mut x = x0 + 1.2;
                while x < x1 - 1.0 {
                    self.paint_in(
                        tile,
                        Mat::WhitePaint,
                        &rect([x - 0.06, x + 0.06], [z - 2.5, z + 2.5]),
                        3,
                    );
                    x += 2.8;
                }
            }
        }
        // Arrows along the drive.
        for x in [-405.0, -385.0] {
            self.paint_in(tile, Mat::WhitePaint, &rect([x - 1.0, x + 0.6], [400.1, 400.3]), 3);
            self.paint_in(
                tile,
                Mat::WhitePaint,
                &[[x + 0.6, 399.8], [x + 1.3, 400.2], [x + 0.6, 400.6]],
                3,
            );
        }
        // Mulch under the shrubs along the front.
        for x in [[-369.0, -364.2], [-352.0, -345.6]] {
            self.paint_in(tile, Mat::Mulch, &rect(x, [338.6, 342.8]), 1);
        }
    }
}

//! The ground, walls, stairs, sail shades, furniture and planting of the square.

use crate::types::*;

use super::*;
use crate::{
    batch::Batch,
    city::{Mat, Scene, chance, offset, on_ground, world::art::Rgb},
};

const NE_LANDING: &[[f32; 2]] = &[
    [-171.8, 244.0],
    [-167.8, 250.0],
    [-166.0, 254.0],
    [-163.4, 254.0],
    [-162.7, 243.0],
    [-164.0, 240.0],
    [-172.0, 240.0],
];
const BRICK: Rgb = 0x964C3A;
const COPING: Rgb = 0xE4E2DA;
const CONCRETE: Rgb = 0xD6D6D0;
const STEP_GREY: Rgb = 0xAAAAA5;
const STRAW: Rgb = 0x966C46;
/// Bermuda grass in winter.
const TURF: Rgb = 0xB29462;
const WHITE: Rgb = 0xE6E6E0;
const BLACK: Rgb = 0x191B1C;
const UMBRELLA: Rgb = 0x3C825F;

/// A wall: its line, with the height of its top at each point.
type Run = &'static [[f32; 3]];

const WALLS: &[Run] = &[
    // The west wall, then its higher memorial section, then on to the south-west stairs.
    &[
        [-199.0, 248.0, 8.4],
        [-203.5, 253.0, 8.9],
        [-206.0, 259.0, 9.0],
        [-208.0, 266.0, 9.0],
        [-208.5, 273.0, 9.0],
        [-208.0, 279.0, 9.0],
        [-206.7, 281.5, 9.0],
    ],
    &[[-206.7, 281.5, 9.7], [-204.6, 290.2, 9.7]],
    &[
        [-204.6, 290.2, 9.2],
        [-204.0, 294.0, 9.3],
        [-204.0, 298.0, 9.45],
        [-205.3, 303.0, 9.55],
        [-208.0, 307.0, 10.0],
        [-211.0, 310.0, 10.5],
    ],
    // North: the seat wall behind the tables, and the lower wall by the drive.
    &[
        [-202.0, 250.0, 8.15],
        [-197.0, 246.6, 8.1],
        [-192.0, 245.0, 8.1],
        [-187.0, 244.5, 8.1],
        [-182.0, 245.0, 8.1],
        [-176.8, 247.5, 8.15],
    ],
    &[[-202.0, 242.3, 6.1], [-176.0, 242.3, 6.1]],
    // South: the middle behind the terrace, and the curls at each end.
    &[
        [-197.3, 309.3, 9.45],
        [-194.0, 311.2, 9.45],
        [-190.0, 312.1, 9.45],
        [-186.0, 312.3, 9.45],
        [-182.0, 312.0, 9.45],
        [-179.0, 311.2, 9.45],
        [-176.1, 310.0, 9.45],
    ],
    &[
        [-197.3, 309.3, 9.45],
        [-199.0, 306.0, 9.4],
        [-201.5, 305.5, 9.4],
        [-205.0, 308.0, 10.1],
        [-208.5, 312.5, 10.6],
    ],
    &[
        [-176.1, 310.0, 9.45],
        [-175.5, 307.0, 9.2],
        [-173.3, 305.5, 9.1],
        [-171.0, 306.0, 9.0],
        [-169.0, 308.0, 8.95],
        [-167.3, 311.0, 8.95],
    ],
    // East, north of the entrance: by the walk, in the middle, and by the street.
    &[
        [-172.7, 256.3, 8.3],
        [-171.0, 261.0, 8.3],
        [-169.3, 266.0, 8.3],
        [-168.3, 271.5, 8.3],
        [-166.5, 272.0, 8.3],
    ],
    &[
        [-171.0, 254.0, 8.0],
        [-168.0, 259.0, 8.0],
        [-166.8, 265.0, 8.0],
        [-166.3, 271.5, 8.0],
    ],
    &[
        [-166.0, 254.0, 6.85],
        [-165.0, 260.0, 7.15],
        [-164.3, 266.0, 7.5],
        [-164.0, 272.0, 7.9],
    ],
    // East, south of the entrance.
    &[
        [-166.3, 279.0, 8.3],
        [-168.3, 279.0, 8.4],
        [-169.8, 282.0, 8.6],
        [-170.3, 286.0, 8.8],
        [-171.5, 290.0, 8.95],
        [-173.2, 294.0, 9.0],
        [-173.0, 298.0, 9.0],
        [-171.0, 301.5, 9.0],
        [-168.5, 304.0, 8.95],
        [-167.0, 305.5, 8.9],
    ],
];

/// The two sides of a run, `half` to each side of its line.
fn sides(run: Run, half: f32) -> [Vec<[f32; 2]>; 2] {
    let line: Vec<[f32; 2]> = run.iter().map(|&[x, z, _]| [x, z]).collect();
    [offset(&line, half), offset(&line, -half)]
}

/// The round pillars where the south wall meets its curls.
const PILLARS: [[f32; 2]; 2] = [[-197.0, 310.0], [-176.8, 310.0]];
/// The empty plinth for a statue, by the north-east stairs.
const PLINTH: [f32; 2] = [-172.7, 256.0];
const END_PIERS: [[f32; 2]; 2] = [[-167.5, 272.0], [-167.5, 279.0]];
/// The brick plinths of the sail shades' columns.
const COLUMNS: [[f32; 2]; 5] = [
    [-200.0, 256.5],
    [-202.8, 263.8],
    [-204.2, 271.2],
    [-204.0, 278.5],
    [-202.5, 285.7],
];
/// Benches on the east of the walk, which face west.
const BENCHES: [[f32; 2]; 4] = [[-170.8, 263.0], [-169.9, 267.0], [-170.6, 283.0], [-171.2, 287.5]];
/// Round tables with umbrellas: the terrace's, and those on the north brick. True is an open umbrella.
const CAFE: [([f32; 2], bool); 8] = [
    ([-193.1, 306.2], false),
    ([-191.4, 309.2], false),
    ([-187.0, 307.3], false),
    ([-180.8, 307.3], false),
    ([-183.6, 310.0], true),
    ([-191.6, 246.3], false),
    ([-186.9, 246.0], false),
    ([-182.6, 247.0], false),
];
const BINS: [[f32; 2]; 2] = [[-165.0, 282.0], [-168.8, 249.6]];
/// Young trees along 1st Street, bare in winter.
const STREET_TREES: [[f32; 2]; 5] = [
    [-163.2, 248.4],
    [-162.7, 264.4],
    [-161.7, 280.5],
    [-161.0, 296.6],
    [-160.2, 312.6],
];
/// Small trees with several stems, in the beds.
const SHRUB_TREES: [[f32; 2]; 7] = [
    [-167.4, 253.6],
    [-167.2, 290.6],
    [-169.0, 295.7],
    [-166.1, 302.0],
    [-204.0, 310.8],
    [-209.0, 294.0],
    [-208.0, 300.0],
];
/// The old yard of machines in the north-west corner.
const YARD: [f32; 4] = [-213.0, 240.0, -202.8, 249.6];

/// The tables under the sails, two to a bay and one past each end.
fn sail_tables() -> impl Iterator<Item = [f32; 2]> {
    let between = COLUMNS
        .windows(2)
        .flat_map(|pair| [0.3, 0.72].map(|t| Vec2::from(pair[0]).lerp(pair[1].into(), t)));
    let ends = [Vec2::new(-199.3, 254.0), Vec2::new(-201.8, 289.0)];
    between.chain(ends).map(|p| [p.x - 2.1, p.y])
}

fn lawn() -> Vec<[f32; 2]> {
    (0..64)
        .map(|i| (OVAL.0 + Vec2::from_angle(i as f32 / 64.0 * std::f32::consts::TAU) * OVAL.1).into())
        .collect()
}

fn circle([x, z]: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    (0..16)
        .map(|i| Vec2::from_angle(i as f32 / 16.0 * std::f32::consts::TAU) * radius)
        .map(|p| [x + p.x, z + p.y])
        .collect()
}

impl Scene {
    /// A surface of any colour that follows the ground.
    pub(super) fn park_surface(&mut self, rgb: Rgb, outline: &[[f32; 2]], layer: i32) {
        self.paint(Mat::Paint, &crate::city::world::kit::wound(outline.to_vec()), layer);
        self.tinted(rgb, |_| {});
    }

    /// A box of any colour, `size` running along `along`, up, and across.
    pub(super) fn park_solid_box(&mut self, rgb: Rgb, at: Vec3, along: Vec3, size: Vec3) {
        self.tinted(rgb, |b| b.block(at, along, size));
    }

    /// An upright round post of any colour, from `y0` to `y1`.
    pub(super) fn park_round(&mut self, rgb: Rgb, at: [f32; 2], radius: f32, y0: f32, y1: f32) {
        let outline = circle(at, radius);
        self.tinted(rgb, |b| {
            b.walls(&outline, y0, y1);
            b.sheet(&outline, y1, true);
        });
    }

    /// Bricks laid slantwise over a flat floor, in two darker shades, within `inside`.
    fn park_herringbone(&mut self, [x0, z0, x1, z1]: [f32; 4], y: f32, inside: impl Fn(Vec2) -> bool) {
        const PITCH: f32 = 0.34;
        for i in 0..((x1 - x0) / PITCH) as i32 {
            for j in 0..((z1 - z0) / PITCH) as i32 {
                let p = Vec2::new(x0 + i as f32 * PITCH, z0 + j as f32 * PITCH);
                if !inside(p) {
                    continue;
                }
                let turn = if (i + j).rem_euclid(2) == 0 { 1.0 } else { -1.0 };
                let shade = [0x8E4432, 0xA85A42, 0x7E4034][(chance(IVec2::new(i, j), 51) * 3.0) as usize % 3];
                let along = Vec3::new(1.0, 0.0, turn).normalize();
                self.park_solid_box(shade, Vec3::new(p.x, y, p.y), along, Vec3::new(0.3, 0.004, 0.12));
            }
        }
    }

    pub(super) fn square_ground(&mut self) {
        // Pine straw over everything that is not paved, and turf in the middle of the strip on Poplar Street.
        self.park_surface(
            STRAW,
            &[
                [-214.5, 250.0],
                [-203.0, 250.0],
                [-202.0, 242.3],
                [-176.0, 242.3],
                [-171.0, 248.0],
                [-165.3, 251.0],
                [-165.3, 309.0],
                [-167.0, 316.4],
                [-214.5, 316.4],
            ],
            1,
        );
        self.park_surface(
            0xA9925F,
            &[[-197.0, 313.0], [-176.5, 313.0], [-176.5, 316.4], [-197.0, 316.4]],
            2,
        );
        // The floor inside the walls, its lawn, and the brick.
        self.park_surface(CONCRETE, FLOOR, 3);
        self.park_surface(TURF, &lawn(), 4);
        // Faint mowing stripes across the sod.
        for i in -8..8 {
            let z = OVAL.0.y + i as f32 * 2.8;
            let half = |z: f32| OVAL.1.x * (1.0 - ((z - OVAL.0.y) / OVAL.1.y).powi(2)).max(0.0).sqrt();
            let (a, b) = (half(z), half(z + 1.4));
            if a > 0.5 && b > 0.5 {
                self.park_surface(
                    0xAB8D5C,
                    &[
                        [OVAL.0.x - a, z],
                        [OVAL.0.x + a, z],
                        [OVAL.0.x + b, z + 1.4],
                        [OVAL.0.x - b, z + 1.4],
                    ],
                    5,
                );
            }
        }
        let band = [
            [-202.0, 250.0],
            [-197.0, 246.6],
            [-192.0, 245.0],
            [-187.0, 244.5],
            [-182.0, 245.0],
            [-176.8, 247.5],
            [-174.8, 250.5],
            [-176.0, 251.0],
            [-181.0, 248.8],
            [-187.0, 248.0],
            [-193.0, 249.0],
            [-198.0, 252.0],
        ];

        // Keep the backing on the same level as the bricks, including
        // where the ground drops beneath the top of the stairs.
        self.tinted(0x9E5442, |b| {
            b.sheet(&crate::city::world::kit::wound(band.to_vec()), LAWN + 0.05, true)
        });
        self.park_herringbone([-202.0, 244.6, -174.0, 252.0], LAWN + 0.052, |p| contains(&band, p));
        let entrance = [[-169.0, 272.5], [-164.5, 272.5], [-164.5, 278.5], [-169.0, 278.5]];
        self.park_surface(0x9E5442, &entrance, 5);
        self.park_herringbone([-169.0, 272.7, -164.5, 278.5], LAWN + 0.052, |p| contains(&entrance, p));
        // The terrace: brick from the top of the steps to the walls.
        let top = offset(STEP_ARC, STEP_RUN);
        let mut terrace = top.clone();
        // But for the south-west stairs and the south-east walk.
        terrace.extend(
            SOUTH[STEP_ARC.len()..]
                .iter()
                .filter(|p| !(p[0] > -170.0 && p[1] > 301.0 || p[0] < -204.5 && p[1] > 306.0)),
        );
        self.park_surface(0xA0523E, &terrace, 3);
        self.park_herringbone([-204.0, 300.0, -172.0, 312.0], TERRACE + 0.032, |p| {
            contains(&terrace, p)
                && (0..top.len() - 1).all(|i| map::distance_to_line(p, top[i].into(), top[i + 1].into()) > 0.2)
        });
        // The flush walk to the south-east corner, and the stairs' landings.
        self.park_surface(
            CONCRETE,
            &[
                [-173.0, 298.5],
                [-171.0, 301.5],
                [-168.5, 304.0],
                [-167.0, 305.5],
                [-165.5, 309.0],
                [-167.3, 311.0],
                [-169.0, 308.0],
                [-171.0, 306.0],
                [-173.3, 305.5],
                [-173.5, 302.0],
            ],
            6,
        );
        self.park_surface(
            CONCRETE,
            &[
                [-205.3, 303.0],
                [-201.5, 305.5],
                [-205.0, 308.0],
                [-208.5, 312.5],
                [-210.5, 315.5],
                [-213.0, 313.0],
                [-208.0, 307.0],
            ],
            6,
        );
        // The sloping walk on the street side of the north-east beds, and the walk at the foot of the stairs.
        self.park_surface(
            CONCRETE,
            &[
                [-168.0, 251.0],
                [-166.0, 254.0],
                [-165.0, 260.0],
                [-164.3, 266.0],
                [-164.0, 273.0],
                [-166.3, 273.0],
                [-166.8, 265.0],
                [-168.0, 259.0],
                [-171.0, 254.0],
            ],
            6,
        );

        self.park_surface(CONCRETE, NE_LANDING, 6);
    }

    /// Brickwork with white coping along a run.
    fn park_wall(&mut self, run: Run) {
        let ([left, right], [cap_left, cap_right]) = (sides(run, 0.2), sides(run, 0.27));
        let [probe_left, probe_right] = sides(run, 1.0);
        for i in 1..run.len() {
            let ends = [i - 1, i];
            let feet = ends
                .iter()
                .flat_map(|&k| [probe_left[k], probe_right[k]])
                .map(|p| map::ground(p.into()));
            let foot = feet.fold(f32::MAX, f32::min) - 0.3;
            let at = |p: [f32; 2], y: f32| Vec3::new(p[0], y, p[1]);
            let (ta, tb) = (run[i - 1][2], run[i][2]);
            let run_way = Vec2::new(run[i][0] - run[i - 1][0], run[i][1] - run[i - 1][1]).normalize();
            let prism = |b: &mut Batch, l: &[[f32; 2]], r: &[[f32; 2]], low: [f32; 2], high: [f32; 2]| {
                let (la, lb, ra, rb) = (l[i - 1], l[i], r[i - 1], r[i]);
                let out = |p: [f32; 2], q: [f32; 2]| Vec3::new(p[0] - q[0], 0.0, p[1] - q[1]).normalize_or_zero();
                b.quad(
                    [at(la, low[0]), at(lb, low[1]), at(lb, high[1]), at(la, high[0])],
                    out(la, ra),
                );
                b.quad(
                    [at(ra, low[0]), at(rb, low[1]), at(rb, high[1]), at(ra, high[0])],
                    out(ra, la),
                );
                b.quad(
                    [at(la, high[0]), at(lb, high[1]), at(rb, high[1]), at(ra, high[0])],
                    Vec3::Y,
                );
                let way = Vec3::new(run_way.x, 0.0, run_way.y);
                b.quad([at(la, low[0]), at(ra, low[0]), at(ra, high[0]), at(la, high[0])], -way);
                b.quad([at(lb, low[1]), at(rb, low[1]), at(rb, high[1]), at(lb, high[1])], way);
            };
            self.tinted(BRICK, |b| prism(b, &left, &right, [foot, foot], [ta - 0.15, tb - 0.15]));
            self.tinted(COPING, |b| {
                prism(b, &cap_left, &cap_right, [ta - 0.15, tb - 0.15], [ta, tb])
            });
        }
    }

    /// A square brick pier with a white cap.
    fn park_pier(&mut self, at: [f32; 2], wide: f32, y0: f32, y1: f32, along: Vec3) {
        let mid = |y0: f32, y1: f32| Vec3::new(at[0], (y0 + y1) / 2.0, at[1]);
        self.park_solid_box(BRICK, mid(y0, y1 - 0.12), along, Vec3::new(wide, y1 - 0.12 - y0, wide));
        self.park_solid_box(
            COPING,
            mid(y1 - 0.12, y1),
            along,
            Vec3::new(wide + 0.14, 0.12, wide + 0.14),
        );
    }

    pub(super) fn square_walls(&mut self) {
        for run in WALLS {
            self.park_wall(run);
        }
        for at in PILLARS {
            let top = TERRACE + 1.4;
            self.park_round(BRICK, at, 0.85, 7.9, top);
            for (radius, low, high) in [(0.97, 0.0, 0.16), (0.72, 0.16, 0.32), (0.45, 0.32, 0.46)] {
                self.park_round(COPING, at, radius, top + low, top + high);
            }
            self.tinted(COPING, |b| {
                b.tuft(Vec3::new(at[0], top + 0.66, at[1]), Vec3::splat(0.23))
            });
        }
        // The stepped plinth, turned to face the lawn.
        let along = Vec3::new(0.819, 0.0, 0.574);
        self.park_pier(PLINTH, 2.6, LAWN - 2.0, LAWN + 0.95, along);
        self.park_pier(PLINTH, 1.75, LAWN + 0.95, LAWN + 1.72, along);
        for at in END_PIERS {
            self.park_pier(at, 0.8, LAWN - 0.5, LAWN + 1.05, Vec3::X);
        }
        // The memorial wall: a panel of brick framed by a band of light stone, on the face towards the lawn.
        let (a, b) = (Vec2::new(-206.7, 281.5), Vec2::new(-204.6, 290.2));
        let way = (b - a).normalize();
        let face = Vec2::new(way.y, -way.x);
        let middle = (a + b) / 2.0 + face * 0.22;
        let along = Vec3::new(way.x, 0.0, way.y);
        for (aside, y, wide, tall) in [
            (0.0, 0.31, 7.55, 0.1),
            (0.0, 1.92, 7.55, 0.1),
            (-3.73, 1.115, 0.1, 1.7),
            (3.73, 1.115, 0.1, 1.7),
        ] {
            let p = middle + way * aside;
            self.park_solid_box(
                0xCFCABD,
                Vec3::new(p.x, LAWN + y, p.y),
                along,
                Vec3::new(wide, tall, 0.06),
            );
        }
    }

    pub(super) fn square_stairs(&mut self) {
        // Five curved steps up to the terrace.
        let edge: Vec<Vec<[f32; 2]>> = (0..=5).map(|i| offset(STEP_ARC, i as f32 * STEP_RUN / 5.0)).collect();
        for tread in 0..5 {
            let top = LAWN + 0.15 * (tread + 1) as f32 + 0.02;
            let (near, far) = (&edge[tread], &edge[tread + 1]);
            self.tinted(STEP_GREY, |b| {
                for i in 1..STEP_ARC.len() {
                    let at = |p: [f32; 2], y: f32| Vec3::new(p[0], y, p[1]);
                    b.quad(
                        [
                            at(near[i - 1], top),
                            at(near[i], top),
                            at(far[i], top),
                            at(far[i - 1], top),
                        ],
                        Vec3::Y,
                    );
                    b.quad(
                        [
                            at(near[i - 1], top - 0.2),
                            at(near[i], top - 0.2),
                            at(near[i], top),
                            at(near[i - 1], top),
                        ],
                        Vec3::NEG_Z,
                    );
                }
            });
            // A dark line under each nosing, so the steps read from the lawn.
            self.tinted(0x70706C, |b| {
                for i in 1..STEP_ARC.len() {
                    let at = |p: [f32; 2], y: f32| Vec3::new(p[0], y, p[1] - 0.006);
                    b.quad(
                        [
                            at(near[i - 1], top - 0.15),
                            at(near[i], top - 0.15),
                            at(near[i], top - 0.11),
                            at(near[i - 1], top - 0.11),
                        ],
                        Vec3::NEG_Z,
                    );
                }
            });
        }
        // The north-east stairs: two flights of seven, a landing between.
        let down = Vec3::new(NE_DOWN.x, 0.0, NE_DOWN.y);
        let place = |s: f32, aside: f32, y: f32| {
            let p = NE_TOP + NE_DOWN * s + NE_DOWN.perp() * aside;
            Vec3::new(p.x, y, p.y)
        };

        // The last grid triangles of the upper walk slope down under the
        // first tread. Carry the level concrete over them to its straight edge.
        let apron = map::FINE * std::f32::consts::SQRT_2;
        self.park_solid_box(
            CONCRETE,
            place(-apron / 2.0, 0.0, LAWN - 0.165),
            down,
            Vec3::new(apron, 0.4, NE_HALF * 2.0),
        );
        let rise = (LAWN - NE_FOOT) / 14.0;
        let going = 2.6 / 7.0;
        for (start, first) in [(0.0, LAWN), (3.9, LAWN - 7.0 * rise)] {
            for tread in 0..7 {
                let top = first - tread as f32 * rise + 0.03;
                let s = start + (tread as f32 + 0.5) * going;
                self.park_solid_box(
                    STEP_GREY,
                    place(s, 0.0, (top + 4.6) / 2.0),
                    down,
                    Vec3::new(going, top - 4.6, NE_HALF * 2.0),
                );
                self.park_solid_box(
                    0x70706C,
                    place(start + (tread + 1) as f32 * going - 0.025, 0.0, top),
                    down,
                    Vec3::new(0.05, 0.012, NE_HALF * 2.0),
                );
            }
        }
        let landing = LAWN - 7.0 * rise + 0.02;
        self.park_solid_box(
            CONCRETE,
            place(3.25, 0.0, (landing + 4.6) / 2.0),
            down,
            Vec3::new(1.3, landing - 4.6, NE_HALF * 2.0),
        );
        // Cheek walls that step down with them, and three steel rails.
        for aside in [-NE_HALF - 0.25, NE_HALF + 0.25] {
            for k in 0..5 {
                let (s0, s1) = (k as f32 * 1.3, (k + 1) as f32 * 1.3);
                let top = ne_height(s0) + 0.7;
                self.park_solid_box(
                    BRICK,
                    place((s0 + s1) / 2.0, aside, (top - 0.14 + 4.4) / 2.0),
                    down,
                    Vec3::new(1.3, top - 0.14 - 4.4, 0.42),
                );
                self.park_solid_box(
                    COPING,
                    place((s0 + s1) / 2.0, aside, top - 0.07),
                    down,
                    Vec3::new(1.34, 0.14, 0.54),
                );
            }
        }
        for aside in [-NE_HALF + 0.15, 0.0, NE_HALF - 0.15] {
            let points = [0.0, 2.6, 3.9, NE_RUN].map(|s| place(s, aside, ne_height(s)));
            self.park_rail(&points);
        }
        // The south-west stairs, up to Poplar Street.
        let way = (SW_HEAD - SW_FOOT).normalize();
        let along = Vec3::new(way.x, 0.0, way.y);
        let place = |s: f32, aside: f32, y: f32| {
            let p = SW_FOOT + way * s + way.perp() * aside;
            Vec3::new(p.x, y, p.y)
        };
        let ([s0, s1], rise) = (SW_FLIGHT, (SW_TOP - TERRACE) / 10.0);
        let going = (s1 - s0) / 10.0;
        for tread in 0..10 {
            let top = TERRACE + (tread + 1) as f32 * rise + 0.02;
            let s = s0 + (tread as f32 + 0.5) * going;
            self.park_solid_box(
                STEP_GREY,
                place(s, 0.0, (top + 7.6) / 2.0),
                along,
                Vec3::new(going, top - 7.6, 2.8),
            );
            self.park_solid_box(
                0x70706C,
                place(s0 + tread as f32 * going + 0.025, 0.0, top),
                along,
                Vec3::new(0.05, 0.012, 2.8),
            );
        }
        for aside in [-1.3, 1.3] {
            self.park_rail(&[
                place(s0 - 0.3, aside, TERRACE),
                place(s0, aside, TERRACE),
                place(s1, aside, SW_TOP),
            ]);
        }
    }

    /// A steel handrail 0.95 m above the points that it follows, on a post at each.
    fn park_rail(&mut self, points: &[Vec3]) {
        for &p in points {
            self.mat(Mat::Steel)
                .block(p + Vec3::Y * 0.47, Vec3::X, Vec3::new(0.05, 0.95, 0.05));
        }
        for pair in points.windows(2) {
            self.park_bar(Mat::Steel, pair[0] + Vec3::Y * 0.95, pair[1] + Vec3::Y * 0.95, 0.06);
        }
    }

    /// A thin square bar from one point to another.
    pub(super) fn park_bar(&mut self, mat: Mat, a: Vec3, b: Vec3, thick: f32) {
        let along = (b - a).normalize();
        let up = along.cross(Vec3::Y).cross(along).normalize_or(Vec3::X);
        self.mat(mat)
            .tilted_block((a + b) / 2.0, along, up, Vec3::new(a.distance(b), thick, thick));
    }

    pub(super) fn square_shades(&mut self) {
        let mut beams = Vec::new();
        for (k, &[x, z]) in COLUMNS.iter().enumerate() {
            // The way west, square to the line of the columns.
            let (before, after) = (
                Vec2::from(COLUMNS[k.saturating_sub(1)]),
                Vec2::from(COLUMNS[(k + 1).min(4)]),
            );
            let line = (after - before).normalize();
            let west = Vec2::new(-line.y, line.x);
            let west = if west.x > 0.0 { -west } else { west };
            // Alternate corners are higher, which twists each sail.
            let (east_high, west_high) = (4.0 + 0.5 * (k % 2) as f32, 4.0 + 0.5 * ((k + 1) % 2) as f32);
            let end = |out: f32, y: f32| Vec3::new(x + west.x * out, LAWN + y, z + west.y * out);
            let (east, far) = (end(-1.0, east_high), end(5.6, west_high));
            beams.push((east, far));
            self.park_pier([x, z], 1.8, LAWN - 0.3, LAWN + 0.5, Vec3::X);
            let top = east_high + (west_high - east_high) / 6.6;
            self.park_solid_box(
                WHITE,
                Vec3::new(x, LAWN + (0.5 + top) / 2.0, z),
                Vec3::X,
                Vec3::new(0.2, top - 0.5, 0.2),
            );
            let along = (far - east).normalize();
            let up = along.cross(Vec3::Y).cross(along).normalize();
            self.tinted(WHITE, |b| {
                b.tilted_block((east + far) / 2.0, along, up, Vec3::new(east.distance(far), 0.16, 0.12))
            });
        }
        for pair in beams.windows(2) {
            let ((e0, w0), (e1, w1)) = (pair[0], pair[1]);
            // The free edges curve in.
            let at = |u: f32, v: f32| {
                let inset = 0.16 * (std::f32::consts::PI * u).sin();
                let v = inset + v * (1.0 - 2.0 * inset);
                e0.lerp(w0, v).lerp(e1.lerp(w1, v), u) + Vec3::Y * 0.06
            };
            const N: usize = 10;
            self.tinted(0xBED6BE, |b| {
                for i in 0..N {
                    for j in 0..N {
                        let [u0, u1] = [i, i + 1].map(|i| i as f32 / N as f32);
                        let [v0, v1] = [j, j + 1].map(|j| j as f32 / N as f32);
                        let corners = [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)];
                        let normal = (corners[2] - corners[0])
                            .cross(corners[3] - corners[1])
                            .normalize_or(Vec3::Y);
                        let up = if normal.y < 0.0 { -normal } else { normal };
                        b.quad(corners, up);
                        b.quad(corners.map(|c| c - Vec3::Y * 0.01), -up);
                    }
                }
            });
        }
    }

    /// A light garden chair that faces `ahead`.
    fn park_cafe_chair(&mut self, base: Vec3, ahead: Vec3) {
        self.park_solid_box(WHITE, base + Vec3::Y * 0.45, ahead, Vec3::new(0.45, 0.05, 0.46));
        self.park_solid_box(
            WHITE,
            base - ahead * 0.21 + Vec3::Y * 0.72,
            ahead,
            Vec3::new(0.04, 0.42, 0.44),
        );
        let side = ahead.cross(Vec3::Y);
        for (f, s) in [(-0.2, -0.2), (-0.2, 0.2), (0.2, -0.2), (0.2, 0.2)] {
            self.park_solid_box(
                WHITE,
                base + ahead * f + side * s + Vec3::Y * 0.22,
                ahead,
                Vec3::new(0.04, 0.44, 0.04),
            );
        }
    }

    /// The park's ornamental lamp: a fluted black post on a flared foot, with a white acorn globe.
    fn park_acorn_lamp(&mut self, at: [f32; 2]) {
        let base = on_ground(at);
        let y = base.y;
        self.park_round(BLACK, at, 0.21, y - 0.1, y + 0.16);
        self.park_round(BLACK, at, 0.14, y + 0.16, y + 0.75);
        self.park_round(BLACK, at, 0.075, y + 0.75, y + 3.6);
        self.park_round(BLACK, at, 0.13, y + 3.6, y + 3.72);
        self.mat(Mat::LampWhite)
            .tuft(base + Vec3::Y * 3.98, Vec3::new(0.2, 0.3, 0.2));
        self.park_round(BLACK, at, 0.12, y + 4.24, y + 4.3);
        self.park_round(BLACK, at, 0.025, y + 4.3, y + 4.46);
    }

    pub(super) fn square_furniture(&mut self) {
        for at in LAMPS {
            self.park_acorn_lamp(at);
        }
        for (at, open) in CAFE {
            let base = on_ground(at);
            self.park_round(WHITE, at, 0.5, base.y + 0.72, base.y + 0.76);
            self.park_solid_box(WHITE, base + Vec3::Y * 0.36, Vec3::X, Vec3::new(0.08, 0.72, 0.08));
            for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                self.park_cafe_chair(base + way * 0.85, -way);
            }
            self.park_solid_box(WHITE, base + Vec3::Y * 1.55, Vec3::X, Vec3::new(0.04, 1.6, 0.04));
            let peak = base + Vec3::Y * 2.45;
            // Open: a square roof. Shut: a slender cone of folds.
            let (radius, hem, sides) = if open { (1.5, 2.05, 4) } else { (0.2, 1.3, 8) };
            self.tinted(UMBRELLA, |b| {
                for i in 0..sides {
                    let rim = |i: usize| {
                        let turn = Vec2::from_angle((i as f32 + 0.5) / sides as f32 * std::f32::consts::TAU) * radius;
                        base + Vec3::new(turn.x, hem, turn.y)
                    };
                    let (a, c) = (rim(i), rim(i + 1));
                    let normal = (c - a).cross(peak - a).normalize();
                    let out = if normal.dot((a + c) / 2.0 - base - Vec3::Y * hem) < 0.0 {
                        -normal
                    } else {
                        normal
                    };
                    b.triangle([a, c, peak], out);
                    b.triangle([a, c, peak], -out);
                }
            });
        }
        for at in sail_tables() {
            let base = on_ground(at);
            self.park_solid_box(0xC8C8C4, base + Vec3::Y * 0.73, Vec3::X, Vec3::new(0.8, 0.05, 0.8));
            self.park_solid_box(0xC8C8C4, base + Vec3::Y * 0.36, Vec3::X, Vec3::new(0.1, 0.72, 0.1));
            for way in [Vec3::Z, Vec3::NEG_Z] {
                self.park_cafe_chair(base + way * 0.68, -way);
            }
        }
        for at in BENCHES {
            let base = on_ground(at);
            for slat in 0..4 {
                self.park_solid_box(
                    BLACK,
                    base + Vec3::new(-0.2 + slat as f32 * 0.13, 0.45, 0.0),
                    Vec3::Z,
                    Vec3::new(1.8, 0.04, 0.1),
                );
            }
            for slat in 0..3 {
                self.park_solid_box(
                    BLACK,
                    base + Vec3::new(0.25 + slat as f32 * 0.03, 0.58 + slat as f32 * 0.14, 0.0),
                    Vec3::Z,
                    Vec3::new(1.8, 0.1, 0.04),
                );
            }
            for z in [-0.88, 0.0, 0.88] {
                self.park_solid_box(
                    BLACK,
                    base + Vec3::new(-0.18, 0.23, z),
                    Vec3::Z,
                    Vec3::new(0.05, 0.46, 0.05),
                );
                self.park_solid_box(
                    BLACK,
                    base + Vec3::new(0.27, 0.45, z),
                    Vec3::Z,
                    Vec3::new(0.05, 0.9, 0.05),
                );
                if z != 0.0 {
                    self.park_solid_box(
                        BLACK,
                        base + Vec3::new(0.02, 0.66, z),
                        Vec3::X,
                        Vec3::new(0.52, 0.05, 0.07),
                    );
                    self.park_solid_box(
                        BLACK,
                        base + Vec3::new(-0.2, 0.56, z),
                        Vec3::X,
                        Vec3::new(0.05, 0.2, 0.05),
                    );
                }
            }
        }
        for at in BINS {
            let y = on_ground(at).y;
            self.park_round(0x55595C, at, 0.3, y, y + 0.95);
            self.park_round(0x9A9EA0, at, 0.33, y + 0.95, y + 1.05);
        }
        // The machine yard's grey walls.
        let [x0, z0, x1, z1] = YARD;
        let outline = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
        let foot = outline.iter().map(|&p| map::ground(p.into())).fold(f32::MAX, f32::min);
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            let (a, b) = (Vec2::from(outline[a]), Vec2::from(outline[b]));
            let middle = (a + b) / 2.0;
            let way = (b - a).normalize();
            self.park_solid_box(
                0xA8A8A4,
                Vec3::new(middle.x, foot + 1.3, middle.y),
                Vec3::new(way.x, 0.0, way.y),
                Vec3::new(a.distance(b) + 0.3, 3.0, 0.3),
            );
        }
    }

    /// A young bare tree: a thin trunk and a few rising limbs.
    fn park_bare_tree(&mut self, at: [f32; 2], tall: f32, stems: usize) {
        let base = on_ground(at);
        let key = IVec2::new((at[0] * 10.0) as i32, (at[1] * 10.0) as i32);
        let low = if stems > 1 { 0.1 } else { tall * 0.4 };
        if stems == 1 {
            self.mat(Mat::Bark)
                .block(base + Vec3::Y * tall * 0.4, Vec3::X, Vec3::new(0.12, tall * 0.8, 0.12));
        }
        for i in 0..stems.max(7) {
            let turn = i as f32 * 2.4 + chance(key, i as u32);
            let way = Vec3::new(turn.cos(), 0.0, turn.sin());
            let from = base + Vec3::Y * (low + if stems > 1 { 0.0 } else { i as f32 * tall * 0.05 });
            let reach = 0.4 + 0.5 * chance(key, 20 + i as u32);
            let to = base + way * reach + Vec3::Y * tall * (0.75 + 0.25 * chance(key, 40 + i as u32));
            self.park_bar(Mat::Bark, from, to, 0.045);
            let fork = from.lerp(to, 0.6);
            self.park_bar(
                Mat::Bark,
                fork,
                fork + way.cross(Vec3::Y) * 0.35 + Vec3::Y * tall * 0.2,
                0.025,
            );
        }
    }

    pub(super) fn square_planting(&mut self) {
        // Small shrubs about 1.2 m apart in the straw.
        let beds: [&[[f32; 2]]; 7] = [
            // West.
            &[
                [-214.3, 252.0],
                [-204.4, 252.0],
                [-209.5, 266.0],
                [-209.8, 278.0],
                [-205.8, 292.0],
                [-206.3, 301.0],
                [-210.0, 306.0],
                [-214.3, 310.0],
            ],
            // Between the north walls.
            &[
                [-199.5, 243.0],
                [-177.0, 243.0],
                [-177.0, 245.5],
                [-182.0, 243.8],
                [-192.0, 243.8],
                [-198.0, 245.4],
            ],
            // North-east, between the inner and middle walls.
            &[
                [-171.9, 255.5],
                [-169.0, 259.5],
                [-167.6, 265.0],
                [-167.2, 270.8],
                [-167.9, 270.8],
                [-168.7, 266.0],
                [-170.4, 260.8],
            ],
            // South-east.
            &[
                [-168.0, 280.0],
                [-165.8, 280.0],
                [-165.8, 303.0],
                [-167.3, 303.8],
                [-172.2, 297.5],
                [-172.3, 294.0],
                [-169.6, 286.0],
            ],
            // South-west and south-east corners of the strip.
            &[
                [-208.0, 314.8],
                [-206.5, 311.5],
                [-197.5, 312.0],
                [-197.0, 316.0],
                [-209.0, 316.0],
            ],
            &[
                [-176.0, 312.0],
                [-170.0, 309.5],
                [-167.5, 312.5],
                [-167.5, 316.0],
                [-176.0, 316.0],
            ],
            // In the south-east curl.
            &[
                [-175.0, 308.0],
                [-173.0, 306.5],
                [-171.0, 307.0],
                [-169.0, 309.5],
                [-172.0, 310.0],
            ],
        ];
        for bed in beds {
            for i in 0..45 {
                for j in 0..70 {
                    let cell = IVec2::new(i, j);
                    let p = Vec2::new(
                        -214.0 + i as f32 * 1.2 + chance(cell, 61) * 0.4,
                        242.8 + j as f32 * 1.15 + chance(cell, 62) * 0.4,
                    );
                    if !contains(bed, p) {
                        continue;
                    }
                    let size = 0.18 + 0.12 * chance(cell, 63);
                    self.tinted(0x3C5532, |b| {
                        b.tuft(
                            on_ground(p.into()) + Vec3::Y * size * 0.7,
                            Vec3::new(size, size * 0.8, size),
                        )
                    });
                }
            }
        }
        // A row of narrow evergreens behind the west wall.
        for i in 0..17 {
            let base = on_ground([-211.5, 254.0 + i as f32 * 2.8]);
            self.tinted(0x284228, |b| {
                b.cone(base + Vec3::Y * 0.3, 0.45, 3.8);
                b.tuft(base + Vec3::Y * 1.3, Vec3::new(0.38, 1.2, 0.38));
            });
        }
        for at in STREET_TREES {
            self.park_bare_tree(at, 5.0, 1);
        }
        for at in SHRUB_TREES {
            self.park_bare_tree(at, 3.2, 4);
        }
    }
}

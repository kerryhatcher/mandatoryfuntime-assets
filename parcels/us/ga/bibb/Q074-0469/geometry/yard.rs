//! The side towards the yard and the Emergency Operations Center: the ledge along the wall, the porch of the old jail's
//! booking entrance, the outside door of the jail, and the metal stair of the station's wing.

use super::{
    hall::{IRON, TRIM, WALL, WEST},
    shapes::Face,
    *,
};

const CONCRETE: u32 = 0xa79f90;
const POST: u32 = 0xd9b45c;
const DARK: u32 = 0x23262a;

/// The ledge: its north end, the higher part south of that, and where that turns the corner.
const LEDGES: [([f32; 4], f32); 3] = [
    ([-208.25, 375.5, WEST - 0.01, 387.0], NORTH_LEDGE),
    ([-208.1, 387.0, WEST - 0.01, 398.3], SOUTH_LEDGE),
    ([WEST - 0.01, 396.51, -204.6, 398.3], SOUTH_LEDGE),
];
pub const NORTH_LEDGE: f32 = -0.42;
pub const SOUTH_LEDGE: f32 = -0.34;

/// The booking entrance's porch, and how thick its walls are.
const PORCH: [f32; 4] = [-207.7, 382.1, WEST, 383.8];
const SIDE: f32 = 0.16;
const PORCH_ROOF: [f32; 2] = [1.78, 1.96];
/// The walls that hold up the two beds north of the side door, with the heights of their tops. A walk goes up to Poplar
/// Street between them.
const RETAINING: [([f32; 4], f32); 4] = [
    ([-217.25, 375.12, -211.3, 375.37], 2.3),
    ([-211.55, 368.0, -211.3, 375.12], 2.3),
    ([-209.9, 375.12, WEST, 375.37], 1.6),
    ([-209.9, 366.5, -209.65, 375.12], 1.6),
];
/// That walk: its sides, its steps from the foot to the top one, and the slope from there.
const WALK: [f32; 2] = [-211.3, -209.9];
const STEPS: [(f32, f32); 2] = [(376.1, -0.55), (372.2, 1.33)];
const SLOPE: [(f32, f32); 2] = [(372.2, 1.33), (362.0, 1.62)];
/// The drum of the fan beside the jail's door: along the wall, its height, radius, and how far it stands out.
const FAN: [f32; 4] = [391.8, 1.75, 0.34, 0.8];
/// The metal stair: from its foot to the landing, along that, and up to the roof of the wing.
const STAIR_X: [f32; 2] = [-209.3, -208.1];
const STAIR: [(f32, f32); 4] = [(402.7, -0.6), (405.5, 1.05), (406.7, 1.05), (409.65, 3.3)];

fn posts() -> impl Iterator<Item = (f32, f32)> {
    [PORCH[1] + 0.25, PORCH[3] - 0.15].into_iter().map(|z| (-207.95, z))
}

impl Scene {
    pub(super) fn ch_yard(&mut self) {
        let low = foot();
        for ([x0, z0, x1, z1], top) in LEDGES {
            self.ch_cuboid(CONCRETE, [x0, x1], [z0, z1], [low, top]);
        }
        self.ch_booking_porch();
        self.ch_ledge_things();
        self.ch_wing_stair();
        // The walls north of the side door, and the clipped hedge and palmettos on the bed by the building.
        for ([x0, z0, x1, z1], top) in RETAINING {
            self.ch_cuboid(WALL, [x0, x1 - 0.01], [z0, z1], [low, top]);
        }
        self.ch_walk();
        for i in 0..5 {
            let p = at(-209.2 + i as f32 * 0.4, 374.0, 2.0);
            self.mat(Mat::DarkLeaf).tuft(p, Vec3::new(0.45, 0.85, 0.8));
        }
        for (x, h) in [(-207.6, 2.1), (-206.95, 1.7)] {
            for i in 0..9 {
                let way = Vec2::from_angle(i as f32 / 9.0 * std::f32::consts::TAU);
                let from = at(x, 374.6, h - 0.3);
                self.mat(Mat::FreshLeaf).tuft(
                    from + Vec3::new(way.x * 0.28, 0.25 + (i % 3) as f32 * 0.12, way.y * 0.28),
                    Vec3::new(0.22, 0.05, 0.22),
                );
            }
        }
    }

    /// The walk between the beds: a flight of steps up from the yard, then a slope towards Poplar Street.
    fn ch_walk(&mut self) {
        let low = foot();
        let sides = [WALK[0] + 0.005, WALK[1] - 0.005];
        let [(z0, h0), (z1, h1)] = STEPS;
        for i in 0..12 {
            let [a, b] = [i, i + 1].map(|i| i as f32 / 12.0);
            let top = h0 + (h1 - h0) * b;
            self.ch_cuboid(CONCRETE, sides, [z0 + (z1 - z0) * a, z0 + (z1 - z0) * b], [low, top]);
        }
        let [(z0, h0), (z1, h1)] = SLOPE;
        let plan = [
            Vec2::new(sides[0], z0),
            Vec2::new(sides[1], z0),
            Vec2::new(sides[1], z1),
            Vec2::new(sides[0], z1),
        ];
        self.ch_wedge(CONCRETE, plan, low, [h0, h0, h1, h1]);
    }

    /// A box of a porch, open to the yard, with a steel door and two wooden posts before it.
    fn ch_booking_porch(&mut self) {
        let low = foot();
        let [x0, z0, x1, z1] = PORCH;
        let x1 = x1 - 0.005;
        self.ch_cuboid(WALL, [x0, x1], [z0, z0 + SIDE], [low, PORCH_ROOF[0]]);
        self.ch_cuboid(WALL, [x0, x1], [z1 - SIDE, z1], [low, PORCH_ROOF[0]]);
        self.ch_cuboid(TRIM, [x0 - 0.06, x1], [z0 - 0.06, z1 + 0.06], PORCH_ROOF);
        let middle = (z0 + z1) / 2.0;
        self.ch_cuboid(
            0xf4ecd0,
            [-207.15, -206.95],
            [middle - 0.1, middle + 0.1],
            [PORCH_ROOF[0] - 0.07, PORCH_ROOF[0] - 0.005],
        );
        for (x, z) in posts() {
            self.ch_cuboid(POST, [x - 0.07, x + 0.07], [z - 0.07, z + 0.07], [low, 0.8]);
        }
    }

    /// The fan beside the jail's door, and what stands on the ledge.
    fn ch_ledge_things(&mut self) {
        let [along, height, radius, out] = FAN;
        let west = Face::West(WEST);
        let rim = |i: usize, d: f32, r: f32| {
            let way = Vec2::from_angle(i as f32 / 14.0 * std::f32::consts::TAU);
            (
                west.point(along + way.x * r, height + way.y * r, d),
                Vec3::new(0.0, way.y, way.x),
            )
        };
        for i in 0..14 {
            let ((a, u), (b, v)) = (rim(i, 0.0, radius), rim(i + 1, 0.0, radius));
            let ((c, _), (d, _)) = (rim(i + 1, out, radius), rim(i, out, radius));
            self.tinted(TRIM, |s| s.quad([a, b, c, d], (u + v).normalize()));
            let hub = west.point(along, height, out);
            self.tinted(TRIM, |s| s.triangle([hub, d, c], west.out()));
            let ((p, _), (q, _)) = (rim(i, out + 0.01, radius * 0.86), rim(i + 1, out + 0.01, radius * 0.86));
            self.tinted(0x59605f, |s| {
                s.triangle([west.point(along, height, out + 0.01), p, q], west.out())
            });
        }
        // An iron bench, a pot for cigarette ends, the lid of a drain and two bins.
        for h in [0.02, 0.2, 0.32, 0.44] {
            let x = if h < 0.1 { [-207.05, -206.6] } else { [-206.62, -206.57] };
            self.ch_cuboid(0xb9ada0, x, [386.8, 388.1], [h, h + 0.05]);
        }
        for z in [386.85, 388.0] {
            self.ch_cuboid(0xb9ada0, [-207.05, -207.0], [z, z + 0.05], [SOUTH_LEDGE - 0.1, 0.02]);
            self.ch_cuboid(0xb9ada0, [-206.62, -206.57], [z, z + 0.05], [SOUTH_LEDGE - 0.1, 0.5]);
        }
        self.ch_round(
            DARK,
            -207.15,
            386.05,
            [NORTH_LEDGE, NORTH_LEDGE + 0.36],
            [0.14, 0.2],
            10,
        );
        self.ch_round(DARK, -207.15, 386.05, [NORTH_LEDGE + 0.36, 0.55], [0.025, 0.025], 6);
        self.ch_round(
            0x4a4640,
            -207.35,
            397.6,
            [SOUTH_LEDGE, SOUTH_LEDGE + 0.04],
            [0.42, 0.4],
            14,
        );
        for x in [-205.7, -204.93] {
            self.ch_cuboid(0x24382c, [x - 0.26, x + 0.26], [396.8, 397.35], [SOUTH_LEDGE, 0.6]);
            self.ch_cuboid(0x1c2c22, [x - 0.3, x + 0.3], [396.76, 397.42], [0.6, 0.68]);
        }
    }

    /// The black stair in the notch of the station's wing, up to its roof.
    fn ch_wing_stair(&mut self) {
        let [x0, x1] = STAIR_X;
        for w in STAIR.windows(2) {
            let ((z0, h0), (z1, h1)) = (w[0], w[1]);
            let count = if h0 == h1 {
                1
            } else {
                ((h1 - h0) / 0.18).round() as usize
            };
            for i in 0..count {
                let [t0, t1] = [i, i + 1].map(|i| i as f32 / count as f32);
                let top = h0 + (h1 - h0) * t1;
                self.ch_cuboid(
                    IRON,
                    [x0 + 0.05, x1 - 0.05],
                    [z0 + (z1 - z0) * t0, z0 + (z1 - z0) * t1],
                    [top - 0.05, top],
                );
            }
            for x in [x0, x1] {
                for up in [-0.12, 0.35, 0.6, 0.85, 1.1] {
                    self.ch_bar(
                        IRON,
                        at(x, z0, h0 + up),
                        at(x, z1, h1 + up),
                        if up < 0.0 { 0.16 } else { 0.045 },
                    );
                }
                self.ch_bar(IRON, at(x, z1, h1 - 0.1), at(x, z1, h1 + 1.1), 0.06);
            }
        }
        for (z, h) in [STAIR[1], STAIR[2]] {
            for x in STAIR_X {
                self.ch_bar(IRON, at(x, z, foot()), at(x, z, h), 0.1);
            }
        }
        // The railing round the landing on the roof, open towards it.
        let [z0, z1] = [STAIR[3].0, STAIR[3].0 + 1.25];
        for x in STAIR_X {
            for up in [0.35, 0.6, 0.85, 1.1] {
                self.ch_bar(IRON, at(x, z0, 3.3 + up), at(x, z1, 3.3 + up), 0.045);
            }
            self.ch_bar(IRON, at(x, z1, 3.25), at(x, z1, 4.4), 0.06);
        }
        self.ch_bar(IRON, at(x0, STAIR[1].0, -0.5), at(x0, STAIR[2].0, 1.1), 0.05);
        self.ch_bar(IRON, at(x0, STAIR[2].0, -0.5), at(x0, STAIR[1].0, 1.1), 0.05);
    }
}

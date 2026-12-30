//! The old fire station at the south end of the block, now 545 First Street, with its wing and yard.

use super::{
    hall::*,
    shapes::{Face, rectangle},
    *,
};

/// The front on 1st Street, and the north and south ends.
pub const FRONT_X: f32 = -174.4;
pub const NORTH: f32 = 401.4;
pub const SOUTH: f32 = 418.3;
pub const BACK_X: f32 = -196.9;
const MIDDLE: f32 = 409.85;
/// The ways in at the front and the back: from and to in z.
pub const DOOR: [f32; 2] = [MIDDLE - 0.82, MIDDLE + 0.82];
pub const BACK_DOOR: [f32; 2] = [410.4, 411.45];
const WOOD_PIPE: u32 = 0x8a6f55;

/// The wing and mechanical rooms behind it, with the heights of their roofs.
pub const WINGS: [([f32; 4], f32); 2] = [
    ([-208.0, 403.0, BACK_X, 418.5], 3.2),
    ([-210.8, 409.7, -208.0, 418.5], 3.32),
];

/// The height of the ground by the front door. Heights of the station are counted from it.
pub fn ground() -> f32 {
    ground_at(-173.6, MIDDLE)
}

impl Scene {
    pub(super) fn ch_station_shell(&mut self) {
        let g = ground();
        let foot = foot();
        let plan = rectangle([BACK_X, NORTH, FRONT_X, SOUTH]);
        let (top, link, annex) = (g + 10.0, 3.7, inside::ANNEX_FLOOR);
        let front = [[DOOR[0], DOOR[1], foot, annex + 2.2]];
        let bridge = [[BRIDGE_DOORS[1][0], BRIDGE_DOORS[1][1], PORCH, PORCH + 2.2]];
        // Nothing is drawn where the link's roof, its stair and the wing cover the wall, as rooms go on behind.
        for (face, span, heights, holes) in [
            (Face::East(FRONT_X), [NORTH, SOUTH], [foot, top], &front[..]),
            (Face::South(SOUTH), [BACK_X, FRONT_X], [foot, top], &[]),
            (Face::West(BACK_X), [NORTH, SOUTH], [3.1, top], &[]),
            (Face::West(BACK_X), [NORTH, 403.0], [foot, 3.1], &[]),
            (Face::North(NORTH), [BACK_X, -196.0], [foot, 2.66], &[]),
            (Face::North(NORTH), [BACK_X, -194.55], [2.66, top], &bridge),
            (Face::North(NORTH), [-194.55, -188.55], [6.4, top], &[]),
            (Face::North(NORTH), [-188.55, LINK_EAST], [link - 0.1, top], &[]),
            (Face::North(NORTH), [LINK_EAST, FRONT_X], [foot, top], &[]),
        ] {
            self.ch_wall_with_holes(face, span, heights, holes);
        }
        let base = base();
        self.tinted(ROOF, |b| b.sheet(&plan, base + g + 9.6, true));
        for (plan, tall) in WINGS {
            self.tinted(ROOF, |b| b.sheet(&rectangle(plan), base + tall - 0.03, true));
            self.ch_slab(
                TRIM,
                Face::West(plan[0]),
                [plan[1], plan[3]],
                [tall - 0.3, tall],
                [0.0, 0.05],
            );
        }
        let [([x0, z0, x1, z1], tall), ([x2, z2, x3, z3], low)] = WINGS;
        let back = [[BACK_DOOR[0], BACK_DOOR[1], foot, inside::LANE_FLOOR + 2.2]];
        for (face, span, heights, holes) in [
            (Face::North(z0), [x0, x1], [foot, tall], &[][..]),
            (Face::South(z1), [x0, x1], [foot, tall], &[]),
            (Face::West(x0), [z0, z2], [foot, tall], &[]),
            (Face::West(x2), [z2, z3], [foot, low], &back[..]),
            (Face::North(z2), [x2, x3], [foot, low], &[]),
            (Face::South(z3), [x2, x3], [foot, low], &[]),
        ] {
            self.ch_wall_with_holes(face, span, heights, holes);
        }
        // The entablature and cornice, on the front and both ends.
        for face in [
            Face::East(FRONT_X),
            Face::North(NORTH),
            Face::South(SOUTH),
            Face::West(BACK_X),
        ] {
            let span = match face {
                Face::East(_) | Face::West(_) => [NORTH, SOUTH],
                _ => [BACK_X, FRONT_X],
            };
            let longer = |by: f32| [span[0] - by, span[1] + by];
            self.ch_slab(TRIM, face, longer(0.08), [g + 8.2, g + 8.34], [0.0, 0.14]);
            self.ch_slab(TRIM, face, longer(0.3), [g + 10.0, g + 10.18], [-0.4, 0.3]);
            self.ch_slab(TRIM, face, longer(0.5), [g + 10.18, g + 10.4], [-0.4, 0.5]);
        }
        // The low pediments on the front and the back.
        let (low, high) = (g + 10.4, g + 11.5);
        let half = (SOUTH - NORTH) / 2.0;
        let corners = |x: f32| [at(x, NORTH, low), at(x, SOUTH, low), at(x, MIDDLE, high)];
        for (x, side) in [(FRONT_X, -1.0), (FRONT_X, 1.0), (BACK_X, -1.0), (BACK_X, 1.0)] {
            let out = if x == FRONT_X { 1.0 } else { -1.0 };
            if side > 0.0 {
                self.tinted(TRIM, |b| b.triangle(corners(x + out * 0.05), Vec3::X * out));
                self.tinted(TRIM, |b| b.triangle(corners(x - out * 0.35), Vec3::NEG_X * out));
            }
            let x = x + out * 0.02;
            let (from, to) = (at(x, MIDDLE + side * (half + 0.4), low), at(x, MIDDLE, high + 0.05));
            let along = (to - from).normalize();
            let square = Vec3::X.cross(along).normalize();
            let square = if square.y < 0.0 { -square } else { square };
            self.tinted(TRIM, |b| {
                b.tilted_block(
                    (from + to) / 2.0,
                    along,
                    square,
                    Vec3::new(from.distance(to), 0.24, 0.9),
                )
            });
        }
        // The white eight-sided lantern on the roof.
        let (x, z) = (-185.7, 409.4);
        let corner = |i: usize, grown: f32| {
            let (w, d, c) = (3.15 + grown, 3.2 + grown, 0.95);
            let points = [
                (w - c, -d),
                (w, -d + c),
                (w, d - c),
                (w - c, d),
                (-w + c, d),
                (-w, d - c),
                (-w, -d + c),
                (-w + c, -d),
            ];
            Vec2::new(x + points[i % 8].0, z + points[i % 8].1)
        };
        for (grown, h0, h1) in [(0.0, 9.2, 11.6), (0.18, 11.6, 11.8)] {
            let outline: Vec<[f32; 2]> = (0..8).map(|i| corner(i, grown).into()).collect();
            self.ch_prism(0xc2beb4, &outline, [g + h0, g + h1], false, true);
        }
        let tip = at(x, z, g + 13.6);
        for i in 0..8 {
            let [a, b] = [i, i + 1].map(|i| corner(i, 0.18)).map(|p| at(p.x, p.y, g + 11.8));
            let normal = (b - a).cross(tip - a).normalize();
            let normal = if normal.y < 0.0 { -normal } else { normal };
            self.tinted(0xc2beb4, |batch| batch.triangle([a, b, tip], normal));
        }
    }

    pub(super) fn ch_station_details(&mut self) {
        let g = ground();
        let front = Face::East(FRONT_X);
        // Four pilasters, and a flat ledge over each of the three bays between them.
        let pilasters = [[401.4, 402.9], [406.6, 407.6], [412.5, 413.5], [416.8, 418.3]];
        for span in pilasters {
            self.ch_slab(WALL, front, span, [g - 0.5, g + 8.05], [0.0, 0.12]);
            self.ch_slab(
                TRIM,
                front,
                [span[0] - 0.06, span[1] + 0.06],
                [g + 8.0, g + 8.2],
                [0.0, 0.18],
            );
        }
        for bay in pilasters.windows(2) {
            self.ch_slab(TRIM, front, [bay[0][1], bay[1][0]], [g + 3.95, g + 4.25], [0.0, 0.25]);
            self.ch_slab(LINE, front, [bay[0][1], bay[1][0]], [g + 3.87, g + 3.95], [0.0, 0.02]);
            self.ch_slab(LINE, front, [bay[0][1], bay[1][0]], [g + 8.12, g + 8.2], [0.0, 0.02]);
        }
        for z in [416.5, 413.8, 412.2, 407.8, 406.2, 403.3] {
            self.ch_wall_lantern(front, z, g + 3.0);
        }
        for z in [402.5, 417.2] {
            self.ch_ring(0xc9c3b4, front, z, g + 9.15, 0.3, 0.1, 0.02);
            self.ch_ring(TRIM, front, z, g + 9.15, 0.3, 0.04, 0.04);
        }
        let edge = Face::East(FRONT_X + 0.1);
        self.ch_palmette(edge, MIDDLE, g + 11.5, 1.0, 0.95, 0.0);
        // The corner at the south is on the left of whoever looks at the front, and the one at the north on the right.
        self.ch_palmette(edge, SOUTH - 0.3, g + 10.45, 0.7, 0.8, 1.0);
        self.ch_palmette(edge, NORTH + 0.3, g + 10.45, 0.7, 0.8, -1.0);
        self.ch_entrance(front, g);
        // Heads of the parapet, seen from the roof side.
        // On the north they begin over the bridge, the stair and the link's roof.
        for (face, feet) in [
            (Face::South(SOUTH), [g - 1.5; 4]),
            (Face::North(NORTH), [5.9, 6.5, 3.65, g - 1.5]),
        ] {
            for (x, foot) in [-196.2, -189.0, -182.0, -175.1].into_iter().zip(feet) {
                self.ch_slab(WALL, face, [x - 0.7, x + 0.7], [foot, g + 8.05], [0.0, 0.12]);
                self.ch_slab(TRIM, face, [x - 0.76, x + 0.76], [g + 8.0, g + 8.2], [0.0, 0.18]);
            }
        }
        let south = Face::South(SOUTH);
        for x in [-193.9, -191.6, -186.6, -184.4, -179.7, -177.4] {
            for (h0, h1) in [(1.1, 3.0), (5.0, 6.9)] {
                let low = ground_at(x, SOUTH + 0.5);
                self.ch_window(south, x, 1.0, [low + h0, low + h1], 2);
            }
        }
        for x in [-192.5, -185.5] {
            self.ch_window(Face::North(NORTH), x, 0.9, [g + 5.2, g + 6.9], 1);
        }
        self.ch_station_back(g);
        // Doors in the wing and the mechanical rooms, and the boundary wall of the yard.
        for (face, along) in [(Face::South(418.5), -202.5), (Face::North(403.0), -200.0)] {
            let p = face.plan(along, 0.3);
            let low = ground_at(p.x, p.y);
            self.ch_slab(
                TRIM,
                face,
                [along - 0.6, along + 0.6],
                [low - 0.2, low + 2.3],
                [0.0, 0.04],
            );
            self.ch_slab(
                0x55524a,
                face,
                [along - 0.5, along + 0.5],
                [low, low + 2.2],
                [0.0, 0.06],
            );
        }
        // The rear block's own door, under a hood of white metal, and two dark openings beside it.
        let rear = Face::West(-210.8);
        let low = ground_at(-211.2, 412.9);
        for z in [413.65, 416.3] {
            self.ch_slab(0x2c2e31, rear, [z - 0.5, z + 0.5], [low - 0.2, low + 2.15], [0.0, 0.03]);
        }
        let eave = |z: f32, d: f32, h: f32| rear.point(z, low + h, d);
        let (a, b, c, d) = (
            eave(409.72, 0.95, 2.2),
            eave(412.05, 0.95, 2.2),
            eave(411.5, 0.0, 2.95),
            eave(410.35, 0.0, 2.95),
        );
        let (e, f) = (eave(409.72, 0.0, 2.2), eave(412.05, 0.0, 2.2));
        let out = Vec3::new(-0.8, 0.95, 0.0).normalize();
        self.tinted(TRIM, |s| {
            s.quad([a, b, c, d], out);
            s.triangle([a, d, e], Vec3::new(0.0, 0.6, -0.8));
            s.triangle([b, f, c], Vec3::new(0.0, 0.6, 0.8));
            s.quad([a, e, f, b], Vec3::NEG_Y);
        });
        self.ch_slab(TRIM, rear, [409.72, 412.05], [low + 2.08, low + 2.2], [0.9, 0.95]);
        self.ch_wall_lantern(rear, 410.1, low + 1.75);
        // The retaining wall: low by the stair, higher at the corner, and up again along the lane.
        let top = |z: f32| 0.5 + (z - 403.0) / 15.4;
        for i in 0..6 {
            let [a, b] = [i, i + 1].map(|i| Vec2::new(-210.6, 403.0).lerp(Vec2::new(-213.6, 418.4), i as f32 / 6.0));
            let side = (b - a).normalize().perp() * 0.14;
            self.ch_wedge(
                WALL,
                [a - side, a + side, b + side, b - side],
                foot(),
                [top(a.y), top(a.y), top(b.y), top(b.y)],
            );
        }
        let [z0, z1] = [418.13, 418.4];
        for ([x0, x1], [h0, h1]) in [([-213.5, -212.4], [1.5, 2.05]), ([-212.4, -210.79], [2.05, 2.05])] {
            self.ch_wedge(
                WALL,
                [
                    Vec2::new(x0, z0),
                    Vec2::new(x0, z1),
                    Vec2::new(x1, z1),
                    Vec2::new(x1, z0),
                ],
                foot(),
                [h0, h0, h1, h1],
            );
        }
    }

    /// The back of the station over the roof of its wing, and what stands on that roof.
    fn ch_station_back(&mut self, g: f32) {
        let back = Face::West(BACK_X);
        for span in [[401.4, 403.0], [406.35, 407.35], [412.15, 413.1], [416.5, 418.3]] {
            self.ch_slab(WALL, back, span, [3.0, g + 8.05], [0.0, 0.12]);
            self.ch_slab(
                TRIM,
                back,
                [span[0] - 0.06, span[1] + 0.06],
                [g + 8.0, g + 8.2],
                [0.0, 0.18],
            );
        }
        for z in [402.3, 417.3] {
            self.ch_ring(0xc9c3b4, back, z, g + 9.15, 0.3, 0.1, 0.02);
            self.ch_ring(TRIM, back, z, g + 9.15, 0.3, 0.04, 0.04);
        }
        let edge = Face::West(BACK_X - 0.1);
        self.ch_palmette(edge, MIDDLE, g + 11.5, 1.0, 0.95, 0.0);
        self.ch_palmette(edge, NORTH + 0.3, g + 10.45, 0.7, 0.8, 1.0);
        self.ch_palmette(edge, SOUTH - 0.3, g + 10.45, 0.7, 0.8, -1.0);
        self.ch_slab(0x33363a, back, [408.45, 409.45], [3.2, 5.8], [0.0, 0.05]);
        self.ch_window(back, 404.75, 1.0, [4.5, 6.3], 2);
        self.ch_slab(TRIM, back, [414.55, 414.63], [3.2, 6.2], [0.0, 0.08]);
        // Two air conditioners on their stands, a vent pipe and the bent pipe along the south edge.
        for ([x0, x1], [z0, z1], [h0, h1], stand) in [
            ([-203.6, -201.9], [410.4, 412.7], [4.05, 5.1], [410.9, 412.3]),
            ([-204.4, -203.2], [414.6, 415.8], [3.5, 4.3], [414.7, 415.7]),
        ] {
            self.ch_cuboid(0x77777a, [x0, x1], [z0, z1], [h0, h1]);
            self.ch_cuboid(0xb4b8ba, [x0 + 0.2, x1 - 0.2], stand, [3.1, h0]);
            self.ch_cuboid(
                0x4a4c50,
                [x0 - 0.01, x0 + 0.05],
                [(z0 + z1) / 2.0, z1 - 0.1],
                [h0 + 0.12, h1 - 0.12],
            );
        }
        self.ch_round(WOOD_PIPE, -204.2, 413.3, [3.1, 3.7], [0.07, 0.07], 8);
        for (a, b) in [
            (at(-210.4, 418.62, 0.4), at(-210.4, 418.62, 3.75)),
            (at(-210.4, 418.62, 3.75), at(-210.4, 418.1, 3.75)),
            (at(-210.4, 418.1, 3.75), at(-203.5, 418.1, 3.75)),
        ] {
            self.ch_bar(WALL, a, b, 0.13);
        }
        for x in [-208.6, -206.2, -203.8] {
            self.ch_bar(WALL, at(x, 418.1, 3.15), at(x, 418.1, 3.75), 0.08);
        }
    }

    /// The glazed front door, with the county's seals and the number over it.
    fn ch_entrance(&mut self, front: Face, g: f32) {
        const FRAME: u32 = 0x26282a;
        let pane = |scene: &mut Scene, z0: f32, z1: f32, h0: f32, h1: f32| {
            scene.ch_slab(0x1d252c, front, [z0, z1], [g + h0, g + h1], [0.045, 0.07])
        };
        for (span, heights) in [
            ([MIDDLE - 1.7, DOOR[0]], [g - 0.2, g + 3.7]),
            ([DOOR[1], MIDDLE + 1.7], [g - 0.2, g + 3.7]),
            (DOOR, [g + 2.21, g + 3.7]),
        ] {
            self.ch_slab(FRAME, front, span, heights, [0.0, 0.05]);
        }
        for (z0, z1) in [(-1.64, -0.9), (0.9, 1.64)] {
            pane(self, MIDDLE + z0, MIDDLE + z1, 0.15, 2.2);
            pane(self, MIDDLE + z0, MIDDLE + z1, 2.3, 2.55);
            pane(self, MIDDLE + z0, MIDDLE + z1, 2.65, 3.62);
        }
        pane(self, MIDDLE - 0.82, MIDDLE + 0.82, 2.65, 3.62);
        let seal = [
            Shape::Ellipse(0xd8d8d4, [30.0, 30.0], [30.0, 30.0], 0.0),
            Shape::Ellipse(0x4a6a8a, [30.0, 30.0], [25.0, 25.0], 0.0),
            Shape::Ellipse(0xd8d8d4, [30.0, 30.0], [18.0, 18.0], 0.0),
            Shape::Ellipse(0x4a7a50, [30.0, 33.0], [11.0, 9.0], 0.0),
            Shape::Text(0x1c3040, "MACON", [30.0, 20.0], 0.7),
        ];
        let number = [
            Shape::Text(0xf0f0ec, "545", [80.0, 14.0], 3.0),
            Shape::Text(0xf0f0ec, "FIRST STREET MACON, GA 31201", [80.0, 34.0], 0.9),
        ];
        let mut put = |z: f32, aside: f32, h: f32, size: [f32; 2], scale: f32, shapes: &[Shape]| {
            let corner = front.point(front.aside(z, aside), g + h, 0.085);
            self.picture(
                Place {
                    corner,
                    right: front.right(),
                    down: Vec3::NEG_Y,
                    out: front.out(),
                },
                size,
                scale,
                0.7,
                shapes,
            );
        };
        for side in [-1.27, 1.27] {
            put(MIDDLE, side - 0.3, 3.45, [60.0, 60.0], 0.01, &seal);
        }
        put(MIDDLE, -0.8, 3.45, [160.0, 40.0], 0.01, &number);
    }
}

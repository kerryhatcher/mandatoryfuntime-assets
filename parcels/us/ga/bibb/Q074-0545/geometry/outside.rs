//! The restaurant and its neighbour from the street: the mural, the front with its awning and signs, and the roofs.

use super::*;
use crate::city::world::art::{Place, Shape};

/// The height of the neighbouring building's parapet.
pub const NEIGHBOUR: f32 = 9.0;

/// The hanging sign: the mushroom and the restaurant's name on white.
fn hanging_sign() -> Vec<Shape> {
    let ink = 0x14141a;
    let mut shapes = vec![Shape::rect(0xf2f0ea, [0.0, 0.0, 150.0, 100.0])];
    shapes.push(Shape::Poly(
        ink,
        vec![
            [55.0, 34.0],
            [60.0, 18.0],
            [68.0, 9.0],
            [75.0, 7.0],
            [83.0, 9.0],
            [91.0, 18.0],
            [97.0, 34.0],
            [84.0, 40.0],
            [79.0, 37.0],
            [81.0, 52.0],
            [92.0, 56.0],
            [58.0, 56.0],
            [71.0, 52.0],
            [72.0, 37.0],
            [67.0, 40.0],
        ],
    ));
    shapes.push(Shape::Text(ink, "H&H", [75.0, 68.0], 2.6));
    shapes.push(Shape::Text(ink, "RESTAURANT", [75.0, 87.0], 2.2));
    for (y, colour) in [(30.0, 0x2a6ac0), (44.0, 0x1c9c6c)] {
        for x in [14.0, 136.0] {
            shapes.push(Shape::Poly(
                colour,
                vec![[x - 10.0, y], [x, y - 5.0], [x + 10.0, y], [x, y + 5.0]],
            ));
        }
    }
    shapes
}

impl Scene {
    /// Draws what is seen from the street. The mural's squares are `cell` pixels of its 2070 wide.
    pub(super) fn hh_restaurant_outside(&mut self, cell: f32) {
        let floor = floor();
        let out = flat(-across());
        let along = flat(back());
        let foot = [CORNER, FAR, INNER, Vec2::new(-379.3, 553.2)]
            .into_iter()
            .map(map::ground)
            .fold(floor, f32::min)
            - 1.0;
        // The mural, just proud of its wall, and the brick of the wall behind it.
        let scale = LENGTH / mural::SIZE[0];
        let top = mural::SIZE[1] * scale;
        // It climbs with the parking lot.
        let base = map::ground(CORNER) - floor;
        let climb = rise() * LENGTH;
        let corner = spot(0.0, -0.012, base + top);
        self.picture(
            Place {
                corner,
                right: along + Vec3::Y * rise(),
                down: Vec3::NEG_Y,
                out,
            },
            mural::SIZE,
            scale,
            cell,
            &mural::mural(),
        );
        self.mat(Mat::OrangeBrick).quad(
            [
                spot(0.0, -0.005, foot - floor),
                spot(LENGTH, -0.005, foot - floor),
                spot(LENGTH, -0.005, base + climb + top),
                spot(0.0, -0.005, base + top),
            ],
            out,
        );
        // The chimney that stands against its far end.
        self.hh_room_box(
            Mat::OrangeBrick,
            [LENGTH - 0.9, LENGTH, -0.35, 0.4],
            4.3 + climb,
            8.6 + climb,
        );
        // The roof and its plant.
        for outline in [plan([0.0, BACK, 0.0, WIDTH]), rear()] {
            self.mat(Mat::Roof).sheet(&outline, floor + ROOF - 0.2, true);
        }
        self.mat(Mat::RedBrick).block(
            Vec3::new(-367.5, floor + ROOF - 0.04, 536.5),
            along,
            Vec3::new(1.6, 0.32, 1.0),
        );
        self.mat(Mat::OrangeBrick).walls(&rear(), foot, floor + ROOF);
        self.hh_front_of_restaurant(foot);
        self.hh_neighbouring_building(foot);
    }

    fn hh_front_of_restaurant(&mut self, foot: f32) {
        let floor = floor();
        let out = flat(-back());
        let [d0, d1] = DOOR;
        let (w0, w1) = (3.7, 6.9);
        // The brick front, with the doorway and the window left open.
        self.hh_room_box(Mat::OrangeBrick, [0.0, WALL, 0.0, d0], foot - floor, ROOF + 0.3);
        self.hh_room_box(Mat::OrangeBrick, [0.0, WALL, d0, d1], 2.25, ROOF + 0.3);
        self.hh_room_box(Mat::OrangeBrick, [0.0, WALL, d1, w0], foot - floor, ROOF + 0.3);
        self.hh_room_box(Mat::OrangeBrick, [0.0, WALL, w0, w1], foot - floor, 0.8);
        self.hh_room_box(Mat::OrangeBrick, [0.0, WALL, w0, w1], 2.4, ROOF + 0.3);
        self.hh_room_box(Mat::OrangeBrick, [0.0, WALL, w1, WIDTH], foot - floor, ROOF + 0.3);
        self.hh_room_box(Mat::ClearGlass, [0.11, 0.13, w0, w1], 0.8, 2.4);
        for i in 0..4 {
            let s = w0 + (w1 - w0) * i as f32 / 3.0;
            self.hh_room_box(Mat::Ivy, [0.06, 0.18, s - 0.03, s + 0.03], 0.8, 2.4);
        }
        for y in [0.8, 2.4] {
            self.hh_room_box(Mat::Stone, [-0.05, 0.3, w0 - 0.05, w1 + 0.05], y - 0.05, y + 0.05);
        }
        // Upstairs windows, and the bands of brick between.
        for s in [2.0, 5.6] {
            self.hh_room_box(Mat::Stone, [-0.04, 0.0, s - 0.55, s + 0.55], 4.3, 5.75);
            self.hh_room_box(Mat::Glass, [-0.05, 0.0, s - 0.45, s + 0.45], 4.4, 5.65);
            self.hh_room_box(Mat::Trim, [-0.06, 0.0, s - 0.45, s + 0.45], 5.0, 5.05);
        }
        for s in [2.0, 5.6] {
            self.hh_room_box(Mat::PaintGrey, [-0.44, -0.04, s - 0.35, s + 0.35], 4.4, 4.86);
            for h in [4.49, 4.57, 4.65, 4.73] {
                self.hh_room_box(Mat::Charcoal, [-0.46, -0.44, s - 0.28, s + 0.28], h, h + 0.035);
            }
        }
        // The trough stands clear of the swing of the front door.
        self.hh_room_box(Mat::Metal, [-0.66, -0.21, 0.32, 1.14], -0.12, 0.42);
        for u in [0.5, 0.75, 0.99] {
            self.hh_room_box(Mat::DarkLeaf, [-0.6, -0.26, u - 0.12, u + 0.12], 0.42, 0.72);
        }
        for y in [3.9, 6.6, ROOF + 0.22] {
            self.hh_room_box(Mat::Buff, [-0.05, 0.0, 0.0, WIDTH], y, y + 0.14);
        }
        // The green awning, sloping out over the door and window.
        let (s0, s1) = (1.2, 7.2);
        let awning = [
            spot(0.0, s0, 3.1),
            spot(0.0, s1, 3.1),
            spot(-1.1, s1, 2.55),
            spot(-1.1, s0, 2.55),
        ];
        let slope = (out * 0.45 + Vec3::Y * 0.9).normalize();
        self.mat(Mat::Ivy).quad(awning, slope);
        self.mat(Mat::Ivy).quad(awning, -slope);
        self.hh_room_box(Mat::Ivy, [-1.11, -1.08, s0, s1], 2.33, 2.57);
        // The sign, hung out over the sidewalk, read from both ways, with its board for breakfast below.
        self.hh_room_box(Mat::Metal, [-1.3, 0.0, 0.68, 0.72], 4.5, 4.56);
        let right = flat(back());
        for (from, right, facing) in [
            (spot(-1.25, 0.66, 4.45), right, flat(-across())),
            (spot(-0.15, 0.74, 4.45), -right, flat(across())),
        ] {
            let place = Place {
                corner: from,
                right,
                down: Vec3::NEG_Y,
                out: facing,
            };
            self.picture(place, [150.0, 100.0], 1.1 / 150.0, 1.5, &hanging_sign());
            let board = Place {
                corner: from + right * 0.15 - Vec3::Y * 0.8,
                ..place
            };
            let words = [
                Shape::rect(0xe8c870, [0.0, 0.0, 160.0, 80.0]),
                Shape::Text(0x1a1008, "BREAKFAST", [80.0, 22.0], 2.6),
                Shape::Text(0x1a1008, "& LUNCH", [80.0, 46.0], 2.6),
                Shape::Text(0x1a1008, "DINE IN OR OUT", [80.0, 68.0], 1.6),
            ];
            self.picture(board, [160.0, 80.0], 0.8 / 160.0, 1.0, &words);
        }
        // The round plaque of Macon's music registry by the door.
        let plaque = [
            Shape::Ellipse(0xb8bcb8, [50.0, 50.0], [50.0, 50.0], 0.0),
            Shape::Ellipse(0x1c3c30, [50.0, 50.0], [46.0, 46.0], 0.0),
            Shape::Text(0xd8dcd8, "H&H", [50.0, 32.0], 1.8),
            Shape::Text(0xd8dcd8, "RESTAURANT", [50.0, 49.0], 1.2),
            Shape::Text(0xd8dcd8, "MUSIC REGISTRY", [50.0, 70.0], 0.9),
        ];
        let corner = spot(-0.02, 1.0, 1.95);
        self.picture(
            Place {
                corner,
                right: flat(-across()),
                down: Vec3::NEG_Y,
                out,
            },
            [100.0, 100.0],
            0.0055,
            1.5,
            &plaque,
        );
    }

    /// The two-storey building of pale brick to the other side, with shopfronts and tall upstairs windows.
    fn hh_neighbouring_building(&mut self, foot: f32) {
        let floor = floor();
        let top = floor + NEIGHBOUR;
        let outline = neighbour();
        self.mat(Mat::Putty).walls(&outline, foot, top);
        self.mat(Mat::Roof).sheet(&outline, top - 0.6, true);
        let (from, to) = (INNER, Vec2::new(-379.3, 553.2));
        let along = (to - from).normalize();
        let mut out = along.perp();
        if out.dot(across()) < 0.0 && out.dot(-back()) < 0.0 {
            out = -out;
        }
        let length = from.distance(to);
        let out = flat(out);
        let mut put = |mat: Mat, at: f32, proud: f32, y0: f32, y1: f32, wide: f32| {
            let p = from + along * at;
            let middle = Vec3::new(p.x, floor + (y0 + y1) / 2.0, p.y) + out * proud / 2.0;
            self.mat(mat)
                .block(middle, flat(along), Vec3::new(wide, y1 - y0, proud));
        };
        for i in 0..8 {
            let center = length * ((i / 2) as f32 + 0.5) / 4.0;
            let at = center + if i % 2 == 0 { -0.66 } else { 0.66 };
            put(Mat::Stone, at, 0.19, 4.44, 4.6, 1.22);
            put(Mat::Trim, at, 0.12, 4.6, 7.0, 1.1);
            put(Mat::Glass, at, 0.14, 4.75, 6.85, 0.85);
            put(Mat::Trim, at, 0.16, 5.78, 5.85, 0.85);
            put(Mat::Trim, at, 0.2, 7.0, 7.2, 1.25);
        }
        for i in 0..4 {
            let at = length * (i as f32 + 0.5) / 4.0;
            put(Mat::Glass, at, 0.08, 0.7, 3.0, length / 4.0 - 0.8);
            put(Mat::Trim, at, 0.12, 3.05, 3.25, length / 4.0 - 0.6);
        }
        for (y0, y1, proud) in [(3.6, 4.0, 0.25), (8.0, 8.25, 0.3), (8.8, 9.05, 0.2)] {
            put(Mat::Trim, length / 2.0, proud, y0, y1, length);
        }
        let roof = top - 0.6;
        for at in [Vec2::new(-382.0, 541.6), Vec2::new(-383.1, 542.3)] {
            crate::city::world::yard::cooler(self, at, roof, along);
        }
        for (x, z, w, d, h, mat) in [
            (-379.3, 540.4, 2.2, 1.0, 0.9, Mat::PaintGrey),
            (-375.6, 545.4, 1.8, 1.2, 0.8, Mat::PaintGrey),
            (-375.7, 539.3, 1.8, 1.4, 0.3, Mat::Glass),
            (-382.6, 544.3, 1.8, 1.4, 0.3, Mat::Glass),
            (-380.5, 537.8, 1.0, 0.9, 0.2, Mat::RedBrick),
        ] {
            self.mat(Mat::Metal).block(
                Vec3::new(x, roof + 0.08, z),
                flat(along),
                Vec3::new(w + 0.1, 0.16, d + 0.1),
            );
            self.mat(mat)
                .block(Vec3::new(x, roof + 0.16 + h / 2.0, z), flat(along), Vec3::new(w, h, d));
        }
    }
}

//! Draws the outside of the Hall of Fame: the arcade, the walls and windows behind it, the entrance, the roofs
//! and the lantern.

use crate::city::world::masonry::Face;

use super::{
    inside::{ARCADE_FLOORS, FRONT_DOORS, FRONT_WINDOWS, y},
    *,
};

/// The height of the arcade's top, above the ground at the door, and where its arches spring.
const ARCADE: f32 = 7.0;
const SPRING: f32 = 3.9;
/// How thick the arcade's wall is.
const DEEP: f32 = 0.6;
/// The number of straight pieces in a half round.
const ARC: usize = 32;
/// The ticket windows beside the doors, as distances from the middle of the entrance.
const TICKETS: [f32; 2] = [-5.95, 5.95];

/// The runs of arches: along the front on each side of the entrance, and round the west end. Each is the face of
/// its wall, its two ends along it, and the number of its bays.
fn arcades() -> [(Face, f32, f32, usize); 3] {
    let f = floor();
    let [x0, z0, x1, z1] = PLOT;
    [
        (Face::south(MIDDLE, z1, f), x0 - MIDDLE, -8.6, 8),
        (Face::south(MIDDLE, z1, f), 8.6, x1 - MIDDLE, 3),
        (Face::west(x0, (z0 + z1) / 2.0, f), (z0 - z1) / 2.0, (z1 - z0) / 2.0, 5),
    ]
}

/// The places of the arcade's piers along one run.
fn pier_places((from, to, bays): (f32, f32, usize)) -> impl Iterator<Item = f32> {
    (0..=bays).map(move |i| (from + (to - from) * i as f32 / bays as f32).clamp(from + 0.5, to - 0.5))
}

impl Scene {
    pub(in crate::city) fn sports_hall(&mut self) {
        self.sports_hall_roofs();
        self.sports_hall_arcade();
        self.sports_hall_facade();
        self.sports_hall_entrance();
        self.sports_hall_gardens();
    }

    fn sports_hall_roofs(&mut self) {
        let f = floor();
        let [x0, z0, x1, z1] = WALLS;
        let eaves = [x0 - 0.7, z0 - 0.7, x1 + 0.7, z1 + 0.8];
        self.mat(Mat::Sage).sheet(&outline(eaves), f + 12.0, false);
        self.mat(Mat::Copper).walls(&outline(eaves), f + 12.0, f + 12.25);
        self.hip(Mat::Copper, eaves, f + 12.25, f + 15.8);

        // The tower: a pale box with a low roof, then the glass lantern and its pointed one.
        let tower = outline(TOWER);
        self.mat(Mat::Cream).walls(&tower, f + 12.0, f + 18.3);
        self.mat(Mat::Trim).walls(&tower, f + 18.0, f + 18.35);
        self.hip(
            Mat::Copper,
            [TOWER[0] - 0.4, TOWER[1] - 0.4, TOWER[2] + 0.4, TOWER[3] + 0.4],
            f + 18.35,
            f + 20.6,
        );
        let lantern = outline(LANTERN);
        self.mat(Mat::Glass).walls(&lantern, f + 19.4, f + 22.6);
        let [x0, z0, x1, z1] = LANTERN;
        let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        for face in [
            Face::south(x, z1, f),
            Face::north(x, z0, f),
            Face::west(x0, z, f),
            Face::east(x1, z, f),
        ] {
            for i in 0..=8 {
                self.on_face(Mat::Metal, face, (i as f32 - 4.0) * 1.25, (19.4, 22.6), 0.12, 0.0, 0.1);
            }
            for y in [19.4, 21.0, 22.4] {
                self.on_face(Mat::Trim, face, 0.0, (y, y + 0.2), 10.1, 0.0, 0.14);
            }
        }
        let cap = [x0 - 0.7, z0 - 0.7, x1 + 0.7, z1 + 0.7];
        self.mat(Mat::Copper).walls(&outline(cap), f + 22.6, f + 22.85);
        self.hip(Mat::Copper, cap, f + 22.85, f + 24.4);
        self.mat(Mat::Metal)
            .block(Vec3::new(x, f + 26.6, z), Vec3::X, Vec3::new(0.14, 4.6, 0.14));
    }

    /// The wall above a round arch: `half` wide each way from its middle, up to `top`, from `back` to `front` of
    /// the face. Where the arch is narrower than that, it comes down to the spring.
    #[allow(clippy::too_many_arguments)]
    fn above_arch(
        &mut self,
        mat: Mat,
        face: Face,
        aside: f32,
        (half, radius): (f32, f32),
        (spring, top): (f32, f32),
        (back, front): (f32, f32),
    ) {
        let mut xs: Vec<f32> = (0..=ARC)
            .map(|i| -radius * (i as f32 * PI / ARC as f32).cos())
            .collect();
        if half - radius > 0.001 {
            xs.insert(0, -half);
            xs.push(half);
        }
        let under = |x: f32| spring + (radius * radius - x * x).max(0.0).sqrt();
        for w in xs.windows(2) {
            let (a, b) = (w[0], w[1]);
            let place = |x: f32, height: f32, forward: f32| face.at(aside + x, height, forward);
            for (forward, normal) in [(front, face.out), (back, -face.out)] {
                self.mat(mat).quad(
                    [
                        place(a, under(a), forward),
                        place(b, under(b), forward),
                        place(b, top, forward),
                        place(a, top, forward),
                    ],
                    normal,
                );
            }
            let down = (face.right * (under(b) - under(a)) - Vec3::Y * (b - a)).normalize();
            self.mat(mat).quad(
                [
                    place(a, under(a), back),
                    place(b, under(b), back),
                    place(b, under(b), front),
                    place(a, under(a), front),
                ],
                down,
            );
        }
    }

    /// The curved band of an arch, in short pieces: from `spring` up, its inner edge at `radius`.
    #[allow(clippy::too_many_arguments)]
    fn smooth_band(&mut self, mat: Mat, face: Face, aside: f32, spring: f32, radius: f32, wide: f32, thick: f32) {
        for i in 0..ARC {
            let [a, b] = [i, i + 1].map(|i| Vec2::from_angle(i as f32 * PI / ARC as f32));
            let place = |way: Vec2, r: f32, forward: f32| face.at(aside + way.x * r, spring + way.y * r, forward);
            self.mat(mat).quad(
                [
                    place(a, radius, thick),
                    place(b, radius, thick),
                    place(b, radius + wide, thick),
                    place(a, radius + wide, thick),
                ],
                face.out,
            );
            let way = (a + b).normalize();
            let out = face.right * way.x + Vec3::Y * way.y;
            for (r, normal) in [(radius, -out), (radius + wide, out)] {
                self.mat(mat).quad(
                    [
                        place(a, r, 0.0),
                        place(b, r, 0.0),
                        place(b, r, thick),
                        place(a, r, thick),
                    ],
                    normal,
                );
            }
        }
    }

    /// Brick arches on stone-footed piers, under a flat dark ledge, standing out from the walls.
    fn sports_hall_arcade(&mut self) {
        for (face, from, to, bays) in arcades() {
            let bay = (to - from) / bays as f32;
            for at in pier_places((from, to, bays)) {
                self.on_face(Mat::RedBrick, face, at, (-1.0, ARCADE - 0.3), 1.0, -DEEP, DEEP);
                self.on_face(Mat::Stone, face, at, (-0.5, 1.2), 1.1, -DEEP - 0.04, DEEP + 0.08);
                self.on_face(
                    Mat::Stone,
                    face,
                    at,
                    (SPRING - 0.25, SPRING),
                    1.15,
                    -DEEP - 0.04,
                    DEEP + 0.08,
                );
                self.on_face(Mat::Trim, face, at, (5.0, ARCADE - 0.5), 0.1, 0.0, 0.07);
            }
            for i in 0..bays {
                let middle = from + (i as f32 + 0.5) * bay;
                let radius = ((bay - 1.0) / 2.0).min(ARCADE - SPRING - 0.6);
                self.above_arch(
                    Mat::RedBrick,
                    face,
                    middle,
                    (bay / 2.0, radius),
                    (SPRING, ARCADE - 0.3),
                    (-DEEP, -0.02),
                );
                self.smooth_band(Mat::OrangeBrick, face, middle, SPRING, radius, 0.35, 0.05);
            }
            // The coping, and the ledge back to the upper wall.
            let (middle, long) = ((from + to) / 2.0, to - from);
            self.on_face(
                Mat::Stone,
                face,
                middle,
                (ARCADE - 0.3, ARCADE - 0.05),
                long,
                -DEEP,
                DEEP + 0.2,
            );
            self.on_face(
                Mat::Charcoal,
                face,
                middle,
                (ARCADE - 0.6, ARCADE - 0.1),
                long,
                -3.0,
                3.0 - DEEP,
            );
        }
        for [x0, z0, x1, z1] in ARCADE_FLOORS {
            self.fill(Mat::Concrete, [x0, z0, x1, z1], y(-1.2), y(-0.005));
            self.mat(Mat::Paver).sheet(&outline([x0, z0, x1, z1]), y(0.0), true);
        }
    }

    /// The windows and trim of the walls, behind the arcade and on the two open sides.
    fn sports_hall_facade(&mut self) {
        let f = floor();
        let [x0, z0, x1, z1] = WALLS;
        let south = Face::south(MIDDLE, z1, f);
        let west = Face::west(x0, (PLOT[1] + PLOT[3]) / 2.0, f);
        for (i, (face, from, to, bays)) in arcades().into_iter().enumerate() {
            let back = if i < 2 { south } else { west };
            let bay = (to - from) / bays as f32;
            for k in 0..bays {
                let at = from + (k as f32 + 0.5) * bay;
                // The west end's face is measured from the middle of the plot. Its exit doors have their own frame.
                let z = face.at(at, 0.0, 0.0).z;
                if i == 2 && (z - 95.0).abs() > 4.0 && z < z1 {
                    self.glazing(back, at, (0.5, 3.9), 2.8, (3, 3), Mat::Metal);
                } else if i < 2 {
                    self.glazing(back, at, (0.6, 3.9), 2.8, (3, 3), Mat::Metal);
                }
            }
        }
        // Grey-beige panels between brackets above the arcade, under deep green eaves.
        let long = (x0 + x1) / 2.0;
        let back = Face::north(long, z0, f);
        let east = Face::east(x1, (z0 + z1) / 2.0, f);
        for (face, from, to) in [
            (south, x0 - MIDDLE, -8.6),
            (south, 8.6, x1 - MIDDLE),
            (back, -39.5, 39.5),
            (Face::west(x0, (z0 + z1) / 2.0, f), -13.6, 13.6),
            (east, -13.6, 13.6),
        ] {
            let count = ((to - from) / 4.0_f32).round() as usize;
            let bay = (to - from) / count as f32;
            for i in 0..=count {
                let at = from + i as f32 * bay;
                self.on_face(Mat::Stone, face, at, (7.0, 11.7), 0.18, 0.0, 0.06);
                self.on_face(Mat::Metal, face, at, (11.2, 11.9), 0.18, 0.0, 0.65);
            }
            self.on_face(Mat::Trim, face, (from + to) / 2.0, (11.7, 12.1), to - from, 0.0, 0.1);
        }
        // Brick piers on stone feet on the back and the east end, with windows between them.
        for (face, from, to, count) in [(back, -39.5, 39.5, 14), (east, -13.6, 13.6, 5)] {
            let bay = (to - from) / count as f32;
            for i in 0..=count {
                let at = from + i as f32 * bay;
                let p = face.at(at, 0.0, 0.0);
                if (p.x > 497.0 && p.x < 514.0 && p.z < 82.0) || (p.x > 532.0 && (p.z - 99.0).abs() < 1.5) {
                    continue;
                }
                self.on_face(Mat::RedBrick, face, at, (-1.0, 9.7), 0.9, 0.0, 0.3);
                self.on_face(Mat::Stone, face, at, (-0.5, 1.2), 1.0, 0.0, 0.38);
            }
            for i in 0..count {
                let at = from + (i as f32 + 0.5) * bay;
                let p = face.at(at, 0.0, 0.0);
                if (p.x > 495.0 && p.x < 516.0 && p.z < 82.0) || (p.x > 532.0 && (p.z - 99.0).abs() < 3.0) {
                    continue;
                }
                let wide = (bay - 1.7).max(1.6);
                self.glazing(face, at, (0.9, 3.9), wide, (4, 2), Mat::Metal);
                self.on_face(Mat::Stone, face, at, (4.1, 4.4), wide + 0.3, 0.0, 0.15);
                self.on_face(Mat::Maroon, face, at, (5.0, 6.1), wide, 0.0, 0.04);
                self.lunette(Mat::Maroon, face, at, 6.1, wide / 2.0, 0.04);
                self.arch_band(Mat::OrangeBrick, face, at, 6.1, wide / 2.0, 0.45, 0.18);
                self.glazing(face, at, (10.35, 11.15), wide, (6, 1), Mat::Trim);
            }
            self.on_face(Mat::Stone, face, (from + to) / 2.0, (9.55, 9.85), to - from, 0.0, 0.3);
        }
        self.sports_hall_north_window();
    }

    /// The tall window wall behind the stair, seen through from both sides, with a round head over it.
    fn sports_hall_north_window(&mut self) {
        let (x0, x1, low, high) = inside::STAIR_WINDOW;
        self.fill(Mat::ClearGlass, [x0, 80.98, x1, 81.02], y(low), y(high));
        for i in 0..=8 {
            let x = x0 + (x1 - x0) * i as f32 / 8.0;
            self.fill(Mat::Metal, [x - 0.05, 80.9, x + 0.05, 81.1], y(low), y(high));
        }
        for h in [low, 3.8, 5.2, 6.4, 7.0, high] {
            self.fill(Mat::Metal, [x0, 80.9, x1, 81.1], y(h) - 0.05, y(h) + 0.05);
        }
        let face = Face::north((x0 + x1) / 2.0, 80.8, floor());
        self.arch_band(
            Mat::OrangeBrick,
            face,
            0.0,
            y(high) - floor() - 1.0,
            (x1 - x0) / 2.0,
            0.4,
            0.15,
        );
    }

    fn sports_hall_entrance(&mut self) {
        let f = floor();
        // The wall in the middle, set back with the rest, with its great round-headed window.
        let wall = Face::south(MIDDLE, WALLS[3], f);
        let up = |height: f32| y(height) - f;
        let [_, (_, _, sill, head), _] = FRONT_WINDOWS;
        const ARCH: f32 = 2.7;
        let spring = up(head) - ARCH;
        for (from, to, low, high) in FRONT_WINDOWS {
            self.on_face(
                Mat::ClearGlass,
                wall,
                (from + to) / 2.0 - MIDDLE,
                (up(low), up(high)),
                to - from,
                -0.21,
                0.02,
            );
        }
        // The wall's corners beside the round head.
        self.above_arch(
            Mat::Putty,
            wall,
            0.0,
            (ARCH, ARCH),
            (spring, up(head) + 0.01),
            (-0.4, 0.0),
        );
        for x in [-2.7, -1.8, -0.9, 0.0, 0.9, 1.8, 2.7] {
            self.on_face(
                Mat::Metal,
                wall,
                x,
                (up(sill), spring + (ARCH * ARCH - x * x).max(0.0).sqrt()),
                0.09,
                -0.25,
                0.1,
            );
        }
        for height in [up(sill), up(sill) + 1.1, spring] {
            self.on_face(Mat::Metal, wall, 0.0, (height, height + 0.1), 2.0 * ARCH, -0.25, 0.1);
        }
        // The large circle in the grid.
        let at = |i: usize| {
            let (s, c) = (i as f32 * PI / 10.0).sin_cos();
            (c * 1.7, spring - 0.2 + s * 1.7)
        };
        for i in 0..20 {
            self.bar(Mat::Metal, wall, at(i), at(i + 1), -0.2, 0.09);
        }
        self.smooth_band(Mat::Trim, wall, 0.0, spring, ARCH, 0.25, 0.1);
        for side in [-6.0, 6.0] {
            let (_, _, low, high) = FRONT_WINDOWS[0];
            for x in [-0.6, 0.0, 0.6] {
                self.on_face(Mat::Metal, wall, side + x, (up(low), up(high)), 0.08, -0.25, 0.1);
            }
        }

        // Four brick fins, each with its stone cap and a slim metal rod down its face.
        let face = Face::south(MIDDLE, PLOT[3], f);
        for x in PIERS {
            self.on_face(Mat::RedBrick, face, x, (-1.0, 9.8), 1.1, -DEEP, DEEP + 1.3);
            self.on_face(Mat::Stone, face, x, (-0.5, 1.4), 1.2, -DEEP - 0.05, DEEP + 1.41);
            self.on_face(Mat::Stone, face, x, (9.8, 10.15), 1.4, -DEEP - 0.1, DEEP + 1.6);
            self.on_face(Mat::Trim, face, x, (8.9, 9.4), 0.4, 1.3, 0.12);
            self.on_face(Mat::Trim, face, x, (5.4, 8.9), 0.09, 1.3, 0.08);
        }

        // The frames of the two pairs of doors, with a light over each.
        for (from, to) in FRONT_DOORS {
            let (middle, wide) = ((from + to) / 2.0 - MIDDLE, to - from);
            self.on_face(Mat::Glass, wall, middle, (up(2.9), up(3.6)), wide, 0.0, 0.04);
            self.on_face(Mat::Metal, wall, middle, (up(2.8), up(2.9)), wide + 0.2, 0.0, 0.1);
            self.on_face(Mat::Metal, wall, middle, (up(3.6), up(3.72)), wide + 0.2, 0.0, 0.1);
            for side in [-0.5, 0.5] {
                self.on_face(
                    Mat::Metal,
                    wall,
                    middle + side * (wide + 0.1),
                    (up(0.0), up(3.72)),
                    0.1,
                    0.0,
                    0.1,
                );
            }
        }

        // Ticket windows in the old style: a dark frame with a round head, bars, a ledge, and the word over it.
        for x in TICKETS {
            self.on_face(Mat::Stone, wall, x, (up(-0.5), up(1.0)), 1.6, 0.0, 0.12);
            self.on_face(Mat::Bark, wall, x, (up(1.0), up(2.5)), 1.4, 0.0, 0.14);
            self.lunette(Mat::Bark, wall, x, up(2.5), 0.7, 0.14);
            self.smooth_band(Mat::OrangeBrick, wall, x, up(2.5), 0.7, 0.3, 0.18);
            self.on_face(Mat::LitWindow, wall, x, (up(1.15), up(2.35)), 1.0, 0.1, 0.06);
            for bar in [-0.3, -0.1, 0.1, 0.3] {
                self.on_face(Mat::Gold, wall, x + bar, (up(1.3), up(2.35)), 0.035, 0.16, 0.035);
            }
            self.on_face(Mat::Pine, wall, x, (up(1.02), up(1.12)), 1.5, 0.0, 0.34);
            self.letters(
                Mat::WhitePaint,
                "TICKETS",
                wall.at(x, up(2.72), 0.19),
                wall.right,
                wall.out,
                0.022,
            );
        }
        // Under the canopy: dark steel beams across a pale soffit, round lamps between them, and two tie rods.
        for x in [-6.0, -3.0, 0.0, 3.0, 6.0] {
            self.on_face(Mat::Metal, wall, x, (4.2, 4.4), 0.18, 0.0, 6.5);
            for forward in [1.4, 3.4, 5.4] {
                if x < 6.0 {
                    let at = wall.at(x + 1.5, 4.36, forward);
                    self.mat(Mat::Metal).block(at, wall.right, Vec3::new(0.34, 0.05, 0.34));
                    self.mat(Mat::SignGlow).lantern(at - Vec3::Y * 0.06, 0.09);
                }
            }
        }
        for x in [-PIERS[0], PIERS[0]] {
            let (from, to) = (face.at(x, 8.4, 1.3), wall.at(x * 0.82, 5.2, 5.9));
            let along = (to - from).normalize();
            self.mat(Mat::Steel).tilted_block(
                (from + to) / 2.0,
                along,
                along.cross(wall.right),
                Vec3::new(from.distance(to), 0.05, 0.05),
            );
        }

        // The curved canopy, deepest in the middle, with the name standing on its edge.
        const HALF: f32 = 8.4;
        const PARTS: usize = 24;
        let deep = |x: f32| 5.2 + 2.6 * (1.0 - (x / HALF).powi(2));
        for i in 0..PARTS {
            let [a, b] = [i, i + 1].map(|i| -HALF + i as f32 * 2.0 * HALF / PARTS as f32);
            for (height, mat) in [(4.4, Mat::Trim), (5.2, Mat::Navy)] {
                let normal = if height < 5.0 { Vec3::NEG_Y } else { Vec3::Y };
                self.mat(mat).quad(
                    [
                        wall.at(a, height, 0.0),
                        wall.at(b, height, 0.0),
                        wall.at(b, height, deep(b)),
                        wall.at(a, height, deep(a)),
                    ],
                    normal,
                );
            }
            let out = (wall.out - wall.right * (deep(b) - deep(a)) / (b - a)).normalize();
            self.mat(Mat::Navy).quad(
                [
                    wall.at(a, 4.4, deep(a)),
                    wall.at(b, 4.4, deep(b)),
                    wall.at(b, 5.2, deep(b)),
                    wall.at(a, 5.2, deep(a)),
                ],
                out,
            );
        }
        self.letters(
            Mat::WhitePaint,
            "GEORGIA SPORTS HALL OF FAME",
            wall.at(0.0, 5.62, 6.15),
            wall.right,
            wall.out,
            0.082,
        );

        // The steel truss under its own gabled roof.
        const OUT: f32 = 5.4;
        let (eaves, apex) = (12.9, 16.0);
        let top = |x: f32| apex - (apex - eaves) * x.abs() / HALF;
        let under = |x: f32| 10.2 + 2.4 * (1.0 - (x / HALF).powi(2));
        for i in 0..12 {
            let [a, b] = [i, i + 1].map(|i| -HALF + i as f32 * HALF / 6.0);
            self.bar(Mat::Navy, wall, (a, top(a)), (b, top(b)), OUT, 0.24);
            self.bar(Mat::Navy, wall, (a, under(a)), (b, under(b)), OUT, 0.2);
            let (low, high) = if i % 2 == 0 { (a, b) } else { (b, a) };
            self.bar(Mat::Navy, wall, (low, under(low)), (high, top(high)), OUT, 0.12);
        }
        for i in 0..=12 {
            let x = -HALF + i as f32 * HALF / 6.0;
            self.bar(Mat::Navy, wall, (x, under(x)), (x, top(x)), OUT, 0.14);
        }
        for side in [-1.0, 1.0] {
            self.bar(Mat::Navy, wall, (side * HALF, 9.8), (side * HALF, eaves), OUT, 0.3);
            let corners = [
                wall.at(side * (HALF + 0.4), eaves, 0.0),
                wall.at(0.0, apex + 0.15, 0.0),
                wall.at(0.0, apex + 0.15, OUT + 0.4),
                wall.at(side * (HALF + 0.4), eaves, OUT + 0.4),
            ];
            self.slope(Mat::Copper, &corners);
            self.mat(Mat::Sage)
                .quad(corners.map(|p| p - Vec3::Y * 0.12), Vec3::NEG_Y);
            self.bar(
                Mat::Copper,
                wall,
                (side * (HALF + 0.4), eaves),
                (0.0, apex + 0.15),
                OUT + 0.4,
                0.3,
            );
        }
    }

    /// The garden walls and posts, and the three flagpoles on the west lawn.
    fn sports_hall_gardens(&mut self) {
        for [x0, z0, x1, z1] in GARDEN_WALLS {
            let y = map::ground(Vec2::new((x0 + x1) / 2.0, z0));
            self.fill(Mat::RedBrick, [x0, z0, x1, z1], y - 0.8, y + 3.4);
            self.fill(Mat::Stone, [x0 - 0.1, z0 - 0.1, x1 + 0.1, z1 + 0.1], y + 3.4, y + 3.65);
        }
        self.sports_hall_lawn();
        for [x, z] in POSTS {
            let base = on_ground([x, z]);
            self.mat(Mat::Stone)
                .block(base + Vec3::Y * 0.9, Vec3::X, Vec3::new(0.9, 2.2, 0.9));
            self.mat(Mat::Trim)
                .block(base + Vec3::Y * 2.1, Vec3::X, Vec3::new(1.15, 0.2, 1.15));
        }
    }

    /// The west lawn: the flags of the Hall, Georgia and the country, shrubs, benches and lamp posts.
    fn sports_hall_lawn(&mut self) {
        use Mat::*;
        for (flag, [x, z]) in FLAGPOLES.into_iter().enumerate() {
            let base = on_ground([x, z]);
            self.mat(Stone)
                .block(base + Vec3::Y * 0.12, Vec3::X, Vec3::new(0.6, 0.3, 0.6));
            self.mat(Trim)
                .block(base + Vec3::Y * 4.5, Vec3::X, Vec3::new(0.09, 9.0, 0.09));
            self.mat(Gold).lantern(base + Vec3::Y * 9.08, 0.09);
            // A flag, from its pole and its top: each part is from and to across, and from and to down.
            let mut part = |mat: Mat, (a, b): (f32, f32), (top, low): (f32, f32), thick: f32| {
                self.mat(mat).block(
                    base + Vec3::new(0.05 + (a + b) / 2.0, 8.9 - (top + low) / 2.0, 0.0),
                    Vec3::X,
                    Vec3::new(b - a, low - top, thick),
                );
            };
            match flag {
                0 => {
                    part(Trim, (0.0, 1.8), (0.0, 1.1), 0.03);
                    part(Navy, (0.55, 1.25), (0.25, 0.85), 0.05);
                }
                1 => {
                    for (i, mat) in [RedCloth, Trim, RedCloth].into_iter().enumerate() {
                        part(mat, (0.0, 1.8), (i as f32 * 0.37, (i + 1) as f32 * 0.37), 0.03);
                    }
                    part(Navy, (0.0, 0.75), (0.0, 0.74), 0.05);
                }
                _ => {
                    for i in 0..7 {
                        part(
                            if i % 2 == 0 { RedCloth } else { Trim },
                            (0.0, 1.9),
                            (i as f32 * 0.16, (i + 1) as f32 * 0.16),
                            0.03,
                        );
                    }
                    part(Navy, (0.0, 0.8), (0.0, 0.64), 0.05);
                }
            }
        }
        // Low shrubs in rows.
        let [x0, z0, x1, z1] = BED;
        for i in 0..8 {
            for j in 0..4 {
                let x = x0 + 1.0 + i as f32 * (x1 - x0 - 2.0) / 7.0 + self.random() * 0.5;
                let z = z0 + 1.2 + j as f32 * (z1 - z0 - 2.4) / 3.0 + self.random() * 0.5;
                if FLAGPOLES.iter().all(|&p| Vec2::from(p).distance(Vec2::new(x, z)) > 1.0) {
                    let mat = if (i + j) % 3 == 0 { FreshLeaf } else { DarkLeaf };
                    self.mat(mat)
                        .tuft(on_ground([x, z]) + Vec3::Y * 0.25, Vec3::new(0.45, 0.35, 0.45));
                }
            }
        }
        for [x, z] in BENCHES {
            let base = on_ground([x, z]);
            for k in [-0.16, 0.0, 0.16] {
                self.mat(Pine)
                    .block(base + Vec3::new(0.0, 0.45, k), Vec3::X, Vec3::new(1.8, 0.05, 0.13));
            }
            for h in [0.68, 0.86] {
                self.mat(Pine)
                    .block(base + Vec3::new(0.0, h, -0.26), Vec3::X, Vec3::new(1.8, 0.13, 0.05));
            }
            for side in [-0.8, 0.8] {
                self.mat(Metal)
                    .block(base + Vec3::new(side, 0.3, 0.0), Vec3::X, Vec3::new(0.08, 0.6, 0.5));
            }
        }
        for at in LAMP_POSTS {
            self.lamp(at);
        }
    }

    /// The walk from Cherry Street to the door: red pavers in a grid of concrete.
    pub(in crate::city) fn sports_hall_walk(&mut self, tile: IVec2) {
        for lawn in LAWNS {
            self.paint_in(tile, Mat::Lawn, &outline(lawn), 1);
        }
        self.paint_in(tile, Mat::Mulch, &outline(BED), 2);
        self.paint_in(tile, Mat::Concrete, &outline([497.5, 111.0, 513.5, 140.0]), 1);
        for (row, column) in (0..6).flat_map(|row| (0..3).map(move |column| (row, column))) {
            let (x, z) = (498.0 + column as f32 * 5.2, 112.0 + row as f32 * 4.6);
            self.paint_in(tile, Mat::RedPaver, &outline([x, z, x + 4.6, z + 3.9]), 2);
        }
    }
}

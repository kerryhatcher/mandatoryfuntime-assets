//! The forecourt and its memorial, the flags, lamps and markers, and the planting round the block.

use super::{
    hall::IRON,
    shapes::{Face, rectangle},
    *,
};

const GRANITE: u32 = 0x808286;
const BRICK: u32 = 0xa8523e;
const PAVE: u32 = 0xaca092;
const POLE: u32 = 0xb8bcbc;

pub const MEMORIAL: Vec2 = Vec2::new(-185.75, 347.5);
/// The planters along the foot of the portico, with the radius of each.
pub const PLANTERS: [(f32, f32); 4] = [(-192.0, 0.3), (-188.3, 0.45), (-183.2, 0.45), (-179.5, 0.3)];
/// The round raised bed in the station's garden.
pub const ROUND_BED: (Vec2, f32) = (Vec2::new(-169.3, 402.8), 3.25);
pub const FLAGPOLES: [Vec2; 2] = [Vec2::new(-170.0, 347.0), Vec2::new(-195.0, 345.0)];
pub const FLOODLIGHTS: [Vec2; 2] = [Vec2::new(-199.0, 343.4), Vec2::new(-172.0, 343.4)];
pub const MARKER: Vec2 = Vec2::new(-203.0, 351.0);
const WAYSIDE: Vec2 = Vec2::new(-192.0, 344.0);
/// The shade trees: where, how wide, how tall, and whether the leaves are red.
pub const TREES: [(Vec2, f32, f32, bool); 5] = [
    (Vec2::new(-167.6, 346.6), 2.8, 8.0, false),
    (Vec2::new(-214.6, 366.0), 2.4, 6.0, false),
    (Vec2::new(-213.6, 373.5), 2.2, 5.5, true),
    (Vec2::new(-161.6, 385.0), 1.5, 4.0, false),
    (Vec2::new(-166.0, 416.2), 0.9, 3.4, false),
];

impl Scene {
    pub(super) fn ch_grounds(&mut self) {
        self.ch_forecourt();
        self.ch_memorial();
        self.ch_flags();
        self.ch_street_things();
        self.ch_planting();
        self.ch_station_garden();
    }

    /// A strip that lies on the ground, however it slopes.
    fn ch_lie(&mut self, rgb: u32, from: Vec2, to: Vec2, wide: f32, lift: f32) {
        let side = (to - from).normalize_or(Vec2::X).perp() * wide / 2.0;
        let pieces = (from.distance(to) / 1.0).ceil().max(1.0) as usize;
        let on = |p: Vec2| Vec3::new(p.x, map::ground(p) + lift, p.y);
        self.tinted(rgb, |batch| {
            for i in 0..pieces {
                let [a, b] = [i, i + 1].map(|i| from.lerp(to, i as f32 / pieces as f32));
                batch.quad([on(a - side), on(b - side), on(b + side), on(a + side)], Vec3::Y);
            }
        });
    }

    fn ch_patch(&mut self, rgb: u32, [x0, z0, x1, z1]: [f32; 4], lift: f32) {
        let rows = ((z1 - z0) / 1.0).ceil() as usize;
        let deep = (z1 - z0) / rows as f32;
        for i in 0..rows {
            let z = z0 + deep * (i as f32 + 0.5);
            self.ch_lie(rgb, Vec2::new(x0, z), Vec2::new(x1, z), deep, lift);
        }
    }

    fn ch_forecourt(&mut self) {
        let [x0, x1, z0, z1] = [-192.75, -178.75, 345.0, 352.2];
        self.ch_patch(PAVE, [x0, z0, x1, z1], 0.07);
        // A grid of brick lines, with a diagonal cross and a ring in each square.
        let (columns, rows) = (7, 4);
        let (wide, deep) = ((x1 - x0) / columns as f32, (z1 - z0) / rows as f32);
        for i in 0..=columns {
            let x = x0 + wide * i as f32;
            self.ch_lie(BRICK, Vec2::new(x, z0), Vec2::new(x, z1), 0.14, 0.085);
        }
        for j in 0..=rows {
            let z = z0 + deep * j as f32;
            self.ch_lie(BRICK, Vec2::new(x0, z), Vec2::new(x1, z), 0.14, 0.085);
        }
        for (i, j) in (0..columns).flat_map(|i| (0..rows).map(move |j| (i, j))) {
            let low = Vec2::new(x0 + wide * i as f32, z0 + deep * j as f32);
            if (i + j) % 2 == 0 {
                self.ch_lie(BRICK, low, low + Vec2::new(wide, deep), 0.09, 0.083);
                self.ch_lie(
                    BRICK,
                    low + Vec2::new(0.0, deep),
                    low + Vec2::new(wide, 0.0),
                    0.09,
                    0.083,
                );
            } else {
                let middle = low + Vec2::new(wide, deep) / 2.0;
                let rim = |k: usize| middle + Vec2::from_angle(k as f32 / 16.0 * std::f32::consts::TAU) * deep * 0.42;
                for k in 0..16 {
                    self.ch_lie(BRICK, rim(k), rim(k + 1), 0.09, 0.083);
                }
            }
        }
    }

    /// The eternal flame to the veterans of all wars.
    fn ch_memorial(&mut self) {
        let Vec2 { x, y: z } = MEMORIAL;
        let low = ground_at(x, z);
        let square = |w: f32, d: f32| {
            [
                Vec2::new(x - w, z - d),
                Vec2::new(x + w, z - d),
                Vec2::new(x + w, z + d),
                Vec2::new(x - w, z + d),
            ]
        };
        self.ch_cuboid(
            GRANITE,
            [x - 0.65, x + 0.65],
            [z - 0.55, z + 0.55],
            [low - 0.3, low + 0.18],
        );
        // The tapered pedestal.
        let (foot, head) = (square(0.55, 0.45), square(0.4, 0.32));
        self.tinted(GRANITE, |b| {
            for i in 0..4 {
                let j = (i + 1) % 4;
                let corner = |p: Vec2, h: f32| at(p.x, p.y, low + h);
                let out = ((foot[i] + foot[j]) / 2.0 - MEMORIAL).normalize();
                b.quad(
                    [
                        corner(foot[i], 0.18),
                        corner(foot[j], 0.18),
                        corner(head[j], 1.75),
                        corner(head[i], 1.75),
                    ],
                    Vec3::new(out.x, 0.08, out.y).normalize(),
                );
            }
        });
        self.ch_cuboid(
            GRANITE,
            [x - 0.4, x + 0.4],
            [z - 0.32, z + 0.32],
            [low + 1.75, low + 1.82],
        );
        self.ch_round(GRANITE, x, z, [low + 1.82, low + 2.35], [0.22, 0.15], 4);
        self.ch_round(0x2e251c, x, z, [low + 2.35, low + 2.62], [0.1, 0.1], 8);
        self.ch_round(0x2e251c, x, z, [low + 2.62, low + 2.82], [0.14, 0.5], 16);
        let flame = at(x, z, low + 2.82);
        self.mat(Mat::RedLight)
            .tuft(flame + Vec3::Y * 0.08, Vec3::new(0.07, 0.13, 0.07));
        self.mat(Mat::SignGlow)
            .tuft(flame + Vec3::Y * 0.06, Vec3::new(0.045, 0.08, 0.045));
        // The plaque and the words cut under it, on the side to the street.
        let face = Face::North(z - 0.44);
        let plaque = [
            Shape::rect(0x4a3a24, [0.0, 0.0, 190.0, 100.0]),
            Shape::Text(0xc8a860, "DEDICATED TO THE VETERANS", [95.0, 14.0], 1.1),
            Shape::Text(0xc8a860, "OF ALL WARS FROM MACON AND", [95.0, 30.0], 1.1),
            Shape::Text(0xc8a860, "BIBB COUNTY ON THE OCCASION", [95.0, 46.0], 1.1),
            Shape::Text(0xc8a860, "OF THE 50TH ANNIVERSARY OF", [95.0, 62.0], 1.1),
            Shape::Text(0xc8a860, "THE AMERICAN LEGION", [95.0, 78.0], 1.1),
            Shape::Text(0xc8a860, "MARCH 15, 1969", [95.0, 92.0], 1.1),
        ];
        let corner = face.point(face.aside(x, -0.3), low + 1.65, 0.0);
        self.picture(
            Place {
                corner,
                right: face.right(),
                down: Vec3::NEG_Y,
                out: face.out(),
            },
            [190.0, 100.0],
            0.6 / 190.0,
            0.55,
            &plaque,
        );
        let cut = [
            Shape::Text(0xe0e0dc, "REDEDICATED JUNE 14, 1993", [100.0, 6.0], 1.2),
            Shape::Text(0xe0e0dc, "SAM DARDEN, POST COMMANDER", [100.0, 20.0], 1.2),
            Shape::Text(0xe0e0dc, "TOMMY C. OLMSTEAD, MAYOR", [100.0, 34.0], 1.2),
            Shape::Ellipse(0xc8a860, [100.0, 70.0], [22.0, 22.0], 0.0),
            Shape::Ellipse(0x2a3c6a, [100.0, 70.0], [17.0, 17.0], 0.0),
            Shape::Ellipse(0xc8a860, [100.0, 70.0], [8.0, 8.0], 0.0),
        ];
        let face = Face::North(z - 0.5);
        let corner = face.point(face.aside(x, -0.33), low + 1.14, 0.0);
        self.picture(
            Place {
                corner,
                right: face.right(),
                down: Vec3::NEG_Y,
                out: face.out(),
            },
            [200.0, 95.0],
            0.66 / 200.0,
            0.6,
            &cut,
        );
    }

    /// The state's flag and the county's, on their poles.
    fn ch_flags(&mut self) {
        let georgia = [
            Shape::rect(0xf2f0ea, [0.0, 0.0, 90.0, 60.0]),
            Shape::rect(0xb3202a, [0.0, 0.0, 90.0, 20.0]),
            Shape::rect(0xb3202a, [0.0, 40.0, 90.0, 60.0]),
            Shape::rect(0x1e2a68, [0.0, 0.0, 38.0, 40.0]),
            Shape::Ellipse(0xd8b040, [19.0, 19.0], [13.0, 13.0], 0.0),
            Shape::Ellipse(0x1e2a68, [19.0, 19.0], [10.0, 10.0], 0.0),
            Shape::Line(
                0xd8b040,
                3.0,
                vec![[12.0, 24.0], [12.0, 17.0], [19.0, 13.0], [26.0, 17.0], [26.0, 24.0]],
            ),
            Shape::Text(0xd8b040, "IN GOD WE TRUST", [19.0, 35.0], 0.4),
        ];
        let county = [
            Shape::rect(0xf4f3ee, [0.0, 0.0, 90.0, 60.0]),
            Shape::Ellipse(0x3a8a3c, [45.0, 27.0], [16.0, 20.0], 25.0),
            Shape::Ellipse(0x8cc04a, [48.0, 24.0], [8.0, 13.0], 35.0),
            Shape::Line(0x3a8a3c, 2.5, vec![[36.0, 48.0], [45.0, 30.0], [54.0, 16.0]]),
            Shape::Text(0x2a5a30, "MACON-BIBB", [45.0, 52.0], 1.1),
        ];
        for (pole, shapes) in FLAGPOLES.into_iter().zip([&georgia[..], &county[..]]) {
            let low = ground_at(pole.x, pole.y);
            self.ch_round(POLE, pole.x, pole.y, [low - 0.3, low + 9.0], [0.08, 0.05], 8);
            self.ch_round(0xc8a040, pole.x, pole.y, [low + 9.0, low + 9.14], [0.09, 0.02], 8);
            // Flown to the west, and seen from both sides.
            let top = at(pole.x, pole.y, low + 8.95);
            let size = [90.0, 60.0];
            self.picture(
                Place {
                    corner: top + Vec3::new(-0.06, 0.0, -0.006),
                    right: Vec3::NEG_X,
                    down: Vec3::NEG_Y,
                    out: Vec3::NEG_Z,
                },
                size,
                0.021,
                1.0,
                shapes,
            );
            self.picture(
                Place {
                    corner: top + Vec3::new(-0.06, 0.0, 0.006),
                    right: Vec3::NEG_X,
                    down: Vec3::NEG_Y,
                    out: Vec3::Z,
                },
                size,
                0.021,
                1.0,
                shapes,
            );
        }
    }

    fn ch_street_things(&mut self) {
        // Poles of floodlights on the sidewalk.
        for pole in FLOODLIGHTS {
            let low = ground_at(pole.x, pole.y);
            self.ch_round(POLE, pole.x, pole.y, [low - 0.3, low + 8.4], [0.13, 0.08], 8);
            self.ch_cuboid(
                POLE,
                [pole.x - 0.8, pole.x + 0.8],
                [pole.y - 0.04, pole.y + 0.04],
                [low + 7.7, low + 7.8],
            );
            for side in [-0.55, 0.55] {
                self.ch_cuboid(
                    0xc8ccce,
                    [pole.x + side - 0.32, pole.x + side + 0.32],
                    [pole.y - 0.18, pole.y + 0.22],
                    [low + 8.0, low + 8.55],
                );
            }
        }
        // The state's marker.
        let Vec2 { x, y: z } = MARKER;
        let low = ground_at(x, z);
        self.ch_round(0x3e3e34, x, z, [low - 0.3, low + 1.5], [0.06, 0.06], 8);
        self.ch_cuboid(
            0x3e3e34,
            [x - 0.55, x + 0.55],
            [z - 0.03, z + 0.03],
            [low + 1.45, low + 2.4],
        );
        let gold = 0xbea05a;
        let mut words = vec![
            Shape::Ellipse(gold, [55.0, 9.0], [8.0, 7.0], 0.0),
            Shape::Text(gold, "CITY HALL & OLD CAPITOL", [55.0, 22.0], 0.72),
        ];
        let lines = [
            "THIS BUILDING, ERECTED 1837,",
            "BY THE MONROE RAILROAD BANK,",
            "BECAME CITY HALL IN 1860.",
            "A CONFEDERATE HOSPITAL, 1864,",
            "IT SERVED AS THE CAPITOL OF",
            "GEORGIA FROM NOV. 18, 1864",
            "TO MARCH 11, 1865.",
            "",
            "GEORGIA HISTORICAL COMMISSION",
        ];
        for (i, line) in lines.iter().enumerate() {
            words.push(Shape::Text(gold, line, [55.0, 33.0 + i as f32 * 6.0], 0.55));
        }
        for face in [Face::North(z - 0.035), Face::South(z + 0.035)] {
            let corner = face.point(face.aside(x, -0.55), low + 2.4, 0.0);
            self.picture(
                Place {
                    corner,
                    right: face.right(),
                    down: Vec3::NEG_Y,
                    out: face.out(),
                },
                [110.0, 90.0],
                0.01,
                0.4,
                &words,
            );
        }
        // The heritage trail's tilted panel, read from the sidewalk.
        let Vec2 { x, y: z } = WAYSIDE;
        let low = ground_at(x, z);
        for side in [-0.45, 0.45] {
            self.ch_bar(IRON, at(x + side, z, low), at(x + side, z, low + 0.85), 0.07);
        }
        let (near, far) = (at(x + 0.55, z - 0.3, low + 0.78), at(x + 0.55, z + 0.35, low + 1.18));
        let up = (far - near).normalize();
        let out = Vec3::X.cross(up).normalize();
        let out = if out.y < 0.0 { -out } else { out };
        self.tinted(IRON, |b| {
            b.tilted_block(
                (near + far) / 2.0 - Vec3::X * 0.55 - out * 0.03,
                Vec3::X,
                out,
                Vec3::new(1.16, 0.05, near.distance(far) + 0.06),
            )
        });
        let panel = [
            Shape::rect(0xe8e2d0, [0.0, 0.0, 110.0, 80.0]),
            Shape::rect(0x1c2c4c, [0.0, 0.0, 110.0, 16.0]),
            Shape::Text(0xf0ece0, "MACON CITY HALL", [55.0, 8.0], 1.0),
            Shape::Text(0x7a1c1c, "GEORGIA'S TEMPORARY CAPITOL", [55.0, 23.0], 0.6),
            Shape::rect(0x8a8068, [6.0, 30.0, 52.0, 66.0]),
            Shape::Line(0x40382c, 1.0, vec![[58.0, 34.0], [104.0, 34.0]]),
            Shape::Line(0x40382c, 1.0, vec![[58.0, 42.0], [104.0, 42.0]]),
            Shape::Line(0x40382c, 1.0, vec![[58.0, 50.0], [104.0, 50.0]]),
            Shape::Line(0x40382c, 1.0, vec![[58.0, 58.0], [104.0, 58.0]]),
            Shape::Text(0x1c2c4c, "CIVIL WAR HERITAGE TRAILS", [55.0, 74.0], 0.6),
        ];
        // Its top is the far edge, and its left is to the east, for someone who faces south.
        let corner = far + out * 0.005;
        self.picture(
            Place {
                corner,
                right: Vec3::NEG_X,
                down: -up,
                out,
            },
            [110.0, 80.0],
            0.01,
            0.7,
            &panel,
        );
        // The sign at the corner of the streets, and a litter bin.
        let low = ground_at(-210.6, 344.6);
        self.ch_round(0xe8e8e4, -210.6, 344.6, [low, low + 2.8], [0.05, 0.05], 8);
        let green = [
            Shape::rect(0x1e7a46, [0.0, 0.0, 150.0, 22.0]),
            Shape::Text(0xf4f4f0, "D.T. WALTON SR. WAY", [75.0, 11.0], 1.25),
        ];
        let poplar = [
            Shape::rect(0x1e7a46, [0.0, 0.0, 90.0, 22.0]),
            Shape::Text(0xf4f4f0, "POPLAR ST", [45.0, 11.0], 1.4),
        ];
        for (corner, right, out) in [
            (at(-210.0, 344.56, low + 2.85), Vec3::NEG_X, Vec3::NEG_Z),
            (at(-211.2, 344.64, low + 2.85), Vec3::X, Vec3::Z),
        ] {
            self.picture(
                Place {
                    corner,
                    right,
                    down: Vec3::NEG_Y,
                    out,
                },
                [150.0, 22.0],
                0.008,
                0.75,
                &green,
            );
        }
        for (corner, right, out) in [
            (at(-210.56, 344.96, low + 3.05), Vec3::NEG_Z, Vec3::X),
            (at(-210.64, 344.24, low + 3.05), Vec3::Z, Vec3::NEG_X),
        ] {
            self.picture(
                Place {
                    corner,
                    right,
                    down: Vec3::NEG_Y,
                    out,
                },
                [90.0, 22.0],
                0.008,
                0.75,
                &poplar,
            );
        }
        self.ch_round(0x8a6a48, -209.6, 344.4, [low - 0.1, low + 0.95], [0.3, 0.34], 12);
        self.ch_round(0x96785a, -209.6, 344.4, [low + 0.95, low + 1.2], [0.36, 0.2], 12);
    }

    fn ch_shrub(&mut self, x: f32, z: f32, wide: f32, tall: f32, mat: Mat) {
        let low = ground_at(x, z);
        self.mat(mat).tuft(
            at(x, z, low + tall * 0.45),
            Vec3::new(wide / 2.0, tall * 0.6, wide / 2.0),
        );
    }

    fn ch_conifer(&mut self, x: f32, z: f32, foot: f32, wide: f32, tall: f32) {
        self.mat(Mat::DarkLeaf).cone(at(x, z, foot), wide / 2.0, tall);
        self.mat(Mat::DarkLeaf)
            .cone(at(x, z, foot + tall * 0.3), wide * 0.36, tall * 0.7);
    }

    fn ch_planting(&mut self) {
        // White planters along the foot of the portico.
        for (x, r) in PLANTERS {
            let z = 351.8;
            let low = ground_at(x, z);
            self.ch_round(0xe6e2d6, x, z, [low - 0.1, low + r * 1.5], [r * 0.8, r], 12);
            self.ch_shrub_at(x, z, low + r * 1.5, r * 0.8, Mat::DarkLeaf);
            if r > 0.4 {
                self.ch_conifer(x, z, low + r * 1.5, 0.4, 1.0);
            }
        }
        // The west bed: a lawn, a clipped hedge and two round shrubs.
        self.ch_patch(0x4c6030, [-208.0, 345.2, -196.0, 349.8], 0.06);
        self.ch_patch(0x4c6030, [-208.0, 349.8, -202.0, 355.2], 0.06);
        for i in 0..9 {
            self.ch_shrub(-207.6 + i as f32 * 0.65, 355.0, 0.95, 0.9, Mat::DarkLeaf);
        }
        for (x, z, wide) in [(-199.5, 348.0, 2.6), (-196.1, 348.5, 2.3)] {
            self.ch_shrub(x, z, wide, 1.5, Mat::DarkLeaf);
        }
        for i in 0..16 {
            let x = -207.6 + i as f32 * 0.75;
            self.ch_shrub(
                x,
                345.6,
                0.45,
                0.25,
                if i % 3 == 0 { Mat::Rose } else { Mat::WhitePaint },
            );
        }
        // The east bed: mulch, red shrubs and a dark conifer.
        self.ch_patch(0x5c3a26, [-175.6, 345.2, -163.2, 355.2], 0.05);
        for (x, z) in [(-170.0, 353.0), (-171.4, 353.6), (-168.7, 353.9), (-170.3, 354.4)] {
            self.ch_shrub(x, z, 1.7, 1.2, Mat::RedLeaf);
        }
        for (x, z) in [(-166.4, 352.5), (-165.0, 354.6), (-174.6, 354.6)] {
            self.ch_shrub(x, z, 1.4, 0.9, Mat::DarkLeaf);
        }
        let low = ground_at(-173.5, 347.5);
        self.ch_conifer(-173.5, 347.5, low, 2.4, 5.0);
        // Hedge and azaleas along the western wall.
        for i in 0..22 {
            let z = 357.0 + i as f32 * 0.7;
            self.ch_shrub(-207.9, z, 0.95, 0.85, if i < 3 { Mat::Rose } else { Mat::DarkLeaf });
        }
        for (place, radius, tall, red) in TREES {
            let low = ground_at(place.x, place.y);
            self.ch_round(
                0x4a3a2c,
                place.x,
                place.y,
                [low - 0.2, low + tall * 0.5],
                [radius * 0.09, radius * 0.06],
                8,
            );
            let mat = if red { Mat::RedLeaf } else { Mat::DarkLeaf };
            for (dx, dz, up, size) in [
                (0.0, 0.0, 0.72, 0.8),
                (-0.45, 0.2, 0.6, 0.6),
                (0.4, -0.3, 0.62, 0.62),
                (0.2, 0.45, 0.56, 0.55),
                (-0.1, -0.35, 0.83, 0.5),
            ] {
                let p = at(place.x + dx * radius, place.y + dz * radius, low + tall * up);
                self.mat(mat)
                    .tuft(p, Vec3::new(size * radius, size * radius * 0.75, size * radius));
            }
        }
    }

    fn ch_shrub_at(&mut self, x: f32, z: f32, foot: f32, radius: f32, mat: Mat) {
        self.mat(mat)
            .tuft(at(x, z, foot + radius * 0.3), Vec3::new(radius, radius * 0.6, radius));
    }

    /// The garden between the station and 1st Street.
    fn ch_station_garden(&mut self) {
        const CURB: u32 = 0xa8a296;
        for lawn in [[-173.6, 396.0, -163.2, 408.7], [-173.6, 411.1, -163.2, 419.0]] {
            self.ch_patch(0x4c6030, lawn, 0.05);
            let [x0, z0, x1, z1] = lawn;
            for (a, b) in [
                (Vec2::new(x0, z0), Vec2::new(x1, z0)),
                (Vec2::new(x1, z0), Vec2::new(x1, z1)),
                (Vec2::new(x1, z1), Vec2::new(x0, z1)),
            ] {
                self.ch_lie(CURB, a, b, 0.2, 0.1);
            }
        }
        self.ch_patch(PAVE, [-174.4, 408.9, -162.0, 410.9], 0.09);
        // The raised bed, with its brick cap and conifer.
        let (middle, radius) = ROUND_BED;
        let low = ground_at(middle.x, middle.y);
        self.ch_round(
            0xd6cfbe,
            middle.x,
            middle.y,
            [low - 0.4, low + 0.45],
            [radius, radius],
            28,
        );
        self.ch_round(
            0x8a5040,
            middle.x,
            middle.y,
            [low + 0.45, low + 0.55],
            [radius + 0.05, radius + 0.05],
            28,
        );
        self.ch_round(
            0x4a382a,
            middle.x,
            middle.y,
            [low + 0.55, low + 0.57],
            [radius - 0.3, radius - 0.3],
            28,
        );
        self.ch_conifer(middle.x, middle.y, low + 0.5, 2.0, 3.0);
        for z in [403.2, 404.5, 405.8, 407.1, 412.7, 414.0, 415.3, 416.6] {
            self.ch_shrub(-173.5, z, 1.4, 1.0, Mat::FreshLeaf);
        }
        // Black pots by the door.
        for z in [407.9, 411.8] {
            let low = ground_at(-173.8, z);
            self.ch_round(0x1c1c1c, -173.8, z, [low, low + 0.55], [0.22, 0.34], 12);
            self.ch_conifer(-173.8, z, low + 0.5, 0.55, 1.1);
        }
        // The two parking signs at the curb.
        for (z, words) in [
            (408.6, ["RESERVED", "PARKING"]),
            (401.0, ["RESERVED FOR", "HUMAN RESOURCES"]),
        ] {
            let x = -162.6;
            let low = ground_at(x, z);
            self.ch_round(0x8a8e90, x, z, [low - 0.1, low + 2.0], [0.035, 0.035], 6);
            let board = [
                Shape::rect(0xf2f2ee, [0.0, 0.0, 60.0, 80.0]),
                Shape::Text(0x14386a, words[0], [30.0, 24.0], 0.6),
                Shape::Text(0x14386a, words[1], [30.0, 40.0], 0.6),
                Shape::rect(0x1c5ab0, [20.0, 52.0, 40.0, 72.0]),
            ];
            let corner = at(x + 0.05, z + 0.22, low + 2.55);
            self.picture(
                Place {
                    corner,
                    right: Vec3::NEG_Z,
                    down: Vec3::NEG_Y,
                    out: Vec3::X,
                },
                [60.0, 80.0],
                0.0073,
                0.8,
                &board,
            );
            self.ch_prism(
                0x8a8e90,
                &rectangle([x - 0.02, z - 0.22, x + 0.03, z + 0.22]),
                [low + 1.97, low + 2.55],
                true,
                true,
            );
        }
    }
}

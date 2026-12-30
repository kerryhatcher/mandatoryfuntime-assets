//! The building itself: the ground storey with its arched doors, the colonnades and the wall behind them,
//! the entablature and its words, the back wall, the roof and the dome.

use std::f32::consts::{PI, TAU};

use super::{parts::*, *};
use crate::city::world::art::{Place, Rgb, Shape};

/// The middle of the dome. It and the next three are a sphere fitted to 4,298 points of the lidar survey, which it meets to 0.1 m.
pub(super) const DOME: Vec2 = Vec2::new(-200.7, 203.2);
/// The radius of the sphere that the dome is a cap of, the radius of its foot, and its apex.
pub(super) const SPHERE: f32 = 32.65;
pub(super) const RIM: f32 = 20.2;
pub(super) const APEX: f32 = 22.45;
/// The top of the kerb at its foot.
pub(super) const KERB: f32 = 15.5;

const COPPER: Rgb = 0xa0c3b2;
const SEAM: Rgb = 0x86a897;
const DECK: Rgb = 0xa09687;
const BACK: Rgb = 0xbca284;
const FRIEZE: Rgb = 0xc2baa8;
const CARVED: Rgb = 0x7d766a;

/// Heights of the parts.
const COPING: f32 = 4.6;
const DECK_TOP: f32 = 5.33;
const CEILING: f32 = 12.5;
const ROOF: f32 = 15.0;
const PARAPET: f32 = 16.45;

/// The doors of the ground storey, and where their arches are.
fn door(at: f32) -> Arch {
    Arch {
        at,
        half: 0.95,
        sill: 0.003,
        spring: 2.7,
        rise: 0.95,
    }
}

/// Where the arches of an edge's doors are, from left to right as seen from outside.
pub(super) fn door_places(edge: usize) -> Vec<f32> {
    match edge {
        SOUTH_EDGE | NORTH_EDGE | EAST_EDGE => bays(&Face::of(&PLAN, edge).0, edge),
        12 | 16 => vec![0.0],
        _ => Vec::new(),
    }
}

/// The arches of the wall behind the columns.
fn window(at: f32) -> Arch {
    Arch {
        at,
        half: 0.9,
        sill: DECK_TOP + 0.15,
        spring: 8.9,
        rise: 0.9,
    }
}

/// The middles of the nine bays along a face, from left to right as seen from outside.
fn bays(face: &Face, edge: usize) -> Vec<f32> {
    let mut all: Vec<f32> = (0..9)
        .map(|i| {
            let along = BAY * (i as f32 + 0.5);
            face.along(if edge == EAST_EDGE {
                vec2(face.at.x, COLUMN_Z + along)
            } else {
                vec2(COLUMN_X + along, face.at.y)
            })
        })
        .collect();
    all.sort_by(f32::total_cmp);
    all
}

impl Scene {
    pub(super) fn auditorium_building(&mut self, detail: bool) {
        self.auditorium_ground_storey(detail);
        self.auditorium_upper(detail);
        self.auditorium_entablature(detail);
        self.auditorium_back_wall(detail);
        self.auditorium_roof(detail);
        self.auditorium_dome(detail);
    }

    fn auditorium_ground_storey(&mut self, detail: bool) {
        for edge in (0..PLAN.len()).filter(|&edge| edge != BACK_EDGE) {
            let (face, half) = Face::of(&PLAN, edge);
            let main = [SOUTH_EDGE, NORTH_EDGE, EAST_EDGE].contains(&edge);
            // The corners face the streets to the north and south east; the western ones are plain.
            let arches: Vec<Arch> = if main {
                bays(&face, edge).into_iter().map(door).collect()
            } else if edge == 12 || edge == 16 {
                vec![door(0.0)]
            } else {
                Vec::new()
            };
            // The walls go down into the ground, however it slopes. The plinth between the doors is darker and proud.
            self.aud_arched_wall(STONE, &face, [-half, half], [-4.5, COPING], &arches, 0.3);
            let mut x = -half;
            for arch in &arches {
                self.aud_panel(WORN, &face, [x, arch.at - arch.half], [-4.5, 0.6], 0.03);
                x = arch.at + arch.half;
            }
            self.aud_panel(WORN, &face, [x, half], [-4.5, 0.6], 0.03);
            if detail {
                self.aud_joints(&face, [-half, half], [0.6, COPING], &arches);
                self.aud_panel(JOINT, &face, [-half, half], [-0.01, 0.01], 0.001);
            }
            for (i, arch) in arches.iter().enumerate() {
                self.auditorium_door(&face, arch, detail, detail && hall::STREET_DOORS.contains(&(edge, i)));
            }
            if !detail {
                continue;
            }
            // Lanterns on the piers between the doors, and on each side of a corner's door.
            if main {
                for pair in arches.windows(2) {
                    self.aud_wall_lantern(&face, (pair[0].at + pair[1].at) / 2.0, 2.5);
                }
            } else if !arches.is_empty() {
                for side in [-1.55, 1.55] {
                    self.aud_wall_lantern(&face, side, 2.5);
                }
            }
        }
        // The coping that the columns stand on, a little proud of the wall.
        self.aud_ring(PALE, &PLAN, [0.12, -0.6], [COPING + 0.005, DECK_TOP], &[BACK_EDGE]);
        self.aud_ring(SHADE, &PLAN, [0.16, -0.1], [COPING, COPING + 0.08], &[BACK_EDGE]);
        self.aud_between(SHADE, &PLAN, &UPPER, F + DECK_TOP - 0.02, true);
    }

    /// Cream French doors under a half-round fanlight.
    fn auditorium_door(&mut self, face: &Face, arch: &Arch, detail: bool, opens: bool) {
        const BACK: f32 = 0.3;
        // Leaves that open are drawn by the game: here is only what is over them.
        self.aud_arch_fill(
            GLASS,
            face,
            &Arch {
                sill: if opens { arch.spring } else { arch.sill },
                ..*arch
            },
            BACK,
        );
        if !detail {
            return;
        }
        self.aud_archivolt(PALE, face, arch, 0.24, 0.07);
        let proud = -BACK + 0.06;
        // The frame, the bar across the head of the leaves, and the gap between them.
        if !opens {
            for x in [-arch.half + 0.06, -0.06, 0.06, arch.half - 0.06] {
                self.aud_slab(
                    FRAME,
                    face,
                    arch.at + x,
                    arch.spring / 2.0,
                    proud,
                    [0.11, arch.spring, 0.06],
                );
            }
            self.aud_slab(FRAME, face, arch.at, 0.35, proud, [arch.half * 2.0, 0.6, 0.05]);
            for i in 0..6 {
                let y = 0.65 + (arch.spring - 0.65) * i as f32 / 5.0;
                self.aud_slab(FRAME, face, arch.at, y, proud, [arch.half * 2.0, 0.05, 0.05]);
            }
            for x in [-0.5, 0.5] {
                self.aud_slab(
                    FRAME,
                    face,
                    arch.at + x,
                    arch.spring / 2.0,
                    proud,
                    [0.045, arch.spring, 0.05],
                );
            }
        }
        self.aud_slab(
            FRAME,
            face,
            arch.at,
            arch.spring,
            proud + 0.02,
            [arch.half * 2.0, 0.14, 0.08],
        );
        self.aud_fan_bars(FRAME, face, arch, BACK - 0.04, 7, 0.045);
        let rim = arch.curve(-0.05, 12);
        for pair in rim.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|(x, y)| face.point(x, y, proud - 0.02));
            self.aud_bar(FRAME, face, a, b, 0.1);
        }
    }

    /// The wall behind the columns, the columns, their railings and the coffered ceiling over them.
    fn auditorium_upper(&mut self, detail: bool) {
        // The faces of `UPPER` with a row of arches, and the faces of `PLAN` that they are behind.
        const ROWS: [(usize, usize); 3] = [(0, NORTH_EDGE), (4, EAST_EDGE), (8, SOUTH_EDGE)];
        for edge in (0..UPPER.len()).filter(|&edge| edge != 12) {
            let (face, half) = Face::of(&UPPER, edge);
            let row = ROWS.iter().find(|row| row.0 == edge);
            let diagonal = [2, 6, 10, 14].contains(&edge);
            let arches: Vec<Arch> = match row {
                // The end bays are moved in, clear of the corners.
                Some(&(_, outer)) => bays(&Face::of(&PLAN, outer).0, outer)
                    .into_iter()
                    .map(|at| window(f32::clamp(at, -half + 1.15, half - 1.15)))
                    .collect(),
                None if diagonal => vec![window(0.0)],
                None => Vec::new(),
            };
            self.aud_arched_wall(STONE, &face, [-half, half], [DECK_TOP, CEILING], &arches, 0.3);
            if detail {
                self.aud_joints(&face, [-half, half], [DECK_TOP, CEILING], &arches);
            }
            for (i, arch) in arches.iter().enumerate() {
                // The south face, the corners and the ends of the others are blind niches.
                let blind = diagonal || edge == 8 || i == 0 || i + 1 == arches.len();
                self.aud_arch_fill(if blind { SHADE } else { GLASS }, &face, arch, 0.3);
                if !detail {
                    continue;
                }
                self.aud_archivolt(PALE, &face, arch, 0.24, 0.08);
                self.aud_slab(
                    PALE,
                    &face,
                    arch.at,
                    arch.spring + arch.rise + 0.14,
                    0.14,
                    [0.26, 0.42, 0.14],
                );
                for side in [-1.0, 1.0] {
                    self.aud_slab(
                        PALE,
                        &face,
                        arch.at + side * (arch.half + 0.14),
                        arch.spring,
                        0.12,
                        [0.34, 0.16, 0.12],
                    );
                }
                if blind {
                    // A shell in the head of the niche.
                    self.aud_fan_bars(PALE, &face, arch, 0.27, 9, 0.06);
                    self.aud_slab(PALE, &face, arch.at, arch.spring, -0.22, [arch.half * 2.0, 0.12, 0.08]);
                } else {
                    for x in [-0.45, 0.0, 0.45] {
                        let tall = arch.head(x) - arch.sill;
                        self.aud_slab(
                            FRAME,
                            &face,
                            arch.at + x,
                            arch.sill + tall / 2.0,
                            -0.26,
                            [0.05, tall, 0.04],
                        );
                    }
                    for i in 1..7 {
                        let y = arch.sill + (arch.spring - arch.sill) * i as f32 / 6.0;
                        self.aud_slab(FRAME, &face, arch.at, y, -0.26, [arch.half * 2.0, 0.05, 0.04]);
                    }
                    self.aud_fan_bars(FRAME, &face, arch, 0.26, 5, 0.04);
                }
            }
        }

        for at in columns() {
            self.aud_column(at, DECK_TOP, CEILING, detail);
        }
        self.aud_between(SHADE, &PLAN, &UPPER, F + CEILING + 0.3, false);
        if !detail {
            return;
        }
        // Beams across the ceiling from each column to the wall, and one along between them.
        for (edge, front) in [(NORTH_EDGE, 177.1), (EAST_EDGE, -175.6), (SOUTH_EDGE, 228.4)] {
            let face = Face::of(&PLAN, edge).0;
            let back = match edge {
                NORTH_EDGE => 180.2,
                EAST_EDGE => -178.6,
                _ => 225.0,
            };
            let across = (face.at.y - back) * face.out.y + (face.at.x - back) * face.out.x;
            for i in 0..10 {
                let p = match edge {
                    EAST_EDGE => vec2(front, COLUMN_Z + BAY * i as f32),
                    _ => vec2(COLUMN_X + BAY * i as f32, front),
                };
                self.aud_slab(
                    PALE,
                    &face,
                    face.along(p),
                    CEILING + 0.18,
                    -0.2,
                    [0.5, 0.3, across - 0.2],
                );
            }
            let half = BAY * 4.5;
            let middle = face.along(match edge {
                EAST_EDGE => vec2(front, COLUMN_Z + half),
                _ => vec2(COLUMN_X + half, front),
            });
            self.aud_slab(
                PALE,
                &face,
                middle,
                CEILING + 0.24,
                -across * 0.55,
                [half * 2.0, 0.18, 0.35],
            );
            for i in (1..9).step_by(2) {
                let at = face.point(middle - half + BAY * (i as f32 + 0.5), 0.0, -across * 0.55);
                self.aud_cuboid(IRON, at + Vec3::Y * 11.3, Vec3::X, Vec3::new(0.025, 2.4, 0.025));
                self.aud_cuboid(0xe8dcae, at + Vec3::Y * 9.85, Vec3::X, Vec3::new(0.3, 0.45, 0.3));
                for (y, wide) in [(9.58, 0.3), (10.12, 0.42)] {
                    self.aud_cuboid(IRON, at + Vec3::Y * y, Vec3::X, Vec3::new(wide, 0.09, wide));
                }
            }
        }
        // Railings between the columns, round each face and corner.
        let mut runs: Vec<[Vec2; 2]> = Vec::new();
        for i in 0..9 {
            let (a, b) = (BAY * i as f32, BAY * (i + 1) as f32);
            runs.push([vec2(COLUMN_X + a, 177.0), vec2(COLUMN_X + b, 177.0)]);
            runs.push([vec2(COLUMN_X + a, 228.5), vec2(COLUMN_X + b, 228.5)]);
            runs.push([vec2(-175.5, COLUMN_Z + a), vec2(-175.5, COLUMN_Z + b)]);
        }
        let corners = [
            [(-182.2, 177.1), (-182.2, 181.2), (-179.6, 183.9), (-175.6, 183.9)],
            [(-175.6, 221.6), (-179.6, 221.6), (-182.2, 224.3), (-182.2, 228.4)],
            [(-219.8, 228.4), (-219.8, 224.3), (-222.5, 221.6), (-226.9, 221.6)],
            [(-226.9, 183.9), (-222.5, 183.9), (-219.8, 181.2), (-219.8, 177.1)],
        ];
        for corner in corners {
            runs.extend(corner.windows(2).map(|w| [vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)]));
        }
        for [a, b] in runs {
            let way = (b - a).normalize();
            let at = |p: Vec2| Vec3::new(p.x, F + DECK_TOP, p.y);
            self.aud_railing(at(a + way * 0.6), at(b - way * 0.6));
        }
    }

    fn auditorium_entablature(&mut self, detail: bool) {
        let skip = [BACK_EDGE];
        self.aud_ring(PALE, &PLAN, [0.02, -1.35], [CEILING, 13.2], &skip);
        self.aud_ring(SHADE, &PLAN, [0.07, -0.1], [13.08, 13.2], &skip);
        self.aud_ring(FRIEZE, &PLAN, [0.0, -1.3], [13.2, 14.2], &skip);
        self.aud_ring(PALE, &PLAN, [0.15, -0.1], [14.2, 14.35], &skip);
        self.aud_ring(PALE, &PLAN, [0.5, -0.1], [14.45, 14.7], &skip);
        self.aud_ring(STONE, &PLAN, [-0.1, -0.6], [14.7, PARAPET - 0.1], &skip);
        self.aud_ring(WORN, &PLAN, [-0.02, -0.68], [PARAPET - 0.1, PARAPET], &skip);
        if !detail {
            return;
        }
        // Small dentils under the cornice.
        for edge in (0..PLAN.len()).filter(|&edge| edge != BACK_EDGE) {
            let (face, half) = Face::of(&PLAN, edge);
            let count = (half * 2.0 / 0.32) as usize;
            for i in 0..count {
                let along = (i as f32 + 0.5 - count as f32 / 2.0) * 0.32;
                self.aud_slab(STONE, &face, along, 14.4, 0.27, [0.16, 0.12, 0.2]);
            }
        }
        // The words, each between two wreaths. Ends whose words are not known have the wreaths alone.
        let words: [(usize, Vec2, &'static str); 14] = [
            (EAST_EDGE, vec2(-174.85, 187.4), "MANUFACTURING"),
            (13, vec2(-176.95, 183.5), "SCIENCE"),
            (11, vec2(-181.9, 178.55), "COMMERCE"),
            (NORTH_EDGE, vec2(-185.8, 176.45), "LITERATURE"),
            (EAST_EDGE, vec2(-174.85, 218.1), "AGRICULTURE"),
            (SOUTH_EDGE, vec2(-185.8, 229.1), "TRANSPORTATION"),
            (NORTH_EDGE, vec2(-216.4, 176.4), ""),
            (SOUTH_EDGE, vec2(-216.4, 229.05), ""),
            (1, vec2(-220.27, 227.0), ""),
            (3, vec2(-225.4, 221.9), ""),
            (7, vec2(-225.4, 183.48), ""),
            (9, vec2(-220.5, 178.6), ""),
            (15, vec2(-176.9, 221.95), ""),
            (17, vec2(-181.65, 226.9), ""),
        ];
        for (edge, at, word) in words {
            let face = Face::of(&PLAN, edge).0;
            self.auditorium_inscription(&face, face.along(at), word);
        }
    }

    /// Incised capitals in the frieze between two wreaths.
    fn auditorium_inscription(&mut self, face: &Face, along: f32, word: &'static str) {
        // Metres to a pixel of the picture: each dot of a letter is two pixels.
        const PIXEL: f32 = 0.026;
        let letters = if word.is_empty() { 0.0 } else { word.len() as f32 * 12.0 };
        let width = (letters + 76.0).ceil();
        let wreath = |shapes: &mut Vec<Shape>, x: f32| {
            shapes.push(Shape::Ellipse(CARVED, [x, 15.0], [13.0, 13.0], 0.0));
            shapes.push(Shape::Ellipse(FRIEZE, [x, 15.0], [8.0, 8.0], 0.0));
            for i in 0..14 {
                let angle = TAU * i as f32 / 14.0;
                let at = [x + angle.cos() * 11.0, 15.0 + angle.sin() * 11.0];
                shapes.push(Shape::Ellipse(SHADE, at, [3.5, 1.4], angle.to_degrees() + 55.0));
            }
            shapes.push(Shape::rect(CARVED, [x - 4.0, 26.0, x + 4.0, 30.0]));
        };
        let mut shapes = Vec::new();
        wreath(&mut shapes, 16.0);
        wreath(&mut shapes, width - 16.0);
        if !word.is_empty() {
            shapes.push(Shape::Text(CARVED, word, [width / 2.0, 15.0], 2.0));
        }
        let corner = face.point(along - width * PIXEL / 2.0, 13.7 + 15.0 * PIXEL, 0.012);
        self.picture(
            Place {
                corner,
                right: face.right3(),
                down: Vec3::NEG_Y,
                out: face.out3(),
            },
            [width, 31.0],
            PIXEL,
            1.0,
            &shapes,
        );
    }

    /// The west side: one blank wall of rough buff-brown masonry, from the ground to the roof.
    fn auditorium_back_wall(&mut self, detail: bool) {
        let (face, half) = Face::of(&PLAN, BACK_EDGE);
        self.aud_panel(BACK, &face, [-half, half], [-4.5, ROOF], 0.0);
        for (side, way) in [(-half, -1.0), (half, 1.0)] {
            let edge = [
                face.point(side, DECK_TOP, 0.0),
                face.point(side, ROOF, 0.0),
                face.point(side, ROOF, -0.5),
                face.point(side, DECK_TOP, -0.5),
            ];
            self.aud_flat_quad(BACK, edge, face.right3() * way);
        }
        self.aud_slab(0x968c7c, &face, 0.0, ROOF + 0.1, 0.08, [half * 2.0, 0.2, 0.6]);
        if !detail {
            return;
        }
        // Blocks of many shades mottle it.
        const SHADES: [Rgb; 6] = [0xc0a788, 0xbaa184, 0xb59d80, 0xbda68a, 0xa08a70, 0xc4ab8c];
        let (mut y, mut course) = (-1.0, 0);
        while y < ROOF - 0.01 {
            let tall = 0.42_f32.min(ROOF - y);
            let mut x = -half + if course % 2 == 0 { 0.0 } else { 0.4 };
            while x < half - 0.05 {
                let wide = (0.6 + self.random() * 0.7).min(half - x);
                // Weathering gathers under the coping.
                let shade = if y > ROOF - 1.3 && self.random() < 0.4 {
                    SHADES[4]
                } else {
                    SHADES[(self.random() * 6.0) as usize % 6]
                };
                self.aud_panel(
                    shade,
                    &face,
                    [x + 0.02, x + wide - 0.02],
                    [y + 0.02, y + tall - 0.02],
                    0.006,
                );
                x += wide;
            }
            y += tall;
            course += 1;
        }
    }

    fn auditorium_roof(&mut self, detail: bool) {
        let foot = crate::city::world::outdoors::round(DOME, RIM, 48);
        self.aud_between(DECK, &PLAN, &foot, F + ROOF, true);
        // The chimney, at the southwest.
        self.aud_cuboid(
            0xb4a58a,
            Vec3::new(-227.0, F + 16.5, 217.5),
            Vec3::X,
            Vec3::new(2.0, 9.0, 3.0),
        );
        self.aud_cuboid(
            WORN,
            Vec3::new(-227.0, F + 21.1, 217.5),
            Vec3::X,
            Vec3::new(2.3, 0.25, 3.3),
        );
        if !detail {
            return;
        }
        // Hooded vents in a ring round the dome, each turned to face it.
        const VENTS: [(f32, f32); 13] = [
            (-208.8, 183.2),
            (-200.8, 181.5),
            (-192.4, 183.3),
            (-185.6, 188.1),
            (-180.9, 195.1),
            (-179.5, 202.9),
            (-180.9, 211.3),
            (-185.6, 218.4),
            (-192.6, 222.8),
            (-200.8, 224.5),
            (-208.9, 222.8),
            (-215.8, 218.1),
            (-215.8, 188.0),
        ];
        for (x, z) in VENTS {
            let p = vec2(x, z);
            let out = (p - DOME).normalize();
            let along = Vec3::new(-out.y, 0.0, out.x);
            let at = Vec3::new(p.x, F + ROOF, p.y);
            self.aud_cuboid(0x6e6a62, at + Vec3::Y * 0.2, along, Vec3::new(1.3, 0.4, 0.7));
            self.aud_cuboid(0xd8d8d2, at + Vec3::Y * 0.55, along, Vec3::new(1.7, 0.35, 1.0));
            self.aud_cuboid(0xc4c4be, at + Vec3::Y * 0.8, along, Vec3::new(1.5, 0.18, 0.7));
        }
        for z in [196.4, 209.9] {
            self.aud_cuboid(
                0xe4e4de,
                Vec3::new(-224.9, F + ROOF + 0.32, z),
                Vec3::X,
                Vec3::new(2.9, 0.65, 4.6),
            );
        }
    }

    /// A wide, shallow cap of pale green copper with thin standing seams.
    fn auditorium_dome(&mut self, detail: bool) {
        let middle = Vec3::new(DOME.x, F + APEX - SPHERE, DOME.y);
        let foot = (RIM / SPHERE).asin();
        let (around, rings) = if detail { (96, 14) } else { (32, 5) };
        // The way out from the sphere's middle, `turn` round it and `tip` from the top.
        let way = |turn: f32, tip: f32| Vec3::new(tip.sin() * turn.cos(), tip.cos(), tip.sin() * turn.sin());
        for i in 0..around {
            let [t0, t1] = [i, i + 1].map(|i| TAU * i as f32 / around as f32);
            for j in 0..rings {
                let [p0, p1] = [j, j + 1].map(|j| foot * j as f32 / rings as f32);
                let corners = [way(t0, p0), way(t1, p0), way(t1, p1), way(t0, p1)].map(|n| (middle + n * SPHERE, n));
                // Sheets weather a little differently from each other.
                let shade = if detail && (i * 7 + j * 3) % 11 < 3 {
                    0x9bbfae
                } else {
                    COPPER
                };
                let inner = j == 0;
                self.tinted(shade, |batch| {
                    let count = if inner { 3 } else { 4 };
                    let corners = if inner {
                        [corners[0], corners[2], corners[3], corners[3]]
                    } else {
                        corners
                    };
                    batch.fan(corners.into_iter().take(count));
                });
                if detail {
                    // A raised seam up the side of each sheet, stopping short of the apex.
                    if j > 0 || i % 4 == 0 {
                        let side = Vec3::new(-t0.sin(), 0.0, t0.cos()) * 0.03;
                        let [a, b] = [p0, p1].map(|p| middle + way(t0, p) * (SPHERE + 0.04));
                        let narrow = if j == 0 { 0.2 } else { 1.0 };
                        self.aud_flat_quad(
                            SEAM,
                            [a - side * narrow, a + side * narrow, b + side, b - side],
                            way(t0, (p0 + p1) / 2.0),
                        );
                    }
                }
            }
            // The ring seam, and the dark kerb at the foot.
            let ring = (11.5 / SPHERE).asin();
            if detail {
                let corners = [
                    way(t0, ring - 0.002),
                    way(t1, ring - 0.002),
                    way(t1, ring + 0.002),
                    way(t0, ring + 0.002),
                ];
                self.aud_flat_quad(SEAM, corners.map(|n| middle + n * (SPHERE + 0.05)), way(t0, ring));
            }
            let at = |turn: f32, r: f32, y: f32| Vec3::new(DOME.x + r * turn.cos(), F + y, DOME.y + r * turn.sin());
            let out = Vec3::new(t0.cos(), 0.0, t0.sin());
            self.aud_flat_quad(
                0x55655c,
                [
                    at(t0, RIM + 0.25, ROOF),
                    at(t1, RIM + 0.25, ROOF),
                    at(t1, RIM + 0.25, KERB),
                    at(t0, RIM + 0.25, KERB),
                ],
                out,
            );
            self.aud_flat_quad(
                0x6c8274,
                [
                    at(t0, RIM + 0.25, KERB),
                    at(t1, RIM + 0.25, KERB),
                    at(t1, RIM - 0.05, KERB),
                    at(t0, RIM - 0.05, KERB),
                ],
                Vec3::Y,
            );
        }
        // Only a small cap at the apex.
        let top = Vec3::new(DOME.x, F + APEX, DOME.y);
        for i in 0..8 {
            let [a, b] = [i, i + 1].map(|i| {
                top + Vec3::new(
                    (PI / 4.0 * i as f32).cos() * 0.6,
                    0.05,
                    (PI / 4.0 * i as f32).sin() * 0.6,
                )
            });
            self.tinted(0x6c8274, |batch| {
                batch.triangle([a, b, top + Vec3::Y * 0.1], (a + b) / 2.0 - top + Vec3::Y * 0.5)
            });
        }
    }
}

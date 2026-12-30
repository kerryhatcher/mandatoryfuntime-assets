// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
#![allow(dead_code)]
use crate::{kit::Slab, *};
#[derive(Clone, Copy)]
pub struct Frame {
    pub origin: Vec2,
    pub u: Vec2,
    pub v: Vec2,
}

impl Frame {
    pub fn at(&self, u: f32, v: f32) -> Vec2 {
        self.origin + self.u * u + self.v * v
    }

    /// A rectangle from (`u0`, `v0`) to (`u1`, `v1`).
    pub fn rect(&self, [u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
        [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
            .map(|(u, v)| self.at(u, v).into())
            .to_vec()
    }

    pub fn outline(&self, corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
        corners.iter().map(|&[u, v]| self.at(u, v).into()).collect()
    }
}

pub struct Part {
    pub mat: Mat,
    pub plan: Vec<[f32; 2]>,
    pub low: f32,
    pub high: f32,
    pub solid: bool,
}

/// Words on a wall, centred on `at` and read from the side that `out` points to.
pub struct Sign {
    pub text: String,
    pub mat: Mat,
    pub at: Vec3,
    pub out: Vec2,
    /// The size of one dot of a letter.
    pub pixel: f32,
}

#[derive(Default)]
pub struct Model {
    pub parts: Vec<Part>,
    pub slabs: Vec<Slab>,
    pub signs: Vec<Sign>,
    /// Where each lamp is, its brightness in lumens, and how far it reaches.
    pub lights: Vec<(Vec3, f32, f32)>,
    /// What is in the way and not drawn: plan, foot and top.
    pub felt: Vec<(Vec<[f32; 2]>, f32, f32)>,
    /// Which of the parts, slabs and signs are inside: from and to of each.
    inside: Vec<[std::ops::Range<usize>; 3]>,
}

impl Model {
    /// Builds something that is inside, and is only drawn when the player is near. It is felt from anywhere.
    pub fn indoors(&mut self, build: impl FnOnce(&mut Self)) {
        let count = |m: &Self| [m.parts.len(), m.slabs.len(), m.signs.len()];
        let before = count(self);
        build(self);
        let after = count(self);
        self.inside.push([0, 1, 2].map(|k| before[k]..after[k]));
    }

    /// Draws one of the parts (0), slabs (1) or signs (2) where it belongs.
    fn apart(&self, s: &mut Scene, kind: usize, which: usize, draw: impl FnOnce(&mut Scene)) {
        if self
            .inside
            .iter()
            .any(|ranges| ranges[kind].contains(&which))
        {
            s.indoors(draw)
        } else {
            draw(s)
        }
    }

    /// The edge of a floor or of steps from `a` to `b`, which nobody steps over.
    pub fn edge(&mut self, a: Vec2, b: Vec2, thick: f32, low: f32, high: f32) {
        self.felt.push((wound(Self::band(a, b, thick)), low, high));
    }

    /// Something that is in the way.
    pub fn solid(&mut self, mat: Mat, plan: Vec<[f32; 2]>, low: f32, high: f32) {
        self.parts.push(Part {
            mat,
            plan: wound(plan),
            low,
            high,
            solid: true,
        });
    }

    /// Something that is only seen.
    pub fn show(&mut self, mat: Mat, plan: Vec<[f32; 2]>, low: f32, high: f32) {
        self.parts.push(Part {
            mat,
            plan: wound(plan),
            low,
            high,
            solid: false,
        });
    }

    /// The plan of a band `thick` wide with its middle on the line from `a` to `b`.
    pub fn band(a: Vec2, b: Vec2, thick: f32) -> Vec<[f32; 2]> {
        let side = (b - a).normalize_or_zero().perp() * thick / 2.0;
        [a + side, b + side, b - side, a - side]
            .map(Into::into)
            .to_vec()
    }

    /// A band of stone round an outline: it stands `proud` of the wall, and goes `deep` in from there.
    #[allow(clippy::too_many_arguments)]
    pub fn course(
        &mut self,
        mat: Mat,
        outline: &[[f32; 2]],
        proud: f32,
        deep: f32,
        low: f32,
        high: f32,
    ) {
        let outline = wound(outline.to_vec());
        for i in 0..outline.len() {
            let (a, b) = (
                Vec2::from(outline[i]),
                Vec2::from(outline[(i + 1) % outline.len()]),
            );
            let along = (b - a).normalize_or_zero();
            // An outline that is wound this way has its outside on this side.
            let out = -along.perp();
            let (a, b) = (a - along * proud, b + along * proud);
            let plan = [
                a + out * proud,
                b + out * proud,
                b + out * (proud - deep),
                a + out * (proud - deep),
            ];
            self.show(mat, plan.map(Into::into).to_vec(), low, high);
        }
    }

    /// A flat-roofed block: walls from `foot` to the roof, what the roof is covered in, and a coping up to `parapet`.
    #[allow(clippy::too_many_arguments)]
    pub fn mass(
        &mut self,
        wall: Mat,
        cover: Mat,
        coping: Mat,
        outline: Vec<[f32; 2]>,
        foot: f32,
        roof: f32,
        parapet: f32,
    ) {
        self.course(coping, &outline, 0.06, 0.36, roof - 0.25, parapet);
        self.show(cover, outline.clone(), roof, roof + 0.03);
        self.solid(wall, outline, foot, roof);
    }

    /// A straight wall from `a` to `b`, with openings. Each is from and to along the wall, in metres from `a`,
    /// and the heights of its foot and top.
    #[allow(clippy::too_many_arguments)] // A wall is that much.
    pub fn wall(
        &mut self,
        mat: Mat,
        a: Vec2,
        b: Vec2,
        thick: f32,
        low: f32,
        high: f32,
        openings: &[[f32; 4]],
    ) {
        let (length, along) = (a.distance(b), (b - a).normalize_or_zero());
        // The wall is cut at every side of every opening, and each piece keeps the heights that no opening takes.
        let mut cuts: Vec<f32> = openings
            .iter()
            .flat_map(|o| [o[0], o[1]])
            .chain([0.0, length])
            .map(|s| s.clamp(0.0, length))
            .collect();
        cuts.sort_by(f32::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        for pair in cuts.windows(2) {
            let middle = (pair[0] + pair[1]) / 2.0;
            let mut gaps: Vec<[f32; 2]> = openings
                .iter()
                .filter(|o| middle > o[0] && middle < o[1])
                .map(|o| [o[2], o[3]])
                .collect();
            gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let plan = Self::band(a + along * pair[0], a + along * pair[1], thick);
            let mut from = low;
            for [foot, top] in gaps.into_iter().chain([[high, high]]) {
                if foot.min(high) - from > 0.02 {
                    self.solid(mat, plan.clone(), from, foot.min(high));
                }
                from = from.max(top);
            }
        }
    }

    /// A level floor with its top at `y`.
    pub fn floor(&mut self, plan: Vec<[f32; 2]>, y: f32, thick: f32, top: Mat, under: Mat) {
        let at = Vec3::new(plan[0][0], y, plan[0][1]);
        self.slabs.push(Slab {
            plan: wound(plan),
            at,
            slope: Vec2::ZERO,
            thick,
            top,
            under,
        });
    }

    /// A sloping floor over a band `wide` across, from `a` at the height `y0` to `b` at `y1`.
    #[allow(clippy::too_many_arguments)]
    pub fn ramp(
        &mut self,
        a: Vec2,
        b: Vec2,
        wide: f32,
        y0: f32,
        y1: f32,
        thick: f32,
        top: Mat,
        under: Mat,
    ) {
        let along = (b - a).normalize_or_zero();
        let slope = along * (y1 - y0) / a.distance(b);
        self.slabs.push(Slab {
            plan: wound(Self::band(a, b, wide)),
            at: Vec3::new(a.x, y0, a.y),
            slope,
            thick,
            top,
            under,
        });
    }

    /// Closed, glazed exterior leaf. Keep the frame and pane in the shell
    /// even when no interior or interactive game door is loaded.
    pub fn closed_entry(&mut self, door: &Door) {
        let origin = Vec2::new(door.hinge.x, door.hinge.z);
        let y = door.hinge.y;
        let (w, h) = (door.width, door.height);
        let mut panel = |mat, a, b, low, high, depth, offset| {
            let at = origin - door.into * offset;
            self.show(
                mat,
                Self::band(at + door.along * a, at + door.along * b, depth),
                y + low,
                y + high,
            );
        };
        panel(door.mat, -0.01, 0.08, 0.0, h, 0.064, 0.0);
        panel(door.mat, w - 0.08, w + 0.01, 0.0, h, 0.064, 0.0);
        // Narrow weather seal between the paired leaves.
        panel(door.mat, w, w + 0.014, 0.0, h, 0.04, 0.0);
        panel(door.mat, 0.08, w - 0.08, 0.0, 0.26, 0.064, 0.0);
        panel(door.mat, 0.08, w - 0.08, h - 0.1, h, 0.064, 0.0);
        panel(Mat::ClearGlass, 0.08, w - 0.08, 0.26, h - 0.1, 0.025, 0.0);
        panel(door.mat, 0.08, w - 0.08, 0.96, 1.04, 0.06, 0.0);
        panel(Mat::Metal, w - 0.14, w - 0.1, 0.85, 1.25, 0.04, 0.045);
    }

    /// The strips that a door shuts against, which hide the gaps round it. They are on the side that it does not swing
    /// to. The latch has one too, unless another leaf meets it there.
    pub fn stops(&mut self, door: &Door, latch: bool) {
        let at = Vec2::new(door.hinge.x, door.hinge.z) - door.into * 0.045;
        let (low, high, far) = (door.hinge.y, door.hinge.y + door.height, door.width);
        let mut strip = |from: f32, to: f32, low: f32, high: f32| {
            self.show(
                door.mat,
                Self::band(at + door.along * from, at + door.along * to, 0.02),
                low,
                high,
            )
        };
        strip(-0.06, 0.02, low, high);
        if latch {
            strip(far - 0.02, far + 0.06, low, high);
        }
        strip(
            -0.06,
            if latch { far + 0.06 } else { far },
            high - 0.03,
            high + 0.06,
        );
    }

    /// Words on a wall.
    pub fn sign(&mut self, text: &str, mat: Mat, at: Vec2, y: f32, out: Vec2, pixel: f32) {
        self.signs.push(Sign {
            text: text.to_uppercase(),
            mat,
            at: Vec3::new(at.x, y, at.y),
            out: out.normalize(),
            pixel,
        });
    }

    pub fn light(&mut self, at: Vec2, y: f32, lumens: f32, reach: f32) {
        self.lights.push((Vec3::new(at.x, y, at.y), lumens, reach));
    }

    pub fn draw(&self, s: &mut Scene) {
        for (i, part) in self.parts.iter().enumerate() {
            self.apart(s, 0, i, |s| {
                let batch = s.mat(part.mat);
                batch.walls(&part.plan, part.low, part.high);
                batch.sheet(&part.plan, part.high, true);
                batch.sheet(&part.plan, part.low, false);
            });
        }
        for (i, slab) in self.slabs.iter().enumerate() {
            self.apart(s, 1, i, |s| slab.draw(s));
        }
        for (i, sign) in self.signs.iter().enumerate() {
            let out = Vec3::new(sign.out.x, 0.0, sign.out.y);
            let right = Vec3::Y.cross(out);
            self.apart(s, 2, i, |s| {
                s.letters(sign.mat, &sign.text, sign.at, right, out, sign.pixel)
            });
        }
    }
}

#[derive(Clone, Copy)]
pub struct Door {
    /// A name for the agent endpoint, and what the player sees.
    pub id: &'static str,
    pub label: &'static str,
    /// The foot of its hinge.
    pub hinge: Vec3,
    /// The level directions from the hinge along the shut door, and to the side that it opens to.
    pub along: Vec2,
    pub into: Vec2,
    pub width: f32,
    pub height: f32,
    pub mat: Mat,
    /// How many panes of glass its upper half has, side by side. With `ALL_GLASS` more, they go down to a low rail.
    pub panes: usize,
    /// Whether it is open at the start.
    pub open: bool,
}
pub fn steps(m: &mut Model, foot: Vec2, head: Vec2, wide: f32, [low, high]: [f32; 2], mat: Mat) {
    m.ramp(foot, head, wide, low, high, 0.05, mat, mat);
    let count = ((high - low) / 0.16).round().max(1.0) as usize;
    let level = |i: usize| low + (high - low) * i as f32 / count as f32;
    for i in 0..count {
        let from = foot.lerp(head, i as f32 / count as f32);
        m.show(
            mat,
            Model::band(from, head, wide),
            if i == 0 { low - 0.8 } else { level(i) },
            level(i + 1),
        );
    }
}
pub fn round(at: Vec2, radius: f32, sides: usize) -> Vec<[f32; 2]> {
    (0..sides)
        .map(|i| {
            (at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / sides as f32) * radius).into()
        })
        .collect()
}
impl Scene {
    pub fn car(&mut self, at: [f32; 2], heading: f32) {
        // It leans with the street.
        self.car_on(
            outdoors::up(at.into(), 0.0),
            map::ground_normal(at.into()),
            heading,
        );
    }

    /// A car on any floor. `up` is square to it.
    fn car_on(&mut self, base: Vec3, up: Vec3, heading: f32) {
        let paint = [
            Mat::WhiteCar,
            Mat::SilverCar,
            Mat::BlackCar,
            Mat::BlueCar,
            Mat::WhiteCar,
        ][(self.random() * 5.0) as usize % 5];
        let ahead = (Quat::from_rotation_y(heading.to_radians()) * Vec3::Z)
            .reject_from_normalized(up)
            .normalize();
        let side = ahead.cross(up);
        self.mat(paint)
            .tilted_block(base + up * 0.58, ahead, up, Vec3::new(4.4, 0.55, 1.8));
        self.mat(Mat::Glass).tilted_block(
            base - ahead * 0.25 + up * 1.08,
            ahead,
            up,
            Vec3::new(2.3, 0.48, 1.55),
        );
        self.mat(paint).tilted_block(
            base - ahead * 0.25 + up * 1.35,
            ahead,
            up,
            Vec3::new(1.9, 0.07, 1.5),
        );
        for (x, z) in [(1.35, 0.8), (1.35, -0.8), (-1.35, 0.8), (-1.35, -0.8)] {
            self.mat(Mat::Rubber).tilted_block(
                base + ahead * x + side * z + up * 0.32,
                ahead,
                up,
                Vec3::new(0.62, 0.62, 0.24),
            );
        }
        for z in [-0.65, 0.65] {
            self.mat(Mat::Trim).tilted_block(
                base + ahead * 2.2 + side * z + up * 0.65,
                ahead,
                up,
                Vec3::new(0.04, 0.16, 0.35),
            );
            self.mat(Mat::TailLight).tilted_block(
                base - ahead * 2.2 + side * z + up * 0.65,
                ahead,
                up,
                Vec3::new(0.04, 0.16, 0.35),
            );
        }
    }
}

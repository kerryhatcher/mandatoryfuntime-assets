//! Shapes and colours for the church, which the fellowship hall next door also draws with. Everything is in
//! block coordinates, with heights above `datum`.

use crate::{
    batch::triangulate,
    city::{
        world::art::{Place, Rgb, Shape},
        *,
    },
};

pub const STUCCO: Rgb = 0xe2dbc6;
pub const SHADE: Rgb = 0xcec7b4;
pub const TRIM: Rgb = 0xece8da;
pub const METAL: Rgb = 0x86a0a0;
pub const SEAM: Rgb = 0x6c8484;
pub const SPIRE: Rgb = 0x5c6c6c;
pub const DARK: Rgb = 0x201e1e;
pub const DOOR: Rgb = 0x481c18;
pub const GLASS: Rgb = 0x182030;
pub const GRANITE: Rgb = 0xb8b2aa;
pub const IRON: Rgb = 0x161412;
pub const AWNING: Rgb = 0x3e3432;
pub const TURF: Rgb = 0x688734;
pub const WALK: Rgb = 0xd6d1c4;
pub const GRASS: Rgb = 0x708036;
pub const MULCH: Rgb = 0x784e36;
pub const BRICK: Rgb = 0x8c4a38;
pub const HALL_ROOF: Rgb = 0x464844;

/// The ground in front of the sanctuary's door, which all heights here are measured from.
pub fn datum() -> f32 {
    map::ground(Vec2::new(-115.8, -4.0))
}

/// A point at a height above the datum.
pub fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, datum() + y, z)
}

/// The outline of a rectangle on the plan, wound as walls need it.
pub fn plan([x0, x1, z0, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// An upright flat wall: the plane at `c` of x or z, seen from the side that it faces.
#[derive(Clone, Copy)]
pub enum Face {
    /// The plane at this x, facing +x or -x. `s` runs along z.
    East(f32),
    West(f32),
    /// The plane at this z, facing +z or -z. `s` runs along x.
    South(f32),
    North(f32),
}

impl Face {
    pub fn out(self) -> Vec3 {
        match self {
            Face::East(_) => Vec3::X,
            Face::West(_) => Vec3::NEG_X,
            Face::South(_) => Vec3::Z,
            Face::North(_) => Vec3::NEG_Z,
        }
    }

    /// The way to a viewer's right.
    pub fn right(self) -> Vec3 {
        Vec3::Y.cross(self.out())
    }

    /// The point `s` along the wall, `y` up and `proud` out of it.
    pub fn p(self, s: f32, y: f32, proud: f32) -> Vec3 {
        let flat = match self {
            Face::East(x) | Face::West(x) => at(x, y, s),
            Face::South(z) | Face::North(z) => at(s, y, z),
        };
        flat + self.out() * proud
    }
}

/// The points of a round-headed opening, from its bottom corners up over the arch.
pub fn arched(s: f32, width: f32, sill: f32, crown: f32) -> Vec<[f32; 2]> {
    let radius = width / 2.0;
    let spring = crown - radius;
    let mut points = vec![[s - radius, sill], [s + radius, sill]];
    points.extend((0..=12).map(|i| {
        let (sin, cos) = (i as f32 * PI / 12.0).sin_cos();
        [s + radius * cos, spring + radius * sin]
    }));
    points
}

impl Scene {
    pub(in crate::city) fn fpc_box(&mut self, rgb: Rgb, [x0, x1]: [f32; 2], [y0, y1]: [f32; 2], [z0, z1]: [f32; 2]) {
        let middle = at((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
        self.tinted(rgb, |b| b.block(middle, Vec3::X, Vec3::new(x1 - x0, y1 - y0, z1 - z0)));
    }

    /// A box centred on a point, `size` along a level direction, up, and across.
    pub(in crate::city) fn fpc_block(&mut self, rgb: Rgb, middle: Vec3, along: Vec3, size: Vec3) {
        self.tinted(rgb, |b| b.block(middle, along, size));
    }

    pub(in crate::city) fn fpc_quad(&mut self, rgb: Rgb, corners: [Vec3; 4], normal: Vec3) {
        self.tinted(rgb, |b| b.quad(corners, normal));
    }

    pub(in crate::city) fn fpc_tri(&mut self, rgb: Rgb, corners: [Vec3; 3], normal: Vec3) {
        self.tinted(rgb, |b| b.triangle(corners, normal));
    }

    /// A square beam from one point to another.
    pub(in crate::city) fn fpc_beam(&mut self, rgb: Rgb, from: Vec3, to: Vec3, thick: f32) {
        let along = (to - from).normalize();
        let side = if along.y.abs() > 0.99 {
            Vec3::X
        } else {
            along.cross(Vec3::Y).normalize()
        };
        let up = side.cross(along);
        self.tinted(rgb, |b| {
            b.tilted_block((from + to) / 2.0, along, up, Vec3::new(from.distance(to), thick, thick))
        });
    }

    /// A flat shape on a wall, given as `[along, up]` points, `proud` of it. Its sides join it to the wall.
    pub(in crate::city) fn fpc_poly(&mut self, rgb: Rgb, face: Face, points: &[[f32; 2]], proud: f32) {
        let mut points = points.to_vec();
        let area: f32 = (0..points.len())
            .map(|i| Vec2::from(points[i]).perp_dot(Vec2::from(points[(i + 1) % points.len()])))
            .sum();
        if area < 0.0 {
            points.reverse();
        }
        let corner = |i: usize, proud: f32| face.p(points[i][0], points[i][1], proud);
        for t in triangulate(&points) {
            self.fpc_tri(rgb, t.map(|i| corner(i, proud)), face.out());
        }
        if proud > 0.0 {
            let middle = (0..points.len()).map(|i| corner(i, proud)).sum::<Vec3>() / points.len() as f32;
            for i in 0..points.len() {
                let j = (i + 1) % points.len();
                let edge = corner(j, proud) - corner(i, proud);
                let mut normal = edge.cross(face.out()).normalize_or_zero();
                if normal.dot((corner(i, proud) + corner(j, proud)) / 2.0 - middle) < 0.0 {
                    normal = -normal;
                }
                self.fpc_quad(
                    rgb,
                    [corner(i, 0.0), corner(j, 0.0), corner(j, proud), corner(i, proud)],
                    normal,
                );
            }
        }
    }

    /// A rectangle standing out from a wall.
    pub(in crate::city) fn fpc_slab(
        &mut self,
        rgb: Rgb,
        face: Face,
        [s0, s1]: [f32; 2],
        [y0, y1]: [f32; 2],
        proud: f32,
    ) {
        self.fpc_poly(rgb, face, &[[s0, y0], [s1, y0], [s1, y1], [s0, y1]], proud);
    }

    /// A round-headed flat shape on a wall.
    pub(in crate::city) fn fpc_arch(
        &mut self,
        rgb: Rgb,
        face: Face,
        s: f32,
        width: f32,
        [sill, crown]: [f32; 2],
        proud: f32,
    ) {
        self.fpc_poly(rgb, face, &arched(s, width, sill, crown), proud);
    }

    /// The band of a round arch: from `inner` to `inner + thick` of radius, round a centre at `spring`.
    pub(in crate::city) fn fpc_ring(
        &mut self,
        rgb: Rgb,
        face: Face,
        [s, spring]: [f32; 2],
        [inner, thick]: [f32; 2],
        turn: [f32; 2],
        proud: f32,
    ) {
        let steps = 16;
        for i in 0..steps {
            let angle = |k: usize| turn[0] + (turn[1] - turn[0]) * k as f32 / steps as f32;
            let p = |k: usize, r: f32| {
                let (sin, cos) = angle(k).sin_cos();
                face.p(s + r * cos, spring + r * sin, proud)
            };
            self.fpc_quad(
                rgb,
                [
                    p(i, inner),
                    p(i, inner + thick),
                    p(i + 1, inner + thick),
                    p(i + 1, inner),
                ],
                face.out(),
            );
            if proud > 0.0 {
                let (sin, cos) = ((angle(i) + angle(i + 1)) / 2.0).sin_cos();
                let radial = face.p(s + cos, spring + sin, 0.0) - face.p(s, spring, 0.0);
                let back = face.out() * proud;
                for (r, n) in [(inner, -radial), (inner + thick, radial)] {
                    self.fpc_quad(rgb, [p(i, r) - back, p(i, r), p(i + 1, r), p(i + 1, r) - back], n);
                }
            }
        }
    }

    /// The two rows of little corbels under a roof, along a line that may climb.
    pub(in crate::city) fn fpc_corbels(&mut self, rgb: Rgb, face: Face, [s0, y0]: [f32; 2], [s1, y1]: [f32; 2]) {
        let count = ((s1 - s0).abs() / 0.36).floor() as usize;
        for i in 0..count {
            let t = (i as f32 + 0.5) / count as f32;
            let (s, y) = (s0 + (s1 - s0) * t, y0 + (y1 - y0) * t);
            self.fpc_slab(rgb, face, [s - 0.09, s + 0.09], [y - 0.25, y], 0.14);
            let aside = if s1 > s0 { 0.09 } else { -0.09 };
            self.fpc_slab(
                rgb,
                face,
                [s + aside - 0.09, s + aside + 0.09],
                [y - 0.5, y - 0.25],
                0.08,
            );
        }
        // The course that they carry.
        let way = face.p(s1, y1, 0.08) - face.p(s0, y0, 0.08);
        let up = face.out().cross(way).normalize();
        let up = if up.y < 0.0 { -up } else { up };
        let middle = (face.p(s0, y0, 0.08) + face.p(s1, y1, 0.08)) / 2.0 + up * 0.06;
        self.tinted(rgb, |b| {
            b.tilted_block(middle, way.normalize(), up, Vec3::new(way.length(), 0.12, 0.2))
        });
    }

    /// An upright prism or a tapering one, with `sides` sides and flats to the north, south, east and west.
    /// `r0` and `r1` are half the widths across the flats at the bottom and top.
    pub(in crate::city) fn fpc_taper(
        &mut self,
        rgb: Rgb,
        [x, z]: [f32; 2],
        sides: usize,
        [y0, r0]: [f32; 2],
        [y1, r1]: [f32; 2],
    ) {
        let step = 2.0 * PI / sides as f32;
        let stretch = 1.0 / (step / 2.0).cos();
        let corner = |i: usize, r: f32, y: f32| {
            let (sin, cos) = ((i as f32 + 0.5) * step).sin_cos();
            at(x + cos * r * stretch, y, z + sin * r * stretch)
        };
        for i in 0..sides {
            let [a, b, c, d] = [
                corner(i, r0, y0),
                corner(i + 1, r0, y0),
                corner(i + 1, r1, y1),
                corner(i, r1, y1),
            ];
            let (sin, cos) = ((i + 1) as f32 * step).sin_cos();
            let normal = (Vec3::new(cos, 0.0, sin) * (y1 - y0) + Vec3::Y * (r0 - r1)).normalize();
            self.fpc_quad(rgb, [a, b, c, d], normal);
            self.fpc_tri(rgb, [d, c, at(x, y1, z)], Vec3::Y);
            self.fpc_tri(rgb, [a, b, at(x, y0, z)], Vec3::NEG_Y);
        }
    }

    /// One slope of a standing-seam roof, from the eave edge to the ridge. The eave runs along z from `z0` to `z1`.
    pub(in crate::city) fn fpc_slope(
        &mut self,
        rgb: Rgb,
        seam: Rgb,
        [x_eave, y_eave]: [f32; 2],
        [x_ridge, y_ridge]: [f32; 2],
        [z0, z1]: [f32; 2],
    ) {
        let (e0, e1) = (at(x_eave, y_eave, z0), at(x_eave, y_eave, z1));
        let (r0, r1) = (at(x_ridge, y_ridge, z0), at(x_ridge, y_ridge, z1));
        let mut normal = (r0 - e0).cross(e1 - e0).normalize();
        if normal.y < 0.0 {
            normal = -normal;
        }
        self.fpc_quad(rgb, [e0, e1, r1, r0], normal);
        self.fpc_quad(TRIM, [e0, e1, r1, r0].map(|p| p - Vec3::Y * 0.08), -normal);
        let count = ((z1 - z0) / 0.45).floor() as usize;
        for i in 0..=count {
            let z = z0 + 0.05 + (z1 - z0 - 0.1) * i as f32 / count.max(1) as f32;
            let (a, b) = (
                at(x_eave, y_eave, z) + normal * 0.03,
                at(x_ridge, y_ridge, z) + normal * 0.03,
            );
            self.fpc_beam(seam, a, b, 0.05);
        }
        // The dark gutter and the ridge.
        self.fpc_box(
            DARK,
            [x_eave - 0.12, x_eave + 0.12],
            [y_eave - 0.2, y_eave - 0.02],
            [z0, z1],
        );
    }

    /// Walls from below the ground, however it slopes, up to `top`.
    pub(in crate::city) fn fpc_shell_box(&mut self, rgb: Rgb, outline: &[[f32; 2]], top: f32) {
        let datum = datum();
        self.tinted(rgb, |b| {
            b.walls(outline, datum - 3.0, datum + top);
            b.sheet(outline, datum + top, true);
        });
    }

    /// A sash window on a wall, of `across` by `up` panes.
    pub(in crate::city) fn fpc_sash(
        &mut self,
        face: Face,
        s: f32,
        [y0, y1]: [f32; 2],
        width: f32,
        [across, up]: [usize; 2],
    ) {
        let half = width / 2.0;
        self.fpc_slab(TRIM, face, [s - half - 0.1, s + half + 0.1], [y0 - 0.1, y1 + 0.1], 0.04);
        self.fpc_slab(GLASS, face, [s - half, s + half], [y0, y1], 0.05);
        for i in 1..across {
            let x = s - half + width * i as f32 / across as f32;
            self.fpc_slab(TRIM, face, [x - 0.02, x + 0.02], [y0, y1], 0.07);
        }
        for i in 1..up {
            let y = y0 + (y1 - y0) * i as f32 / up as f32;
            self.fpc_slab(TRIM, face, [s - half, s + half], [y - 0.02, y + 0.02], 0.07);
        }
        self.fpc_slab(
            TRIM,
            face,
            [s - half - 0.18, s + half + 0.18],
            [y0 - 0.2, y0 - 0.08],
            0.14,
        );
    }

    /// A round-headed window of many panes.
    pub(in crate::city) fn fpc_round_window(&mut self, face: Face, s: f32, [sill, crown]: [f32; 2], width: f32) {
        let spring = crown - width / 2.0;
        self.fpc_arch(TRIM, face, s, width + 0.24, [sill - 0.1, crown + 0.12], 0.04);
        self.fpc_arch(GLASS, face, s, width, [sill, crown], 0.05);
        for x in [-width / 6.0, width / 6.0] {
            self.fpc_slab(TRIM, face, [s + x - 0.02, s + x + 0.02], [sill, spring], 0.07);
        }
        let mut y = sill + 0.5;
        while y < spring + 0.1 {
            self.fpc_slab(
                TRIM,
                face,
                [s - width / 2.0, s + width / 2.0],
                [y - 0.02, y + 0.02],
                0.07,
            );
            y += 0.5;
        }
        for i in 1..4 {
            let angle = i as f32 * PI / 4.0;
            let tip = face.p(s + width / 2.0 * angle.cos(), spring + width / 2.0 * angle.sin(), 0.07);
            self.fpc_beam(TRIM, face.p(s, spring, 0.07), tip, 0.035);
        }
        self.fpc_slab(
            TRIM,
            face,
            [s - width / 2.0 - 0.18, s + width / 2.0 + 0.18],
            [sill - 0.2, sill - 0.08],
            0.14,
        );
    }

    /// Paints a picture on a wall, its top left corner as a viewer sees it at `s` along and `y` up.
    pub(in crate::city) fn fpc_picture(
        &mut self,
        face: Face,
        [s, y]: [f32; 2],
        proud: f32,
        size: [f32; 2],
        cell: f32,
        shapes: &[Shape],
    ) {
        let corner = face.p(s, y, proud);
        self.picture(
            Place {
                corner,
                right: face.right(),
                down: Vec3::NEG_Y,
                out: face.out(),
            },
            size,
            0.01,
            cell,
            shapes,
        );
    }
}

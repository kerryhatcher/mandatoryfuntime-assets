// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use super::*;
/// map's origin, far away, the area of a strip a few centimetres wide is lost in the rounding.
fn winding(outline: &[[f32; 2]]) -> f32 {
    let from = |i: usize| Vec2::from(outline[i % outline.len()]) - Vec2::from(outline[0]);
    (0..outline.len())
        .map(|i| from(i).perp_dot(from(i + 1)))
        .sum()
}

/// The same outline, wound as the drawing and the walls need it.
pub fn wound(mut outline: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    if winding(&outline) < 0.0 {
        outline.reverse();
    }
    outline
}
/// A floor or a ramp: the plane that its top lies in, what it is covered in, and what is seen from below.
pub struct Slab {
    pub plan: Vec<[f32; 2]>,
    pub at: Vec3,
    pub slope: Vec2,
    pub thick: f32,
    pub top: Mat,
    pub under: Mat,
}

impl Slab {
    pub fn height(&self, p: Vec2) -> f32 {
        self.at.y + self.slope.dot(p - Vec2::new(self.at.x, self.at.z))
    }
}
impl Slab {
    pub fn draw(&self, s: &mut Scene) {
        let corner = |p: [f32; 2], drop: f32| Vec3::new(p[0], self.height(p.into()) - drop, p[1]);
        let normal = Vec3::new(-self.slope.x, 1.0, -self.slope.y).normalize();
        for t in crate::batch::triangulate(&self.plan) {
            s.mat(self.top)
                .triangle(t.map(|i| corner(self.plan[i], 0.0)), normal);
            s.mat(self.under)
                .triangle(t.map(|i| corner(self.plan[i], self.thick)), -normal);
        }
        for (a, b) in crate::batch::edges(&self.plan) {
            let (p, q) = ([a.x, a.z], [b.x, b.z]);
            s.mat(self.under).quad(
                [
                    corner(p, 0.0),
                    corner(q, 0.0),
                    corner(q, self.thick),
                    corner(p, self.thick),
                ],
                crate::batch::outward(a, b),
            );
        }
    }
}

impl Scene {
    pub fn solid(&mut self, mat: Mat, plan: Vec<[f32; 2]>, low: f32, high: f32) {
        self.gameplay.wall(&wound(plan.clone()), low, high);
        self.show(mat, plan, low, high)
    }
    pub fn show(&mut self, mat: Mat, plan: Vec<[f32; 2]>, low: f32, high: f32) {
        let plan = wound(plan);
        let b = self.mat(mat);
        b.walls(&plan, low, high);
        b.sheet(&plan, high, true);
        b.sheet(&plan, low, false);
    }
    pub fn edge(&mut self, a: Vec2, b: Vec2, thick: f32, low: f32, high: f32) {
        self.felt.push((wound(Self::band(a, b, thick)), low, high));
    }
    /// The plan of a band `thick` wide with its middle on the line from `a` to `b`.
    pub fn band(a: Vec2, b: Vec2, thick: f32) -> Vec<[f32; 2]> {
        let side = (b - a).normalize_or_zero().perp() * thick / 2.0;
        [a + side, b + side, b - side, a - side]
            .map(Into::into)
            .to_vec()
    }
    pub fn floor(&mut self, plan: Vec<[f32; 2]>, y: f32, thick: f32, top: Mat, under: Mat) {
        let at = Vec3::new(plan[0][0], y, plan[0][1]);
        let slab = Slab {
            plan: wound(plan),
            at,
            slope: Vec2::ZERO,
            thick,
            top,
            under,
        };
        self.gameplay.slab(&slab, "walk");
        slab.draw(self);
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
        let slab = Slab {
            plan: wound(Self::band(a, b, wide)),
            at: Vec3::new(a.x, y0, a.y),
            slope,
            thick,
            top,
            under,
        };
        self.gameplay.slab(&slab, "ramp");
        slab.draw(self);
    }
}

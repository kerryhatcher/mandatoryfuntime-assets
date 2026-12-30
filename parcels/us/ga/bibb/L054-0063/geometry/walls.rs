//! Walls with openings: each has a face on either side, and doors, windows or screens in it.

use super::*;
use crate::city::world::facade::sill;

/// How one side of a wall looks: its colour, that of its boards and frames, and what is on it.
#[derive(Clone, Copy)]
pub struct Look {
    pub wall: Ink,
    pub trim: Ink,
    pub kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Brick,
    /// Brick between timbers.
    Framed,
    Render,
    Plaster,
}

pub const BRICK: Look = Look {
    wall: WASHED,
    trim: TIMBER,
    kind: Kind::Brick,
};
pub const FRAMED: Look = Look {
    kind: Kind::Framed,
    ..BRICK
};
pub const RENDERED: Look = Look {
    wall: RENDER,
    trim: TIMBER,
    kind: Kind::Render,
};
pub const TENANT: Look = Look {
    wall: GREIGE,
    trim: WHITE,
    kind: Kind::Plaster,
};
pub const OWNER: Look = Look {
    wall: TAN,
    trim: DARK,
    kind: Kind::Plaster,
};
pub const DRESSING: Look = Look {
    wall: C(0xd8d3bb),
    trim: C(0xc9beab),
    kind: Kind::Plaster,
};

/// How a leaf hangs: what it is called, what it is made of, the panes in its upper half, whether it opens to the back of
/// the wall, whether its hinge is at the left as seen from the front, and whether it stands open at first.
#[derive(Clone, Copy)]
pub struct Leaf {
    pub id: &'static str,
    pub label: &'static str,
    pub mat: Mat,
    pub panes: usize,
    pub back: bool,
    pub left: bool,
    pub open: bool,
}

#[derive(Clone, Copy)]
pub enum Fill {
    Door(Leaf),
    /// Two leaves that meet: this one at the left, and the name of the other.
    Pair(Leaf, &'static str),
    /// Two casements side by side, or one.
    Casement(usize),
    /// Panes over a door.
    Transom,
    /// Laths in diamonds.
    Lattice,
}

/// An opening: from and to on the wall's own axis, its foot and its top.
pub struct Hole {
    pub at: [f32; 2],
    pub y: [f32; 2],
    pub fill: Fill,
}

/// A wall from `a` to `b`, the left and the right end of its front, in the frame `site`. `thick` is that of its front layer
/// and of its back one, and `high` how far its front goes up.
pub struct Run {
    pub site: &'static Site,
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub looks: [Look; 2],
    pub thick: [f32; 2],
    pub high: f32,
    pub holes: Vec<Hole>,
}

impl Run {
    fn length(&self) -> f32 {
        Vec2::from(self.a).distance(Vec2::from(self.b))
    }

    /// Its front, with `u` from `a`.
    pub fn front(&self) -> Face {
        let (f, half) = self.site.between(self.a, self.b);
        f.moved(-half, 0.0, 0.0)
    }

    fn deep(&self) -> f32 {
        self.thick[0] + self.thick[1]
    }

    /// The ends of an opening, in metres from `a`.
    fn ends(&self, h: &Hole) -> [f32; 2] {
        let axis = usize::from((self.b[1] - self.a[1]).abs() > (self.b[0] - self.a[0]).abs());
        let scale = self.length() / (self.b[axis] - self.a[axis]);
        let [p, q] = h.at.map(|x| (x - self.a[axis]) * scale);
        [p.min(q), p.max(q)]
    }

    fn gap(&self, h: &Hole) -> Gap {
        let [p, q] = self.ends(h);
        Gap::new((p + q) / 2.0, (q - p) / 2.0, h.y, 0.0)
    }

    fn is_way(h: &Hole) -> bool {
        matches!(h.fill, Fill::Door(_) | Fill::Pair(..))
    }

    /// Its pieces between the doors.
    fn pieces(&self) -> Vec<[f32; 2]> {
        let mut ways: Vec<_> = self
            .holes
            .iter()
            .filter(|h| Self::is_way(h))
            .map(|h| self.ends(h))
            .collect();
        ways.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut from = 0.0;
        let mut pieces = Vec::new();
        for [p, q] in ways.into_iter().chain([[self.length(), 0.0]]) {
            if p - from > 0.02 {
                pieces.push([from, p]);
            }
            from = q;
        }
        pieces
    }

    pub fn doors(&self) -> Vec<Door> {
        let f = self.front();
        let flat = |v: Vec3| Vec2::new(v.x, v.z);
        let mut doors = Vec::new();
        for h in &self.holes {
            let [p, q] = self.ends(h);
            let mut hang = |leaf: Leaf, left: bool, id: &'static str, width: f32| {
                let d = if leaf.back { -self.deep() + 0.03 } else { -0.03 };
                doors.push(Door {
                    id,
                    label: leaf.label,
                    hinge: f.p(if left { p + 0.05 } else { q - 0.05 }, h.y[0], d),
                    along: flat(f.right) * if left { 1.0 } else { -1.0 },
                    into: flat(f.out) * if leaf.back { -1.0 } else { 1.0 },
                    width,
                    height: h.y[1] - h.y[0] - 0.05,
                    mat: leaf.mat,
                    panes: leaf.panes,
                    open: leaf.open,
                });
            };
            match h.fill {
                Fill::Door(leaf) => hang(leaf, leaf.left, leaf.id, q - p - 0.1),
                Fill::Pair(leaf, other) => {
                    let width = (q - p - 0.1) / 2.0 - 0.005;
                    hang(leaf, true, leaf.id, width);
                    hang(leaf, false, other, width);
                }
                _ => {}
            }
        }
        doors
    }

    pub fn build(&self, m: &mut Model) {
        let pair = self.holes.iter().any(|h| matches!(h.fill, Fill::Pair(..)));
        for door in self.doors() {
            m.stops(&door, !pair);
        }
    }

    pub fn draw(&self, s: &mut Scene) {
        let (f, long, deep) = (self.front(), self.length(), self.deep());
        let gaps: Vec<_> = self.holes.iter().map(|h| self.gap(h)).collect();
        let outside = self.looks[0].kind != Kind::Plaster;
        let low = if outside { FOOT } else { FLOOR - 0.05 };
        // An opening goes down to just under the floor, so that no top of a wall lies in its plane.
        let through: Vec<_> = self
            .holes
            .iter()
            .zip(&gaps)
            .map(|(h, g)| Gap {
                foot: if Self::is_way(h) { g.foot - 0.02 } else { g.foot },
                ..*g
            })
            .collect();
        brickwork(
            s,
            self.looks[0].wall,
            f,
            [0.0, long],
            [low, self.high],
            self.thick[0],
            &through,
        );
        // The back is a little shorter, so that its ends don't lie in the face of the next wall.
        brickwork(
            s,
            self.looks[1].wall,
            f.moved(0.0, 0.0, -self.thick[0]),
            [0.03, long - 0.03],
            [FLOOR - 0.05, HEAD],
            self.thick[1],
            &through,
        );
        let back = Face::new(f.p(long, 0.0, -deep), -f.out);
        let turned: Vec<_> = gaps.iter().map(|g| Gap { u: long - g.u, ..*g }).collect();
        let pieces = self.pieces();
        let mirrored: Vec<_> = pieces.iter().map(|[a, b]| [long - b, long - a]).collect();
        self.dress(s, f, self.looks[0], &gaps, &pieces);
        self.dress(s, back, self.looks[1], &turned, &mirrored);
        for (h, g) in self.holes.iter().zip(&gaps) {
            let inks = self.looks.map(|l| l.trim);
            match h.fill {
                Fill::Casement(leaves) => casement(s, f, g, deep / 2.0, leaves, inks),
                Fill::Transom => transom(s, f, g, deep / 2.0, inks),
                Fill::Lattice => lattice(s, f, g, deep / 2.0, inks[0]),
                _ => {}
            }
        }
    }

    /// Boards round the openings, and what lies along the foot and the top of the wall.
    fn dress(&self, s: &mut Scene, f: Face, look: Look, gaps: &[Gap], pieces: &[[f32; 2]]) {
        let Look { trim, kind, .. } = look;
        for (g, h) in gaps.iter().zip(&self.holes) {
            let way = Self::is_way(h);
            match kind {
                Kind::Plaster => {
                    let foot = if way { FLOOR } else { g.foot };
                    for u in [
                        [g.u - g.half - 0.1, g.u - g.half - 0.004],
                        [g.u + g.half + 0.004, g.u + g.half + 0.1],
                    ] {
                        slab(s, trim, f, u, [foot, g.spring], [-0.01, 0.026]);
                    }
                    slab(
                        s,
                        trim,
                        f,
                        [g.u - g.half - 0.12, g.u + g.half + 0.12],
                        [g.spring + 0.004, g.spring + 0.13],
                        [-0.01, 0.032],
                    );
                    if !way && !matches!(h.fill, Fill::Transom) {
                        slab(
                            s,
                            trim,
                            f,
                            [g.u - g.half - 0.14, g.u + g.half + 0.14],
                            [g.foot - 0.045, g.foot - 0.004],
                            [-0.01, 0.06],
                        );
                        slab(
                            s,
                            trim,
                            f,
                            [g.u - g.half - 0.1, g.u + g.half + 0.1],
                            [g.foot - 0.13, g.foot - 0.045],
                            [-0.01, 0.026],
                        );
                    }
                }
                _ => {
                    slab(
                        s,
                        trim,
                        f,
                        [g.u - g.half - 0.1, g.u + g.half + 0.1],
                        [g.spring + 0.004, g.spring + 0.15],
                        [-0.05, 0.05],
                    );
                    if !way {
                        sill(s, trim, f, g);
                    }
                }
            }
        }
        match kind {
            Kind::Plaster => {
                for &[a, b] in pieces {
                    slab(s, trim, f, [a + 0.02, b - 0.02], [FLOOR, FLOOR + 0.17], [-0.01, 0.018]);
                }
            }
            Kind::Brick | Kind::Framed => {
                speckle(s, f, [0.0, self.length()], [FLOOR + 0.05, self.high], gaps);
                slab(
                    s,
                    RED_CLAY,
                    f,
                    [0.01, self.length() - 0.01],
                    [FOOT, FLOOR - 0.16],
                    [-0.05, 0.014],
                );
                if kind == Kind::Framed {
                    let long = self.length();
                    let sides = gaps.iter().flat_map(|g| [g.u - g.half - 0.06, g.u + g.half + 0.06]);
                    for u in sides.chain([0.08, long - 0.08]) {
                        slab(s, trim, f, [u - 0.06, u + 0.06], [FLOOR - 0.16, self.high], [0.0, 0.03]);
                    }
                    slab(
                        s,
                        trim,
                        f,
                        [0.01, long - 0.01],
                        [FLOOR - 0.16, FLOOR + 0.02],
                        [0.0, 0.036],
                    );
                }
            }
            Kind::Render => {}
        }
    }
}

/// Single bricks that show through the whitewash, or are whiter than the rest.
pub fn speckle(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], gaps: &[Gap]) {
    let mut dice = Dice((a * 977.0 + b * 131.0 + f.at.x * 17.0).abs() as u32 + 7);
    let mut laid = Vec::new();
    for _ in 0..((b - a) * (high - low) * 16.0) as usize {
        let (wide, rows) = (0.1 + 0.2 * dice.roll(), 1.0 + (dice.roll() * 1.7).floor());
        let u = a + 0.02 + (b - a - 0.04 - wide).max(0.0) * dice.roll();
        let y = low + ((high - low - rows * 0.075) * dice.roll() / 0.075).floor() * 0.075;
        let paint = BRICKS[(dice.roll() * 4.0) as usize % 4];
        let proud = 0.008 + 0.003 * (dice.roll() * 3.0).floor();
        let (r, tall) = ([u, y, u + wide, y + rows * 0.075], rows * 0.075);
        let alone = laid
            .iter()
            .all(|o: &[f32; 4]| r[2] < o[0] || r[0] > o[2] || y + tall <= o[1] + 0.01 || y >= o[3] - 0.01);
        let clear = alone
            && gaps.iter().all(|g| {
                u + wide < g.u - g.half - 0.12
                    || u > g.u + g.half + 0.12
                    || y + rows * 0.075 < g.foot - 0.15
                    || y > g.top() + 0.16
            });
        if clear {
            laid.push(r);
            slab(
                s,
                paint,
                f,
                [u, u + wide],
                [y, y + rows * 0.075 - 0.012],
                [-0.01, proud],
            );
        }
    }
}

/// A number from 0 to 1, always the same ones in turn.
pub struct Dice(pub u32);

impl Dice {
    pub fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// A member of a frame, with its own colour on each side.
fn member(s: &mut Scene, f: Face, u: [f32; 2], y: [f32; 2], d: f32, half: f32, inks: [Ink; 2]) {
    slab(s, inks[0], f, u, y, [d, d + half]);
    slab(s, inks[1], f, u, y, [d - half, d]);
}

/// Casements of three panes one over the other, `deep` metres behind the front.
pub fn casement(s: &mut Scene, f: Face, g: &Gap, deep: f32, leaves: usize, inks: [Ink; 2]) {
    let ([a, b], [low, high], d) = ([g.u - g.half, g.u + g.half], [g.foot, g.spring], -deep);
    slab(
        s,
        GLASS,
        f,
        [a + 0.03, b - 0.03],
        [low + 0.03, high - 0.03],
        [d - 0.006, d + 0.006],
    );
    for u in [[a, a + 0.07], [b - 0.07, b]] {
        member(s, f, u, [low, high], d, 0.035, inks);
    }
    for y in [[low, low + 0.07], [high - 0.07, high]] {
        member(s, f, [a + 0.07, b - 0.07], y, d, 0.035, inks);
    }
    if leaves > 1 {
        member(s, f, [g.u - 0.05, g.u + 0.05], [low + 0.07, high - 0.07], d, 0.04, inks);
    }
    for t in [1.0, 2.0] {
        let y = low + (high - low) * t / 3.0;
        member(s, f, [a + 0.07, b - 0.07], [y - 0.014, y + 0.014], d, 0.022, inks);
    }
}

fn transom(s: &mut Scene, f: Face, g: &Gap, deep: f32, inks: [Ink; 2]) {
    let ([a, b], [low, high], d) = ([g.u - g.half, g.u + g.half], [g.foot, g.spring], -deep);
    slab(
        s,
        GLASS,
        f,
        [a + 0.02, b - 0.02],
        [low + 0.02, high - 0.02],
        [d - 0.006, d + 0.006],
    );
    for y in [[low, low + 0.04], [high - 0.04, high]] {
        member(s, f, [a, b], y, d, 0.035, inks);
    }
    for i in 0..4 {
        let u = a + 0.02 + (b - a - 0.04) * i as f32 / 3.0;
        member(s, f, [u - 0.02, u + 0.02], [low + 0.04, high - 0.04], d, 0.03, inks);
    }
}

/// Laths that cross in tall diamonds, in a frame.
pub fn lattice(s: &mut Scene, f: Face, g: &Gap, deep: f32, paint: Ink) {
    let ([a, b], [low, high]) = ([g.u - g.half, g.u + g.half], [g.foot, g.spring]);
    for (u, y) in [
        ([a, a + 0.06], [low, high]),
        ([b - 0.06, b], [low, high]),
        ([a + 0.06, b - 0.06], [low, low + 0.06]),
        ([a + 0.06, b - 0.06], [high - 0.06, high]),
    ] {
        slab(s, paint, f, u, y, [-deep - 0.04, -deep + 0.04]);
    }
    const STEEP: f32 = 1.7;
    let (wide, tall) = (b - a, high - low);
    let every = 0.23;
    for way in [-1.0, 1.0] {
        for i in 0..((wide + tall / STEEP) / every) as i32 {
            // A line that comes in from beyond one side: kept to what is in the frame.
            let start = -tall / STEEP + every * (i as f32 + 0.5);
            let (p, q) = (start.max(0.0), (start + tall / STEEP).min(wide));
            if q - p < 0.05 {
                continue;
            }
            let place = |x: f32| [if way > 0.0 { a + x } else { b - x }, low + (x - start) * STEEP];
            let d = if way > 0.0 {
                [-deep - 0.012, -deep]
            } else {
                [-deep, -deep + 0.012]
            };
            bar(s, paint, f, place(p), place(q), 0.022, d);
        }
    }
}

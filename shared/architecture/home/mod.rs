//! A house told by its measurements: its masses and their roofs, what is in each wall, its porches, chimneys and yard. Each house
//! on a street is a table of these in its own parcel, and all are built, drawn and tested in the same way.
//!
//! A house has a frame of its own: `u` to the right along its front as seen from the street, and `v` in from the front.
//! Heights are above its main floor. The trees and the lot alone are in the block coordinates of the map.

use std::{borrow::Cow, f32::consts::PI};

use glam::{IVec2, Vec2, Vec3, vec2, vec3};

use super::{
    campus::{self, Block, Look},
    graves,
    house::*,
    kit::{Model, wound},
    outdoors::{self, up},
    parcel::*,
    runs::{darker, spans},
    shapes::{
        Ink::{self, C, M},
        *,
    },
    yard,
};
use crate::{
    city::{Mat, Scene},
    map,
};

mod envelope;

pub use envelope::{Envelope, Section};

pub struct Home {
    /// The place on the map of `u` 0 and `v` 0, and the angle of the front, as in `Site::new`.
    pub at: [f32; 3],
    /// The main floor above the lab's floor.
    pub floor: f32,
    pub coat: Coat,
    pub parts: &'static [Part],
    /// Bays and turrets with more than four sides.
    pub turrets: &'static [Turret],
    /// Masses with slanted sides and a flat roof, where a street cuts a corner off: outline, height and colour.
    pub wedges: &'static [Wedge],
    pub walls: &'static [(On, &'static [Hole])],
    pub porches: &'static [Porch],
    pub stacks: &'static [Stack],
    /// Blocks beside steps, plinths and the like: plan, foot, top and colour.
    pub lumps: &'static [([f32; 4], f32, f32, Ink)],
    /// Urns: place, foot and height.
    pub urns: &'static [([f32; 2], f32, f32)],
    /// Gables with timbers over plaster.
    pub timber: &'static [Timber],
    pub skins: &'static [Skin],
    pub awnings: &'static [Awning],
    pub signs: &'static [Plate],
    /// Machines on the roofs: where, and the height of the roof there.
    pub units: &'static [([f32; 2], f32)],
    /// Storey footprints used to cut openings in exterior walls.
    pub envelope: Option<&'static Envelope>,
    pub yard: Yard,
}

pub type Wedge = (&'static [[f32; 2]], f32, Ink);

/// A facing of another colour on a wall, such as a front of brick: from and to along the wall and in height, and how far it
/// stands out. The openings stay free.
#[derive(Clone, Copy)]
pub struct Skin(pub On, pub [f32; 2], pub [f32; 2], pub f32, pub Ink);

/// Cloth on a frame over a shop window: from and to along the wall, its highest line, how far it comes down and out, and how deep
/// the edge hangs.
#[derive(Clone, Copy)]
pub struct Awning {
    pub on: On,
    pub span: [f32; 2],
    pub top: f32,
    pub down: f32,
    pub out: f32,
    pub edge: f32,
    pub ink: Ink,
}

/// Words on a wall or a roof edge: their middle, the size of a dot of the letters, and the board behind them.
#[derive(Clone, Copy)]
pub struct Plate {
    pub on: On,
    pub at: [f32; 2],
    pub text: &'static str,
    pub dot: f32,
    pub mat: Mat,
    pub board: Plank,
}

/// What words stand on. Half its width, its height and its colour, and for an arch that of its rim.
#[derive(Clone, Copy)]
pub enum Plank {
    None,
    Flat(f32, f32, Ink),
    Arch(f32, f32, Ink, Ink),
}
impl Plate {
    /// Leave a margin inside the board, even for long shop names.
    fn pixel(&self) -> f32 {
        let (width, height) = match self.board {
            Plank::None => return self.dot,
            Plank::Flat(half, high, _) => (1.9 * half, 0.9 * high),
            Plank::Arch(half, high, _, _) => (1.5 * half, 0.5 * high),
        };
        let count = self.text.chars().count().max(1);
        self.dot.min(width / (count * 6 - 1) as f32).min(height / 7.0)
    }
}

#[derive(Clone, Copy)]
pub struct Timber {
    pub on: On,
    pub middle: f32,
    pub half: f32,
    pub y: [f32; 2],
    pub inks: [Ink; 2],
}

#[derive(Clone, Copy)]
pub struct Coat {
    pub wall: Ink,
    /// How far apart the boards are. None for brick and stucco.
    pub boards: Option<f32>,
    pub base: Ink,
    pub trim: Ink,
    pub shutter: Ink,
    pub roof: Ink,
    pub door: Ink,
}

/// Where a wall is, and which way it looks.
#[derive(Clone, Copy, PartialEq)]
pub enum On {
    Front(f32),
    Back(f32),
    Left(f32),
    Right(f32),
}

/// A mass on a rectangle `[u0, v0, u1, v1]`. A later one takes the place of an earlier one where their walls lie on one line.
#[derive(Clone, Copy)]
pub struct Part {
    pub plan: [f32; 4],
    /// Where its walls start, for what stands on a roof or a porch. None from the ground.
    pub from: Option<f32>,
    pub eaves: f32,
    /// How far the roof goes past the walls.
    pub over: f32,
    pub roof: Crown,
    pub wall: Option<Ink>,
    pub brackets: bool,

    wall_end: Option<f32>,
}

/// The shape of a roof, and its highest point.
#[derive(Clone, Copy)]
pub enum Crown {
    /// The roof of another part covers it.
    Bare,
    Hip(f32),
    /// Slopes up to a flat top on `[u0, v0, u1, v1]`.
    Deck([f32; 4], f32),
    /// Its ridge runs in from the street.
    Deep(f32),
    /// Its ridge runs along the front.
    Wide(f32),
    /// As `Deep`, but bowed.
    Bow(f32),
    /// One slope, up toward that side.
    Shed(On, f32),
    /// Flat, behind a wall that goes up so far over it.
    Flat(f32),
}

#[derive(Clone, Copy)]
pub struct Turret {
    pub middle: [f32; 2],
    pub r: f32,
    pub sides: usize,
    pub from: Option<f32>,
    pub eaves: f32,
    /// The point of its roof. No higher than the eaves for a flat one.
    pub peak: f32,
    /// Sills and heads of the windows in the sides that are free, by the number of the side: 0 looks to the front, and
    /// they go round by the right.
    pub windows: &'static [(usize, [f32; 2])],
}

/// Openings of one kind in one wall, at places in the frame of the house: `u` in a front or back, `v` in a side.
#[derive(Clone, Copy)]
pub struct Hole {
    pub at: &'static [f32],
    pub half: f32,
    pub y: [f32; 2],
    pub kind: Kind,
    pub head: Head,
    pub shutters: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Two sashes, with so many panes across and up in each.
    Sash([usize; 2]),
    /// One sheet of glass in a frame, with so many panes across and up.
    Fixed([usize; 2]),
    /// A window or door under a half round of glass. Its height is that of the spring of the arch.
    Arched(usize),
    /// A door of panels, and one with glass in its upper half.
    Door,
    Glazed,
    /// A front door between lights, under a row of panes.
    Entrance,
    Garage,
    /// A pair of glass doors in metal frames, as in a shop.
    Shop,
    /// Slats, in a gable.
    Louvre,
    /// An opening with nothing in it, to what is built by hand beside the house, and a door there with its name.
    Open,
    Inner(&'static str),
}

/// What is over an opening.
#[derive(Clone, Copy, PartialEq)]
pub enum Head {
    Plain,
    Cornice,
    /// A flared flat arch of stone with a key.
    Keyed,
    Pediment,
    /// A low arch that stands out over it.
    Hood,
}

pub const fn hole(kind: Kind, at: &'static [f32], half: f32, y: [f32; 2]) -> Hole {
    Hole {
        at,
        half,
        y,
        kind,
        head: Head::Plain,
        shutters: false,
    }
}
pub const fn sash(at: &'static [f32], half: f32, y: [f32; 2]) -> Hole {
    hole(Kind::Sash([1, 1]), at, half, y)
}
impl Hole {
    pub const fn panes(mut self, panes: [usize; 2]) -> Hole {
        self.kind = Kind::Sash(panes);
        self
    }
    pub const fn head(mut self, head: Head) -> Hole {
        self.head = head;
        self
    }
    pub const fn shutters(mut self) -> Hole {
        self.shutters = true;
        self
    }
}

#[derive(Clone, Copy)]
pub enum Post {
    Doric(f32),
    Corinthian(f32),
    /// As `Corinthian`, on a pedestal so high.
    Raised(f32, f32),
    Square(f32),
    /// Thin and turned, on a square foot.
    Turned(f32),
    /// A square pier of the wall's brick, as high as the beam.
    Brick(f32),
    /// A short square post on a pier of brick so high.
    Pier(f32, f32),
}

/// An open porch, or a balcony where `from` is well over the ground.
#[derive(Clone, Copy)]
pub struct Porch {
    pub deck: [f32; 4],
    /// Its floor, and the underside of the beam that its posts carry.
    pub y: [f32; 2],
    /// How high the beam is.
    pub beam: f32,
    pub over: f32,
    pub roof: Crown,
    pub post: Post,
    pub posts: &'static [[f32; 2]],
    pub rails: &'static [&'static [[f32; 2]]],
    /// Railings on its roof.
    pub crest: &'static [&'static [[f32; 2]]],
    /// Flights down to the ground: the middle of the head of each, the way down, how wide it is and what of.
    pub steps: &'static [([f32; 2], On, f32, Mat)],
    /// Ramps up to its floor: foot, head and width.
    pub ramps: &'static [([f32; 2], [f32; 2], f32)],
    pub floor: Mat,
}

#[derive(Clone, Copy)]
pub struct Stack {
    pub at: [f32; 2],
    pub half: [f32; 2],
    pub top: f32,
    pub ink: Ink,
}

/// What is round the house, in its own frame but for the trees and the lot.
pub struct Yard {
    /// Where the lawns are. The whole lot if there are none.
    pub lawns: &'static [&'static [[f32; 2]]],
    pub beds: &'static [&'static [[f32; 2]]],
    pub paved: &'static [(Mat, &'static [[f32; 2]])],
    pub paths: &'static [(Mat, &'static [[f32; 2]], f32)],
    /// Place, radius, height and leaf.
    pub shrubs: &'static [([f32; 2], f32, f32, Mat)],
    /// Clipped hedges: line, width and height.
    pub hedges: &'static [(&'static [[f32; 2]], f32, f32)],
    pub fences: &'static [(&'static [[f32; 2]], f32, Fence)],
    /// Low walls: line, thickness, height over the ground and look.
    pub walls: &'static [(&'static [[f32; 2]], f32, f32, Mat)],
    pub coolers: &'static [[f32; 2]],
    /// Lamps of a car park: place and height.
    pub lamps: &'static [([f32; 2], f32)],
    /// Place on the map, radius of the crown and height.
    pub trees: &'static [[f32; 4]],
    /// The lot on the map, where the map's own trees are left out.
    pub lot: &'static [[f32; 2]],
}

#[derive(Clone, Copy)]
pub enum Fence {
    Iron,
    Picket,
    Boards,
    Mesh,
}

impl Home {
    /// A house with nothing yet, to fill in the rest from.
    pub const EMPTY: Home = Home {
        at: [0.0; 3],
        floor: 0.0,
        coat: Coat {
            wall: M(Mat::Trim),
            boards: None,
            base: M(Mat::RedBrick),
            trim: M(Mat::Trim),
            shutter: M(Mat::Charcoal),
            roof: M(Mat::Slate),
            door: M(Mat::Charcoal),
        },
        parts: &[],
        turrets: &[],
        wedges: &[],
        walls: &[],
        porches: &[],
        stacks: &[],
        lumps: &[],
        urns: &[],
        timber: &[],
        skins: &[],
        awnings: &[],
        signs: &[],
        units: &[],
        envelope: None,
        yard: Yard::EMPTY,
    };
}
impl Yard {
    pub const EMPTY: Yard = Yard {
        lawns: &[],
        beds: &[],
        paved: &[],
        paths: &[],
        shrubs: &[],
        hedges: &[],
        fences: &[],
        walls: &[],
        coolers: &[],
        lamps: &[],
        trees: &[],
        lot: &[],
    };
}
impl Part {
    pub const fn new(plan: [f32; 4], eaves: f32, over: f32, roof: Crown) -> Part {
        Part {
            plan,
            from: None,
            eaves,
            over,
            roof,
            wall: None,
            brackets: false,
            wall_end: None,
        }
    }
    pub const fn on(mut self, from: f32) -> Part {
        self.from = Some(from);
        self
    }
    pub const fn ink(mut self, wall: Ink) -> Part {
        self.wall = Some(wall);
        self
    }
    /// Stop a projecting gable at the facade. Its roof continues across the main roof.
    pub const fn walls_to(mut self, v: f32) -> Part {
        self.wall_end = Some(v);
        self
    }
    fn wall_plan(&self) -> [f32; 4] {
        let [a, b, c, d] = self.plan;
        [a, b, c, self.wall_end.unwrap_or(d)]
    }
    pub const fn brackets(mut self) -> Part {
        self.brackets = true;
        self
    }
}
impl Porch {
    pub const EMPTY: Porch = Porch {
        deck: [0.0; 4],
        y: [0.0, 2.8],
        beam: 0.35,
        over: 0.3,
        roof: Crown::Flat(0.0),
        post: Post::Square(0.12),
        posts: &[],
        rails: &[],
        crest: &[],
        steps: &[],
        ramps: &[],
        floor: Mat::PaintGrey,
    };
}

/// How far a facing stands out: next to the round figure, where no frame, sill or moulding of an opening ends.
fn clear(out: f32) -> f32 {
    const FREE: [(f32, f32); 10] = [
        (0.02, 0.0236),
        (0.03, 0.0365),
        (0.04, 0.0415),
        (0.05, 0.0475),
        (0.055, 0.0565),
        (0.06, 0.0715),
        (0.07, 0.0765),
        (0.075, 0.0785),
        (0.08, 0.0825),
        (0.09, 0.0925),
    ];
    FREE.iter()
        .find(|f| (f.0 - out).abs() < 0.001)
        .map_or(out + 0.0025, |f| f.1)
}

/// The ground under a set of places: the lowest and the highest.
fn ground(points: &[Vec2]) -> [f32; 2] {
    points
        .iter()
        .map(|&p| map::ground(p))
        .fold([f32::MAX, f32::MIN], |[low, high], y| [low.min(y), high.max(y)])
}

impl Home {
    pub fn site(&self) -> Site {
        let [x, z, angle] = self.at;
        Site::new(x, z, angle)
    }
    fn paint(&self) -> Paint {
        Paint {
            trim: self.coat.trim,
            shade: darker(self.coat.trim),
            shutter: self.coat.shutter,
        }
    }
    pub(in crate::city) fn face(&self, on: On) -> (Face, f32) {
        let site = self.site();
        match on {
            On::Front(v) => (site.facing(v), 1.0),
            On::Back(v) => (site.behind(v), -1.0),
            On::Right(u) => (site.right(u), 1.0),
            On::Left(u) => (site.left(u), -1.0),
        }
    }
    fn wedge(&self, w: &Wedge) -> Vec<[f32; 2]> {
        self.points(w.0).into_iter().map(Into::into).collect()
    }
    /// A line in the frame of the house, on the map.
    fn points(&self, line: &[[f32; 2]]) -> Vec<Vec2> {
        let site = self.site();
        line.iter().map(|&[u, v]| site.at(u, v)).collect()
    }
    /// The bushes that make up the hedges: place, half the width and height.
    fn hedges(&self) -> Vec<(Vec2, f32, f32)> {
        self.yard
            .hedges
            .iter()
            .flat_map(|&(line, wide, high)| {
                outdoors::pieces(&self.points(line), wide * 0.8)
                    .into_iter()
                    .map(move |(a, b)| ((a + b) / 2.0, wide * 0.6, high))
            })
            .collect()
    }
    fn foot(&self, plan: &[[f32; 2]]) -> f32 {
        let corners: Vec<Vec2> = plan.iter().map(|&p| p.into()).collect();
        ground(&corners)[0] - 0.4
    }
    fn round(&self, t: &Turret, more: f32) -> Vec<[f32; 2]> {
        let turn = PI / t.sides as f32;
        let site = self.site();
        (0..t.sides)
            .map(|i| {
                let a = turn * (2 * i + 1) as f32;
                site.at(
                    t.middle[0] + a.sin() * (t.r + more),
                    t.middle[1] - a.cos() * (t.r + more),
                )
                .to_array()
            })
            .collect()
    }

    /// Those that are solid, as no room of theirs is known.
    fn masses(&self) -> Vec<Block> {
        self.blocks_of(|p| !self.is_hollow(p), |t| !self.is_bay(t))
    }
    fn blocks_of(&self, which: impl Fn(&Part) -> bool, round: impl Fn(&Turret) -> bool) -> Vec<Block> {
        let site = self.site();
        // A band that goes round the top of walls with rooms stands a little out of their plane.
        let round_it = |p: &Part| {
            let proud = p.from.is_some_and(|from| {
                self.parts.iter().any(|q| {
                    self.is_hollow(q) && q.eaves > from + 0.01 && (0..4).any(|k| (p.plan[k] - q.plan[k]).abs() < 0.005)
                })
            });

            let [a, b, c, d] = p.wall_plan();
            if proud {
                [a - 0.012, b - 0.012, c + 0.012, d + 0.012]
            } else {
                p.wall_plan()
            }
        };
        let masses = self
            .parts
            .iter()
            .filter(|p| which(p))
            .map(|p| (site.plan(round_it(p)), p.from, p.eaves, p.wall))
            .chain(
                self.turrets
                    .iter()
                    .filter(|t| round(t))
                    .map(|t| (self.round(t, 0.0), t.from, t.eaves, None)),
            )
            .chain(self.wedges.iter().map(|w| (self.wedge(w), None, w.1, Some(w.2))));
        let mut all = Vec::new();
        for (plan, from, eaves, wall) in masses {
            let wall = wall.unwrap_or(self.coat.wall);
            let block = |foot: f32, top: f32, wall: Ink| Block {
                plan: Cow::Owned(plan.clone()),
                foot,
                top,
                wall,
                look: Look::Blank,
            };
            let top = self.floor + eaves;
            match from {
                Some(from) => all.push(block(self.floor + from, top, wall)),
                None => {
                    let (foot, sill) = (self.foot(&plan), self.floor - 0.22);
                    if foot < sill - 0.1 {
                        all.push(block(foot - 0.0163, sill, self.coat.base));
                    }
                    all.push(block(sill.max(foot), top, wall));
                }
            }
        }
        all
    }

    fn standing(&self) -> impl Iterator<Item = &Porch> {
        self.porches.iter()
    }

    /// A porch whose floor one can step on from the ground or by its steps.
    fn is_low(porch: &Porch) -> bool {
        porch.y[0] < 1.5
    }

    pub fn model(&self) -> Model {
        let mut m = Model::default();
        let site = self.site();
        for sign in self.signs {
            let (f, flip) = self.face(sign.on);

            // Painted letters must sit in front of the finish on this wall.
            let [u, y] = sign.at;
            let depth = match sign.board {
                Plank::None => self
                    .skins
                    .iter()
                    .filter_map(|&Skin(on, [a, b], [low, high], out, _)| {
                        (envelope::same(on, sign.on) && (a..=b).contains(&u) && (low..=high).contains(&y))
                            .then(|| clear(out) + 0.01)
                    })
                    .fold(0.06, f32::max),
                _ => 0.16,
            };
            let p = f.p(u * flip, 0.0, depth);
            m.sign(
                sign.text,
                sign.mat,
                vec2(p.x, p.z),
                self.floor + sign.at[1],
                vec2(f.out.x, f.out.z),
                sign.pixel(),
            );
        }
        for porch in self.standing() {
            // A little under the wall of the house, so that there is no gap at the door.
            let [a, b, c, d] = porch.deck;
            let (plan, y) = (
                site.plan([a - 0.005, b - 0.005, c + 0.005, d + 0.005]),
                self.floor + porch.y[0],
            );
            m.floor(plan.clone(), y, 0.12, porch.floor, Mat::Trim);
            for step in porch.steps {
                let (foot, head, low) = self.flight(porch, step);
                outdoors::steps(&mut m, foot, head, step.2, [low, y], step.3);
            }
            for &(foot, head, wide) in porch.ramps {
                let [foot, head] = [foot, head].map(|p| site.at(p[0], p[1]));
                let low = map::ground(foot);
                m.ramp(foot, head, wide, low, y, 0.3, Mat::Concrete, Mat::Concrete);
                let side = (head - foot).normalize().perp() * (wide / 2.0 - 0.05);
                [side, -side]
                    .into_iter()
                    .for_each(|by| outdoors::handrail(&mut m, foot + by, head + by, [low, y], Mat::Trim));
            }
        }
        m
    }

    /// The steps of a porch: where they start and end, and how high they start. They are as long as the ground at their foot asks for.
    fn flight(&self, porch: &Porch, &([u, v], way, wide, _): &([f32; 2], On, f32, Mat)) -> (Vec2, Vec2, f32) {
        let (site, y) = (self.site(), self.floor + porch.y[0]);
        let out = match way {
            On::Front(_) => vec2(0.0, -1.0),
            On::Back(_) => vec2(0.0, 1.0),
            On::Left(_) => vec2(-1.0, 0.0),
            On::Right(_) => vec2(1.0, 0.0),
        };
        let place = |long: f32, by: f32| {
            let p = vec2(u, v) + out * long + out.perp() * by;
            site.at(p.x, p.y)
        };
        // From the lowest ground along the foot, if that falls to a side.
        let low = |long: f32| {
            [-0.48, 0.0, 0.48]
                .map(|k| map::ground(place(long, wide * k)))
                .into_iter()
                .fold(f32::MAX, f32::min)
        };
        let long = (0..6).fold(1.0_f32, |long, _| ((y - low(long)) * 1.75).max(0.3));
        (place(long, 0.0), place(0.0, 0.0), low(long))
    }

    /// What is under a porch: its foot, down into the ground.
    fn under(&self, porch: &Porch) -> Option<[f32; 2]> {
        let low = self.foot(&self.site().plan(porch.deck));
        let high = self.floor + porch.y[0] - 0.12;
        (Self::is_low(porch) && high > low + 0.1).then_some([low, high])
    }

    /// Where the ground lies over the lowest floor or a porch, it is dug away there.
    pub fn cellars(&self) -> Vec<(Vec<[f32; 2]>, f32)> {
        let site = self.site();
        let over = |[a, b, c, d]: [f32; 4], y: f32| {
            (0..=6).any(|i| {
                (0..=6).any(|j| {
                    map::ground(site.at(a + (c - a) * i as f32 / 6.0, b + (d - b) * j as f32 / 6.0)) > y - 0.03
                })
            })
        };
        let rooms = self.envelope.into_iter().flat_map(|i| {
            self.parts
                .iter()
                .filter(|p| self.is_hollow(p))
                .map(move |p| (p.plan, self.floor + i.storeys[0][0]))
        });
        let porches = self
            .porches
            .iter()
            .filter(|p| Self::is_low(p))
            .map(|p| (p.deck, self.floor + p.y[0]));
        rooms
            .chain(porches)
            .filter(|&(plan, y)| over(plan, y))
            .map(|(plan, y)| (wound(site.plan(plan)), y))
            .collect()
    }

    pub fn tops(&self) -> Vec<(Vec<[f32; 2]>, f32)> {
        let site = self.site();
        let high = |roof: Crown, eaves: f32| match roof {
            Crown::Hip(y) | Crown::Deck(_, y) | Crown::Deep(y) | Crown::Bow(y) | Crown::Wide(y) | Crown::Shed(_, y) => {
                y
            }
            Crown::Flat(up) => eaves + up,
            Crown::Bare => eaves,
        };
        self.parts
            .iter()
            .map(|p| (site.plan(p.plan), self.floor + high(p.roof, p.eaves)))
            .chain(
                self.turrets
                    .iter()
                    .map(|t| (self.round(t, 0.0), self.floor + t.peak.max(t.eaves))),
            )
            .chain(self.wedges.iter().map(|w| (self.wedge(w), self.floor + w.1)))
            .chain(
                self.porches
                    .iter()
                    .map(|p| (site.plan(p.deck), self.floor + high(p.roof, p.y[1] + p.beam))),
            )
            .collect()
    }

    pub(in crate::city) fn ground(&self, s: &mut Scene, tile: IVec2) {
        let (site, yard) = (self.site(), &self.yard);
        if yard.lawns.is_empty() && !yard.lot.is_empty() {
            s.lay(tile, Mat::Lawn, yard.lot, 1);
        }
        yard.lawns
            .iter()
            .for_each(|plan| s.lay(tile, Mat::Lawn, &site.outline(plan), 1));
        yard.beds
            .iter()
            .for_each(|plan| s.lay(tile, Mat::Mulch, &site.outline(plan), 2));
        yard.paved
            .iter()
            .for_each(|(mat, plan)| s.lay(tile, *mat, &site.outline(plan), 3));
        yard.paths
            .iter()
            .for_each(|&(mat, line, wide)| s.lay_path(tile, mat, &self.points(line), wide, 4));
    }

    /// The sheets of a roof over `[u0, v0, u1, v1]`, with heights above the lab's floor.
    fn slopes(&self, [u0, v0, u1, v1]: [f32; 4], eaves: f32, over: f32, roof: Crown) -> Vec<Vec<[f32; 3]>> {
        let e = [u0 - over, v0 - over, u1 + over, v1 + over];
        let low = self.floor + eaves;
        let ring = |[a, b, c, d]: [f32; 4], y: f32| [[a, y, b], [c, y, b], [c, y, d], [a, y, d]];
        let around = |top: [f32; 4], high: f32| {
            let (a, b) = (ring(e, low), ring(top, high));
            let mut all: Vec<Vec<[f32; 3]>> = (0..4)
                .map(|i| {
                    let j = (i + 1) % 4;
                    vec![a[i], a[j], b[j], b[i]]
                })
                .collect();
            if top[2] - top[0] > 0.1 && top[3] - top[1] > 0.1 {
                all.push(b.to_vec());
            }
            all
        };
        match roof {
            Crown::Bare => Vec::new(),
            Crown::Flat(_) => vec![ring(e, low + 0.02).to_vec()],
            Crown::Hip(y) => {
                let by = ((e[2] - e[0]).min(e[3] - e[1])) / 2.0 - 0.01;
                around([e[0] + by, e[1] + by, e[2] - by, e[3] - by], self.floor + y)
            }
            Crown::Deck(top, y) => around(top, self.floor + y),
            Crown::Deep(y) => {
                let (m, y) = ((u0 + u1) / 2.0, self.floor + y);
                [e[0], e[2]]
                    .map(|u| vec![[u, low, e[1]], [u, low, e[3]], [m, y, e[3]], [m, y, e[1]]])
                    .into()
            }
            Crown::Bow(y) => {
                let bow = self.bow(plan_of(e), eaves, y);
                bow.windows(2)
                    .map(|w| {
                        vec![
                            [w[0][0], w[0][1], e[1]],
                            [w[1][0], w[1][1], e[1]],
                            [w[1][0], w[1][1], e[3]],
                            [w[0][0], w[0][1], e[3]],
                        ]
                    })
                    .collect()
            }
            Crown::Wide(y) => {
                let (m, y) = ((v0 + v1) / 2.0, self.floor + y);
                [e[1], e[3]]
                    .map(|v| vec![[e[0], low, v], [e[2], low, v], [e[2], y, m], [e[0], y, m]])
                    .into()
            }
            Crown::Shed(side, y) => {
                let y = self.floor + y;
                let r = ring(e, low);
                let up = match side {
                    On::Front(_) => [0, 1],
                    On::Right(_) => [1, 2],
                    On::Back(_) => [2, 3],
                    On::Left(_) => [3, 0],
                };
                vec![
                    (0..4)
                        .map(|i| if up.contains(&i) { [r[i][0], y, r[i][2]] } else { r[i] })
                        .collect(),
                ]
            }
        }
    }

    /// The line of a bowed roof from side to side: `u` and the height above the lab's floor.
    fn bow(&self, [u0, u1]: [f32; 2], eaves: f32, high: f32) -> Vec<[f32; 2]> {
        (0..=12)
            .map(|i| {
                let t = i as f32 / 6.0 - 1.0;
                [
                    (u0 + u1) / 2.0 + (u1 - u0) / 2.0 * t,
                    self.floor + eaves + (high - eaves) * (1.0 - t * t),
                ]
            })
            .collect()
    }

    /// A roof with its edge: a board all round, and a ceiling under what goes past the walls.
    fn draw_roof(&self, s: &mut Scene, roof_idx: usize, plan: [f32; 4], eaves: f32, over: f32, roof: Crown, wall: Ink) {
        let (site, trim, low) = (self.site(), self.coat.trim, self.floor + eaves);
        let [u0, v0, u1, v1] = plan;
        let [a, b, c, d] = [u0 - over, v0 - over, u1 + over, v1 + over];
        for (idx, sheet) in self.slopes(plan, eaves, over, roof).into_iter().enumerate() {
            let shift = ((roof_idx * 5 + idx) % 19) as f32 * 0.0003;
            let shifted: Vec<[f32; 3]> = sheet.into_iter().map(|[u, y, v]| [u, y + shift, v]).collect();
            site.slope(s, [self.coat.roof, trim], &shifted);
        }
        // A narrow fascia can hang down 17 cm. Carrying that whole drop back to
        // the wall as a soffit took away headroom on rising ground at 1047 Magnolia.
        // The roof sheet is 5 cm thick and the wall trim ends 6 cm below the eave.
        // Lap the trim by 4 mm, keeping the measured roof and the soffit closed.
        let gable = matches!(roof, Crown::Deep(_) | Crown::Wide(_) | Crown::Bow(_));
        let soffit = matches!(roof, Crown::Shed(..)) || gable && over > 0.04;
        let bottom = low - if soffit { 0.064 } else { 0.17 };
        let edge = |s: &mut Scene, r: [f32; 4], idx: usize| {
            let dz = ((roof_idx * 4 + idx) % 17) as f32 * 0.0004;
            site.cuboid(
                s,
                trim,
                [r[0] - 0.005, r[2] + 0.005],
                [bottom - dz, low - 0.004 - dz],
                [r[1] - 0.005, r[3] + 0.005],
            )
        };
        let gz = (roof_idx % 13) as f32 * 0.0004;
        let depth = if gable { over.max(0.04) } else { 0.04 };
        let (front, back) = ([a, b, c, b + depth], [a, d - depth, c, d]);
        let (left, right) = ([a, b + 0.04, a + depth, d - 0.04], [c - depth, b + 0.04, c, d - 0.04]);
        match roof {
            Crown::Bare => {}
            Crown::Bow(high) => {
                [left, right].into_iter().enumerate().for_each(|(i, r)| edge(s, r, i));
                for (on, way) in [(On::Front(v0), 1.0), (On::Back(v1), -1.0)] {
                    let f = self.face(on).0;
                    let mut line: Vec<[f32; 2]> = self
                        .bow([u0, u1], eaves, high)
                        .into_iter()
                        .map(|[u, y]| [u * way, y - 0.02])
                        .collect();
                    if way < 0.0 {
                        line.reverse();
                    }
                    let mut field = line.clone();
                    field.extend([[line[12][0], low - 0.12 - gz], [line[0][0], low - 0.12 - gz]]);
                    prism(s, wall, f, &field, [-0.08 - gz, -gz]);
                    line.windows(2)
                        .for_each(|w| bar(s, trim, f, w[0], w[1], 0.2, [-0.01, over]));
                    slab(
                        s,
                        trim,
                        f,
                        [line[0][0], line[12][0]],
                        [low - 0.17, low - 0.004],
                        [-0.01, over],
                    );
                }
            }
            Crown::Deep(high) | Crown::Wide(high) => {
                let deep = matches!(roof, Crown::Deep(_));
                let high = self.floor + high;
                (if deep { [left, right] } else { [front, back] })
                    .into_iter()
                    .enumerate()
                    .for_each(|(i, r)| edge(s, r, i));
                // The wall in the ends, and the boards along their slopes.
                let (m, half) = if deep {
                    ((u0 + u1) / 2.0, (c - a) / 2.0)
                } else {
                    ((v0 + v1) / 2.0, (d - b) / 2.0)
                };
                let rise = (high - low) / half;
                for on in if deep {
                    [On::Front(v0), On::Back(v1)]
                } else {
                    [On::Left(u0), On::Right(u1)]
                } {
                    let (f, flip) = self.face(on);
                    let inner = half - over;
                    let (shoulder, m) = (low + rise * over - 0.06, m * flip);
                    prism(
                        s,
                        wall,
                        f,
                        &[
                            [m - inner, low - 0.12 - gz],
                            [m + inner, low - 0.12 - gz],
                            [m + inner, shoulder],
                            [m, high - 0.06],
                            [m - inner, shoulder],
                        ],
                        [-0.08 - gz, -gz],
                    );
                    if let Some(every) = self.coat.boards {
                        let count = ((high - low - 0.3) / every) as usize;
                        for i in 0..count {
                            let y = low + every * i as f32;
                            let wide = ((high - 0.12 - y) / rise).min(inner);
                            slab(s, darker(wall), f, [m - wide, m + wide], [y, y + 0.014], [-0.01, 0.006]);
                        }
                    }
                    for way in [-1.0, 1.0] {
                        let line = [[m + way * half, low - 0.08], [m, high - 0.08]];
                        let line = if way > 0.0 { [line[1], line[0]] } else { line };
                        bar(s, trim, f, line[0], line[1], 0.16, [over - 0.04, over.max(0.012)]);
                    }
                }
            }

            Crown::Shed(side, high) => {
                // One level board below the roof, then the high wall and the two
                // sloping cheeks. Take their heights at the wall, not at the overhang.
                edge(s, [a, b, c, d], 0);
                let top = |u, v| {
                    let t = match side {
                        On::Front(_) => (d - v) / (d - b),
                        On::Back(_) => (v - b) / (d - b),
                        On::Left(_) => (c - u) / (c - a),
                        On::Right(_) => (u - a) / (c - a),
                    };
                    site.p3(u, low + t * (high - eaves), v)
                };
                let corners = [top(u0, v0), top(u1, v0), top(u1, v1), top(u0, v1)];
                let foot = |p: Vec3| p.with_y(low - 0.004);
                let base = corners.map(foot);
                let centre = site.p3((u0 + u1) / 2.0, low, (v0 + v1) / 2.0);
                for i in 0..4 {
                    let (p, q) = (corners[i], corners[(i + 1) % 4]);
                    let middle = (p + q) / 2.0;
                    sheet3(
                        s,
                        wall,
                        &[foot(p), foot(q), q, p],
                        middle + (middle - centre).with_y(0.0),
                    );
                }
                sheet3(s, wall, &corners, centre + Vec3::Y * 900.0);
                sheet3(s, wall, &base, centre - Vec3::Y * 900.0);
            }
            _ => {
                [front, back, left, right]
                    .into_iter()
                    .enumerate()
                    .for_each(|(i, r)| edge(s, r, i));
                if over > 0.06 {
                    site.level(s, trim, &[[a, b], [c, b], [c, d], [a, d]], low - 0.0537, false);
                }
                if let Crown::Flat(up) = roof
                    && up > 0.05
                {
                    for (i, r) in [
                        [u0, v0, u1, v0 + 0.25],
                        [u0, v1 - 0.25, u1, v1],
                        [u0, v0 + 0.25, u0 + 0.25, v1 - 0.25],
                        [u1 - 0.25, v0 + 0.25, u1, v1 - 0.25],
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let dz = ((roof_idx * 4 + i) % 13) as f32 * 0.0003;
                        site.cuboid(s, wall, [r[0], r[2]], [low - dz, low + up - dz], [r[1], r[3]]);
                        site.cuboid(
                            s,
                            trim,
                            [r[0] - 0.05, r[2] + 0.05],
                            [low + up - 0.001 - dz, low + up + 0.08 - dz],
                            [r[1] - 0.05, r[3] + 0.05],
                        );
                    }
                }
            }
        }
    }

    /// The plan of a roof that goes only as far as the walls beside it, where a part with rooms goes on over `eaves`: its overhang would hang into them.
    /// `least` is along how many tenths of a side.
    fn up_to_walls(&self, plan: [f32; 4], over: f32, eaves: f32, least: usize) -> [f32; 4] {
        let mut deck = plan;
        for k in 0..4 {
            let (from, to, out) = (plan[1 - k % 2], plan[3 - k % 2], if k < 2 { -0.15 } else { 0.15 });
            let inside = |i: i32| {
                let along = from + (to - from) * (i as f32 + 0.5) / 10.0;
                let [u, v] = if k % 2 == 0 {
                    [plan[k] + out, along]
                } else {
                    [along, plan[k] + out]
                };
                self.parts.iter().any(|p| {
                    p.eaves > eaves
                        && self.is_hollow(p)
                        && p.plan[0] < u
                        && u < p.plan[2]
                        && p.plan[1] < v
                        && v < p.plan[3]
                })
            };
            if (0..10).filter(|&i| inside(i)).count() >= least {
                deck[k] -= out.signum() * over;
            }
        }
        deck
    }

    fn draw_part(&self, s: &mut Scene, part_idx: usize, p: &Part, rooms: Option<&envelope::Walls>) {
        let wall = p.wall.unwrap_or(self.coat.wall);
        self.draw_roof(
            s,
            part_idx,
            self.up_to_walls(p.plan, p.over, p.eaves + 0.6, 1),
            p.eaves,
            p.over,
            p.roof,
            wall,
        );

        let [u0, v0, u1, v1] = p.wall_plan();
        let low = match p.from {
            Some(from) => self.floor + from,
            None => self.floor - 0.2,
        };
        let high = self.floor + p.eaves - 0.2;
        for (wall_idx, (on, a, b)) in [
            (On::Front(v0), u0, u1),
            (On::Back(v1), u0, u1),
            (On::Left(u0), v0, v1),
            (On::Right(u1), v0, v1),
        ]
        .into_iter()
        .enumerate()
        {
            let (f, flip) = self.face(on);
            let ends = if flip > 0.0 { [a, b] } else { [-b, -a] };
            let wz = ((part_idx * 5 + wall_idx) % 17) as f32 * 0.0003;
            if let Some(every) = self.coat.boards {
                for i in 1..((high - low) / every) as usize {
                    // Not at the round heights of other edges.
                    let y = low + every * i as f32 + 0.0037 + wz;
                    let stops = rooms.map_or(Vec::new(), |w| self.stops(w, on, y));
                    for [a, b] in spans(ends, stops.into_iter()) {
                        slab(s, darker(wall), f, [a, b], [y, y + 0.014], [-0.01, 0.006]);
                    }
                }
                // Round the corner, over the end of the one on the next wall.
                for (end_idx, ([a, b], end)) in [
                    ([ends[0] - 0.02, ends[0] + 0.12], ends[0]),
                    ([ends[1] - 0.12, ends[1] + 0.02], ends[1]),
                ]
                .into_iter()
                .enumerate()
                {
                    // A corner inside another part, as that of a bay, only shows over that part.
                    let along = end * flip;
                    let [u, v] = match on {
                        On::Front(v) | On::Back(v) => [along, v],
                        On::Left(u) | On::Right(u) => [u, along],
                    };
                    let holds = |q: &&Part| {
                        q.from.is_none()
                            && q.plan[0] + 0.02 < u
                            && u < q.plan[2] - 0.02
                            && q.plan[1] + 0.02 < v
                            && v < q.plan[3] - 0.02
                    };
                    let from = self
                        .parts
                        .iter()
                        .filter(holds)
                        .map(|q| self.floor + q.eaves)
                        .fold(low, f32::max);
                    if from < high - 0.1 {
                        let cz = wz + (end_idx as f32) * 0.00015;
                        slab(s, self.coat.trim, f, [a, b], [from + cz, high + cz], [-0.01, 0.0257]);
                    }
                }
            }
            if !matches!(p.roof, Crown::Bare) {
                // The board under the eaves.
                slab(
                    s,
                    self.coat.trim,
                    f,
                    [ends[0] - 0.03, ends[1] + 0.03],
                    [high - 0.06 + wz, high + 0.14 + wz],
                    [-0.01, 0.034],
                );
                if p.brackets && p.over > 0.2 {
                    let count = ((ends[1] - ends[0]) / 0.75).round().max(1.0) as usize;
                    for i in 0..=count {
                        let u = (ends[0] + (ends[1] - ends[0]) * i as f32 / count as f32)
                            .clamp(ends[0] + 0.06, ends[1] - 0.06);
                        slab(
                            s,
                            self.coat.trim,
                            f,
                            [u - 0.05, u + 0.05],
                            [high - 0.1, high + 0.138 + wz],
                            [-0.002, p.over * 0.75],
                        );
                    }
                }
            }
        }
    }

    /// What of a flat piece of a round roof is not in the rooms of a part that goes on higher: it is cut at the wall that is nearest to the middle.
    fn outdoors(&self, t: &Turret, mut piece: Vec<Vec3>) -> Vec<Vec3> {
        let site = self.site();
        for p in self
            .parts
            .iter()
            .filter(|p| self.is_hollow(p) && p.eaves > t.eaves + 0.3)
        {
            let [a, b, c, d] = p.plan;
            let sides = [
                (a - t.middle[0], 0, -1.0),
                (b - t.middle[1], 1, -1.0),
                (t.middle[0] - c, 0, 1.0),
                (t.middle[1] - d, 1, 1.0),
            ];
            let (_, axis, way) = sides.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let line = if way < 0.0 { p.plan[axis] } else { p.plan[axis + 2] };
            // How far a point is outside that wall.
            let out = |q: Vec3| {
                let d = vec2(q.x, q.z) - site.0.origin;
                (d.dot(if axis == 0 { site.0.u } else { site.0.v }) - line) * way
            };
            let mut kept = Vec::new();
            for i in 0..piece.len() {
                let (q, r) = (piece[i], piece[(i + 1) % piece.len()]);
                let (x, y) = (out(q), out(r));
                if x >= 0.0 {
                    kept.push(q);
                }
                if (x >= 0.0) != (y >= 0.0) && piece.len() > 1 {
                    let p = if x >= 0.0 {
                        q.lerp(r, x / (x - y))
                    } else {
                        r.lerp(q, y / (y - x))
                    };
                    kept.push(p);
                }
            }
            piece = kept;
        }
        piece
    }

    fn draw_turret(&self, s: &mut Scene, t: &Turret) {
        let (site, trim) = (self.site(), self.coat.trim);
        let low = self.floor + t.eaves;
        // A rounded porch base has a lip at floor level, below the full roof above it.
        let lip = if t.eaves <= 0.0 && t.peak <= t.eaves { 0.04 } else { 0.3 };
        let (edge, wall) = (self.round(t, lip), self.round(t, 0.0));
        let [u, v] = t.middle;
        let peak = site.p3(u, self.floor + t.peak.max(t.eaves + 0.06), v);
        // Clip every wedge and pool nearby vertices so shared radial edges get bit-for-bit
        // identical endpoints and stay open, while exposed outer and wall-cut edges close cleanly.
        let mut verts: Vec<Vec3> = Vec::new();
        let mut intern = |p: Vec3| -> usize {
            if let Some(idx) = verts
                .iter()
                .position(|&q| vec2(p.x - q.x, p.z - q.z).length() < 1.5e-3 && (p.y - q.y).abs() < 1.5e-3)
            {
                idx
            } else {
                verts.push(p);
                verts.len() - 1
            }
        };
        let wedges: Vec<Vec<usize>> = (0..t.sides)
            .map(|i| {
                let j = (i + 1) % t.sides;
                let [a, b] = [edge[i], edge[j]].map(|p| vec3(p[0], low, p[1]));
                let raw_roof = self.outdoors(t, vec![a, b, peak]);
                let mut poly: Vec<usize> = Vec::with_capacity(raw_roof.len());
                for p in raw_roof {
                    let idx = intern(p);
                    if poly.last().copied() != Some(idx) {
                        poly.push(idx);
                    }
                }
                while poly.len() > 1 && poly.first() == poly.last() {
                    poly.pop();
                }
                if poly.len() > 2 { poly } else { Vec::new() }
            })
            .collect();
        for (i, poly) in wedges.iter().enumerate() {
            let j = (i + 1) % t.sides;
            if poly.len() > 2 {
                let roof: Vec<Vec3> = poly.iter().map(|&idx| verts[idx]).collect();
                let under: Vec<Vec3> = roof.iter().map(|&p| p.with_y(low - 0.05)).collect();
                sheet3(s, self.coat.roof, &roof, peak + Vec3::Y * 900.0);
                sheet3(s, trim, &under, peak - Vec3::Y * 900.0);
                let center = roof.iter().copied().sum::<Vec3>() / roof.len() as f32;
                for k in 0..poly.len() {
                    let n = (k + 1) % poly.len();
                    let (u0, u1) = (poly[k], poly[n]);
                    let shared = wedges.iter().enumerate().any(|(wi, other)| {
                        wi != i
                            && (0..other.len()).any(|m| {
                                let m2 = (m + 1) % other.len();
                                (other[m] == u1 && other[m2] == u0) || (other[m] == u0 && other[m2] == u1)
                            })
                    });
                    if shared {
                        continue;
                    }
                    let (p0, p1) = (roof[k], roof[n]);
                    let mid = (p0 + p1) * 0.5;
                    let e = (p1 - p0).with_y(0.0);
                    let mut normal = Vec3::new(e.z, 0.0, -e.x).normalize_or_zero();
                    if normal.dot((mid - center).with_y(0.0)) < 0.0 {
                        normal = -normal;
                    }
                    let side_ink = if (p0.y - low).abs() < 1e-3 && (p1.y - low).abs() < 1e-3 {
                        trim
                    } else {
                        self.coat.roof
                    };
                    quad(s, side_ink, [under[k], under[n], p1, p0], normal);
                }
            }
            let (c, d) = (Vec2::from(edge[i]), Vec2::from(edge[j]));
            let out = {
                let m = (c + d) / 2.0 - site.at(u, v);
                m.normalize()
            };
            let f = Face::new(up_to((c + d) / 2.0), vec3(out.x, 0.0, out.y));
            let half = c.distance(d) / 2.0;
            if self.outdoors(t, vec![f.p(0.0, low, 0.0)]).len() == 1 {
                let dz = if i + 1 == t.sides && i % 2 == 0 {
                    0.0008
                } else {
                    (i % 2) as f32 * 0.0004
                };
                slab(s, trim, f, [-half, half], [low - 0.17, low - 0.004], [-0.04 - dz, -dz]);
            }
            for (_, y) in t.windows.iter().filter(|w| w.0 == j) {
                let (c, d) = (Vec2::from(wall[i]), Vec2::from(wall[j]));
                let f = Face::new(up_to((c + d) / 2.0), vec3(out.x, 0.0, out.y));
                let half = (c.distance(d) / 2.0 - 0.2).min(0.5);
                window(
                    s,
                    &self.paint(),
                    f,
                    [0.0, half],
                    y.map(|y| self.floor + y),
                    Sash {
                        panes: [1, 1],
                        shutters: false,
                        cornice: false,
                    },
                );
            }
        }
    }

    /// `open` is for one that goes through to a room.
    fn draw_hole(&self, s: &mut Scene, f: Face, u: f32, o: &Hole, open: bool) {
        let (paint, trim) = (self.paint(), self.coat.trim);
        let [low, high] = o.y.map(|y| self.floor + y);
        let (half, door) = (o.half, [self.coat.door, darker(self.coat.door)]);
        // The half round of glass over an arched one.
        let arch = |s: &mut Scene| {
            let ring = |r: f32| circle(u, high, r, 0.0, PI, 16);
            band(s, trim, f, &ring(half - 0.02), &ring(half + 0.18), [-0.01, 0.07]);
            prism(s, M(Mat::Glass), f, &ring(half), [-0.01, 0.02]);
            for i in 1..4 {
                let a = PI * i as f32 / 4.0;
                bar(
                    s,
                    trim,
                    f,
                    [u, high],
                    [u + a.cos() * (half - 0.02), high + a.sin() * (half - 0.02)],
                    0.03,
                    [0.0, 0.035],
                );
            }
            if o.head == Head::Keyed {
                slab(
                    s,
                    trim,
                    f,
                    [u - 0.09, u + 0.09],
                    [high + half - 0.02, high + half + 0.3],
                    [-0.01, 0.11],
                );
            }
        };
        let frame = |s: &mut Scene| {
            slab(
                s,
                trim,
                f,
                [u - half - 0.12, u + half + 0.12],
                [low, high + 0.13],
                [-0.01, 0.05],
            )
        };
        if open {
            self.draw_open(s, f, u, o);
        }
        match o.kind {
            Kind::Arched(_) if open => arch(s),
            Kind::Open | Kind::Inner(_) => {}
            _ if open => {}
            Kind::Sash(panes) => window(
                s,
                &paint,
                f,
                [u, half],
                [low, high],
                Sash {
                    panes,
                    shutters: o.shutters,
                    cornice: o.head == Head::Cornice,
                },
            ),
            Kind::Fixed([across, rows]) => {
                frame(s);
                slab(
                    s,
                    trim,
                    f,
                    [u - half - 0.15, u + half + 0.15],
                    [low - 0.07, low + 0.002],
                    [-0.012, 0.09],
                );
                panel(s, M(Mat::Glass), f, [u - half, u + half], [low + 0.05, high], 0.056);
                bars(s, trim, f, [u - half, u + half], [low + 0.05, high], [across, rows]);
            }
            Kind::Arched(across) => {
                slab(
                    s,
                    trim,
                    f,
                    [u - half - 0.12, u + half + 0.12],
                    [low, high],
                    [-0.01, 0.05],
                );
                slab(
                    s,
                    trim,
                    f,
                    [u - half - 0.16, u + half + 0.16],
                    [low - 0.08, low + 0.002],
                    [-0.012, 0.1],
                );
                arch(s);
                panel(
                    s,
                    M(Mat::Glass),
                    f,
                    [u - half + 0.05, u + half - 0.05],
                    [low + 0.05, high - 0.06],
                    0.056,
                );
                bars(
                    s,
                    trim,
                    f,
                    [u - half + 0.05, u + half - 0.05],
                    [low + 0.05, high - 0.06],
                    [across, 2],
                );
            }
            Kind::Entrance => entrance(s, &paint, f, u, [low, high], door),
            Kind::Door => {
                frame(s);
                leaf(s, f, [u, half], [low, high], door);
            }
            Kind::Glazed => {
                frame(s);
                slab(s, door[0], f, [u - half, u + half], [low + 0.02, high], [0.048, 0.062]);
                panel(
                    s,
                    M(Mat::Glass),
                    f,
                    [u - half + 0.12, u + half - 0.12],
                    [low + (high - low) * 0.42, high - 0.14],
                    0.07,
                );
                slab(
                    s,
                    door[1],
                    f,
                    [u - half + 0.14, u + half - 0.14],
                    [low + 0.2, low + (high - low) * 0.36],
                    [0.06, 0.07],
                );
                slab(
                    s,
                    M(Mat::Metal),
                    f,
                    [u + half - 0.1, u + half - 0.05],
                    [low + 0.95, low + 1.05],
                    [0.06, 0.1],
                );
            }
            Kind::Garage => {
                frame(s);
                slab(s, door[0], f, [u - half, u + half], [low, high], [0.048, 0.062]);
                for i in 1..4 {
                    let y = low + (high - low) * i as f32 / 4.0;
                    slab(
                        s,
                        door[1],
                        f,
                        [u - half, u + half],
                        [y - 0.012, y + 0.012],
                        [0.049, 0.066],
                    );
                }
            }
            Kind::Shop => {
                frame(s);
                for [a, b] in [[u - half, u - 0.01], [u + 0.01, u + half]] {
                    slab(s, door[0], f, [a, b], [low + 0.01, high], [0.048, 0.062]);
                    panel(
                        s,
                        M(Mat::Glass),
                        f,
                        [a + 0.07, b - 0.07],
                        [low + 0.2, high - 0.08],
                        0.07,
                    );
                }
                for way in [-1.0, 1.0] {
                    let at = u + way * 0.09;
                    slab(
                        s,
                        M(Mat::Metal),
                        f,
                        [at - 0.015, at + 0.015],
                        [low + 0.85, low + 1.25],
                        [0.068, 0.11],
                    );
                }
            }
            Kind::Louvre => {
                frame(s);
                slab(
                    s,
                    C(0x3a3d3c),
                    f,
                    [u - half, u + half],
                    [low + 0.05, high],
                    [0.0, 0.054],
                );
                for i in 0..((high - low - 0.1) / 0.09) as usize {
                    let y = low + 0.08 + 0.09 * i as f32;
                    slab(s, trim, f, [u - half, u + half], [y, y + 0.045], [0.048, 0.066]);
                }
            }
        }
        let wide = half + 0.12;
        match o.head {
            Head::Keyed if !matches!(o.kind, Kind::Arched(_)) => {
                prism(
                    s,
                    trim,
                    f,
                    &[
                        [u - wide, high + 0.1],
                        [u + wide, high + 0.1],
                        [u + wide + 0.16, high + 0.45],
                        [u - wide - 0.16, high + 0.45],
                    ],
                    [-0.01, 0.062],
                );
                prism(
                    s,
                    trim,
                    f,
                    &[
                        [u - 0.08, high + 0.08],
                        [u + 0.08, high + 0.08],
                        [u + 0.13, high + 0.52],
                        [u - 0.13, high + 0.52],
                    ],
                    [-0.01, 0.095],
                );
            }
            Head::Pediment => {
                let y = high + 0.14;
                prism(
                    s,
                    trim,
                    f,
                    &[
                        [u - wide - 0.14, y],
                        [u + wide + 0.14, y],
                        [u + wide + 0.14, y + 0.07],
                        [u, y + 0.07 + wide * 0.45],
                        [u - wide - 0.14, y + 0.07],
                    ],
                    [-0.01, 0.13],
                );
            }
            Head::Hood => {
                let arc = |r: f32| -> Vec<[f32; 2]> {
                    (0..=10)
                        .map(|i| {
                            let t = i as f32 / 5.0 - 1.0;
                            [u + (wide + 0.1) * t, high + 0.2 + r + 0.3 * (1.0 - t * t)]
                        })
                        .collect()
                };
                band(s, trim, f, &arc(0.0), &arc(0.14), [-0.01, 0.24]);
                slab(
                    s,
                    trim,
                    f,
                    [u - wide - 0.1, u + wide + 0.1],
                    [high + 0.13, high + 0.21],
                    [-0.01, 0.2],
                );
            }
            Head::Cornice if (open || !matches!(o.kind, Kind::Sash(_))) && !matches!(o.kind, Kind::Arched(_)) => slab(
                s,
                trim,
                f,
                [u - wide - 0.06, u + wide + 0.06],
                [high + 0.13, high + 0.2],
                [-0.01, 0.11],
            ),
            _ => {}
        }
        if o.shutters && (open || !matches!(o.kind, Kind::Sash(_))) {
            for way in [-1.0, 1.0] {
                let at = u + way * (wide + half * 0.5);
                slab(
                    s,
                    self.coat.shutter,
                    f,
                    [at - half * 0.48, at + half * 0.48],
                    [low, high + 0.05],
                    [-0.01, 0.055],
                );
            }
        }
    }
    /// Its eaves end at a house with rooms and do not hang into them.
    fn porch_roof_plan(&self, porch: &Porch) -> [f32; 4] {
        let flat = matches!(porch.roof, Crown::Flat(up) if up == 0.0) || matches!(porch.roof, Crown::Shed(..));
        if flat {
            self.up_to_walls(porch.deck, porch.over, f32::MIN, 5)
        } else {
            porch.deck
        }
    }

    fn draw_porch(&self, s: &mut Scene, porch: &Porch) {
        let (site, paint, trim) = (self.site(), self.paint(), self.coat.trim);
        let [floor, beam] = porch.y.map(|y| self.floor + y);
        let [u0, v0, u1, v1] = porch.deck;
        if let Some(y) = self.under(porch) {
            site.cuboid(s, self.coat.base, [u0 + 0.03, u1 - 0.03], y, [v0 + 0.03, v1 - 0.03]);
        }
        for &[u, v] in porch.posts {
            let y = [floor, beam + 0.01];
            match porch.post {
                Post::Doric(r) => doric(s, &paint, &site, [u, v], y, r),
                Post::Corinthian(r) => corinthian(s, &paint, &site, [u, v], y, r),
                Post::Raised(r, high) => {
                    let half = r * 1.4;
                    site.cuboid(
                        s,
                        trim,
                        [u - half, u + half],
                        [floor - 0.002, floor + high + 0.002],
                        [v - half, v + half],
                    );
                    for (low, tall) in [(-0.001, 0.141), (high - 0.1, 0.101)] {
                        site.cuboid(
                            s,
                            trim,
                            [u - half - 0.05, u + half + 0.05],
                            [floor + low, floor + low + tall],
                            [v - half - 0.05, v + half + 0.05],
                        );
                    }
                    corinthian(s, &paint, &site, [u, v], [floor + high, beam + 0.01], r);
                }
                Post::Brick(half) => {
                    site.cuboid(s, self.coat.wall, [u - half, u + half], y, [v - half, v + half]);
                    site.cuboid(
                        s,
                        darker(self.coat.wall),
                        [u - half - 0.03, u + half + 0.03],
                        [beam - 0.22, beam - 0.1],
                        [v - half - 0.03, v + half + 0.03],
                    );
                }
                Post::Square(half) => pillar(s, &paint, &site, [u, v], y, half),
                Post::Turned(r) => {
                    let p = site.at(u, v);
                    let tall = beam - floor;
                    site.cuboid(s, trim, [u - r, u + r], [floor, floor + 0.852], [v - r, v + r]);
                    site.cuboid(s, trim, [u - r, u + r], [beam - 0.452, beam], [v - r, v + r]);
                    let line: Vec<(f32, f32)> = [
                        (0.0, 0.95),
                        (0.04, 0.6),
                        (0.1, 0.95),
                        (0.16, 0.7),
                        (0.8, 0.55),
                        (0.9, 0.9),
                        (0.95, 0.6),
                        (1.0, 0.95),
                    ]
                    .iter()
                    .map(|&(t, k)| (floor + 0.85 + (tall - 1.3) * t, r * k))
                    .collect();
                    lathe(s, trim, [p.x, p.y], &line, 10, 0.0);
                }
                Post::Pier(half, high) => {
                    let more = half + 0.05;
                    site.cuboid(
                        s,
                        self.coat.base,
                        [u - more, u + more],
                        [floor, floor + high],
                        [v - more, v + more],
                    );
                    site.cuboid(
                        s,
                        trim,
                        [u - more - 0.049, u + more + 0.049],
                        [floor + high - 0.002, floor + high + 0.082],
                        [v - more - 0.049, v + more + 0.049],
                    );
                    pillar(
                        s,
                        &paint,
                        &site,
                        [u, v],
                        [floor + high + 0.08, beam + 0.01],
                        half * 0.72,
                    );
                }
            }
        }
        porch
            .rails
            .iter()
            .for_each(|line| balusters(s, trim, &site, line, floor));
        if matches!(porch.roof, Crown::Bare) {
            return;
        }
        let top = beam + porch.beam;
        // The beam on the posts, all round, and the ceiling within it.
        let b = 0.24;
        // It is a little behind the wall in a gable over it.
        const IN: f32 = 0.004;
        let porch_idx =
            self.parts.len() + 1 + (((porch.deck[0].to_bits() ^ porch.deck[1].to_bits().rotate_left(7)) as usize) % 11);
        for (i, r) in [
            [u0 + IN, v0 + IN, u1 - IN, v0 + b],
            [u0 + IN, v1 - b, u1 - IN, v1 - IN],
            [u0 + IN, v0 + b, u0 + b, v1 - b],
            [u1 - b, v0 + b, u1 - IN, v1 - b],
        ]
        .into_iter()
        .enumerate()
        {
            let dz = ((porch_idx * 4 + i) % 13) as f32 * 0.0003;
            site.cuboid(s, trim, [r[0], r[2]], [beam - dz, top - 0.052 - dz], [r[1], r[3]]);
        }
        site.level(
            s,
            trim,
            &[[u0 + b, v0 + b], [u1 - b, v0 + b], [u1 - b, v1 - b], [u0 + b, v1 - b]],
            beam + 0.12,
            false,
        );
        // Its eaves end at a house with rooms, and do not hang into them.

        let deck = self.porch_roof_plan(porch);
        self.draw_roof(
            s,
            porch_idx,
            deck,
            porch.y[1] + porch.beam,
            porch.over,
            porch.roof,
            self.coat.wall,
        );
        porch
            .crest
            .iter()
            .for_each(|line| balusters(s, trim, &site, line, top + 0.03));
    }

    pub(in crate::city) fn draw(&self, s: &mut Scene, model: &Model) {
        let site = self.site();
        // The public house is closed, including parts hollowed for a separate interior.
        // As in Home::solids, exclude elevated parts and keep porches walkable.
        s.gameplay.solids.extend(
            self.parts
                .iter()
                .filter(|p| p.from.is_none())
                .map(|p| site.plan(p.plan)),
        );
        s.gameplay.solids.extend(
            self.turrets
                .iter()
                .filter(|t| t.from.is_none())
                .map(|t| self.round(t, 0.1)),
        );
        s.gameplay.solids.extend(self.wedges.iter().map(|w| self.wedge(w)));
        campus::draw_walls(s, &self.masses());
        let rooms = self.outer_walls();
        if let Some(rooms) = &rooms {
            self.draw_envelope(s, rooms);
        }
        self.parts
            .iter()
            .enumerate()
            .for_each(|(i, p)| self.draw_part(s, i, p, rooms.as_ref().filter(|_| self.is_hollow(p))));
        self.turrets.iter().for_each(|t| self.draw_turret(s, t));
        for w in self.wedges {
            let (plan, y) = (self.wedge(w), self.floor + w.1 + 0.01);
            let plan = super::kit::wound(plan);
            ink(s, self.coat.roof, |batch| {
                batch.walls(&plan, y - 0.05, y);
                batch.sheet(&plan, y, true);
                batch.sheet(&plan, y - 0.05, false);
            });
        }
        for (on, holes) in self.walls {
            let (f, flip) = self.face(*on);
            holes.iter().for_each(|o| {
                o.at.iter().for_each(|&u| {
                    self.draw_hole(s, f, u * flip, o, rooms.as_ref().is_some_and(|r| r.opens(*on, u, o)))
                })
            });
        }
        self.porches.iter().for_each(|p| self.draw_porch(s, p));
        for k in self.stacks {
            let from = self
                .parts
                .iter()
                .filter(|p| {
                    p.plan[0] - 0.6 < k.at[0]
                        && k.at[0] < p.plan[2] + 0.6
                        && p.plan[1] - 0.6 < k.at[1]
                        && k.at[1] < p.plan[3] + 0.6
                })
                .map(|p| p.eaves)
                .fold(0.0, f32::max);
            site.chimney(s, k.ink, k.at, k.half, [self.floor + from - 0.37, self.floor + k.top]);
        }
        for t in self.timber {
            let (f, flip) = self.face(t.on);
            let (m, [low, high], [field, wood]) = (t.middle * flip, t.y.map(|y| self.floor + y), t.inks);
            let top = |u: f32| low + (high - low) * (1.0 - (u - m).abs() / t.half);
            prism(
                s,
                field,
                f,
                &[[m - t.half, low], [m + t.half, low], [m, high]],
                [-0.01, 0.025],
            );
            slab(
                s,
                wood,
                f,
                [m - t.half, m + t.half],
                [low - 0.1, low + 0.1],
                [-0.01, 0.06],
            );
            let count = (t.half * 2.0 / 0.95).round().max(2.0) as usize;
            for i in 1..count {
                let u = m - t.half + t.half * 2.0 * i as f32 / count as f32;
                slab(
                    s,
                    wood,
                    f,
                    [u - 0.06, u + 0.06],
                    [low + 0.1, top(u) - 0.05],
                    [-0.01, 0.055],
                );
            }
            for way in [-1.0, 1.0] {
                let (a, b) = (
                    [m + way * t.half * 0.62, low + 0.1],
                    [m + way * t.half * 0.12, low + (high - low) * 0.62],
                );
                bar(s, wood, f, a, b, 0.11, [-0.01, 0.05]);
            }
        }
        for (i, &Skin(on, [a, b], y, out, ink)) in self.skins.iter().enumerate() {
            let (f, flip) = self.face(on);
            // A little off the round figures, on which frames, sills and mouldings end.
            let end = 0.0037 + 0.0019 * (i % 3 + if out > 0.045 { 3 } else { 0 }) as f32;
            let ([a, b], y, out) = (
                [a + end, b - end],
                [y[0] + end - 0.0016, y[1] - end + 0.0014],
                clear(out),
            );
            let turned = |a: f32, b: f32| if flip > 0.0 { [a, b] } else { [-b, -a] };
            // The openings in it: from and to along the wall, and in height.
            let holes: Vec<([f32; 2], [f32; 2])> = self
                .walls
                .iter()
                .filter(|(w, _)| envelope::same(*w, on))
                .flat_map(|(_, list)| list.iter())
                .flat_map(|o| {
                    let top = o.y[1] + if matches!(o.kind, Kind::Arched(_)) { o.half } else { 0.0 };
                    o.at.iter().map(move |&at| {
                        (
                            turned(at - o.half - 0.0062, at + o.half + 0.0062),
                            [o.y[0] - 0.0062, top + 0.0062],
                        )
                    })
                })
                .collect();
            let mut lines: Vec<f32> = holes
                .iter()
                .flat_map(|h| h.1)
                .filter(|q| y[0] < *q && *q < y[1])
                .chain(y)
                .collect();
            lines.sort_by(f32::total_cmp);
            for w in lines.windows(2).filter(|w| w[1] - w[0] > 0.004) {
                let m = (w[0] + w[1]) / 2.0;
                for span in spans(
                    turned(a, b),
                    holes.iter().filter(|h| h.1[0] < m && m < h.1[1]).map(|h| h.0),
                ) {
                    slab(
                        s,
                        ink,
                        f,
                        span,
                        [self.floor + w[0], self.floor + w[1]],
                        [-0.0016 * (1 + i % 37) as f32, out],
                    );
                }
            }
        }
        for a in self.awnings {
            let (f, flip) = self.face(a.on);
            let [mut u0, mut u1] = if flip > 0.0 { a.span } else { [-a.span[1], -a.span[0]] };
            let next = |u: f32| {
                self.awnings.iter().any(|b| {
                    !std::ptr::eq(a, b)
                        && envelope::same(a.on, b.on)
                        && a.top == b.top
                        && b.span.iter().any(|q| (q * flip - u).abs() < 0.01)
                })
            };
            if next(u0) {
                u0 += 0.001;
            }
            if next(u1) {
                u1 -= 0.001;
            }
            let (top, low) = (self.floor + a.top, self.floor + a.top - a.down);
            let foot = low - a.edge;
            if u1 - u0 > 1e-4 && a.out > 0.025 {
                let back = 0.02;
                let (p_tb0, p_tb1) = (f.p(u0, top, back), f.p(u1, top, back));
                let (p_ef0, p_ef1) = (f.p(u0, low, a.out), f.p(u1, low, a.out));
                let (p_ff0, p_ff1) = (f.p(u0, foot, a.out), f.p(u1, foot, a.out));
                let (p_fb0, p_fb1) = (f.p(u0, foot, back), f.p(u1, foot, back));
                let slope_n = ((p_tb1 - p_tb0).cross(p_ef0 - p_tb0)).normalize_or(Vec3::Y);
                let slope_n = if slope_n.y < 0.0 { -slope_n } else { slope_n };
                quad(s, a.ink, [p_tb0, p_tb1, p_ef1, p_ef0], slope_n);
                quad(s, a.ink, [p_ef0, p_ef1, p_ff1, p_ff0], f.out);
                quad(s, a.ink, [p_ff0, p_ff1, p_fb1, p_fb0], Vec3::NEG_Y);
                quad(s, a.ink, [p_fb0, p_fb1, p_tb1, p_tb0], -f.out);
                quad(s, a.ink, [p_tb0, p_ef0, p_ff0, p_fb0], -f.right);
                quad(s, a.ink, [p_tb1, p_fb1, p_ff1, p_ef1], f.right);
            }
        }
        for sign in self.signs {
            let (f, flip) = self.face(sign.on);
            let (u, y) = (sign.at[0] * flip, self.floor + sign.at[1]);
            match sign.board {
                Plank::None => {}
                Plank::Flat(half, high, ink) => slab(
                    s,
                    ink,
                    f,
                    [u - half, u + half],
                    [y - high / 2.0, y + high / 2.0],
                    [-0.01, 0.1],
                ),
                Plank::Arch(half, high, ink, rim) => {
                    let arc = |more: f32| -> Vec<[f32; 2]> {
                        (0..=24)
                            .map(|i| {
                                let a = PI * (1.0 - i as f32 / 24.0);
                                [u + a.cos() * (half + more), y - high * 0.42 + a.sin() * (high + more)]
                            })
                            .collect()
                    };
                    prism(s, ink, f, &arc(0.0), [-0.12, 0.1]);
                    band(s, rim, f, &arc(-0.02), &arc(0.24), [-0.14, 0.14]);
                    // Its back.
                    let f = Face::new(f.p(0.0, 0.0, 0.0), -f.out);
                    prism(
                        s,
                        ink,
                        f,
                        &arc(0.0).into_iter().rev().map(|[u, y]| [-u, y]).collect::<Vec<_>>(),
                        [0.0, 0.13],
                    );
                }
            }
        }
        for &([u, v], y) in self.units {
            yard::cooler(s, site.at(u, v), self.floor + y, site.0.u);
        }
        for (i, &(r, low, high, ink)) in self.lumps.iter().enumerate() {
            // Each a little larger than the one before, so that no two faces lie in one plane.
            let e = 0.0021 * (1 + i % 7) as f32;
            site.cuboid(
                s,
                ink,
                [r[0] - e, r[2] + e],
                [self.floor + low - e, self.floor + high + e],
                [r[1] - e, r[3] + e],
            );
        }
        for &([u, v], y, tall) in self.urns {
            urn(s, self.coat.trim, site.p3(u, self.floor + y, v), tall);
        }
        let yard = &self.yard;
        yard.shrubs
            .iter()
            .for_each(|&(p, r, high, leaf)| graves::bush(s, site.at(p[0], p[1]), [r, high / 1.9], leaf));
        for (p, half, high) in self.hedges() {
            graves::bush(s, p, [half, high / 1.9], Mat::DarkLeaf);
        }
        yard.coolers
            .iter()
            .map(|&[u, v]| site.at(u, v))
            .for_each(|p| yard::cooler(s, p, map::ground(p), site.0.u));
        for &([u, v], tall) in yard.lamps {
            let p = site.at(u, v);
            let foot = map::ground(p);
            drum(
                s,
                M(Mat::Concrete),
                p.to_array(),
                (foot - 0.2, 0.25),
                (foot + 0.6, 0.25),
                10,
                0.0,
            );
            drum(
                s,
                M(Mat::Charcoal),
                p.to_array(),
                (foot + 0.598, 0.09),
                (foot + tall, 0.06),
                8,
                0.0,
            );
            for side in [-1.0, 1.0] {
                let head = up(p, 0.0).with_y(foot + tall) + up_to(site.0.u) * side * 0.5;
                block(s, M(Mat::Charcoal), head, up_to(site.0.u), vec3(0.8, 0.12, 0.35));
                block(
                    s,
                    M(Mat::LampWarm),
                    head - Vec3::Y * 0.07,
                    up_to(site.0.u),
                    vec3(0.5, 0.03, 0.24),
                );
            }
        }
        for &(line, high, kind) in yard.fences {
            let (picket, mat) = match kind {
                Fence::Iron => ((0.13, 0.018), Mat::Charcoal),
                Fence::Picket => ((0.15, 0.075), Mat::Trim),
                Fence::Boards => ((0.15, 0.14), Mat::Pine),
                Fence::Mesh => ((0.11, 0.008), Mat::Metal),
            };
            outdoors::fence(s, &self.points(line), high, picket, mat);
        }
        for &(line, thick, tall, mat) in yard.walls {
            self.points(line)
                .windows(2)
                .for_each(|w| graves::level_wall(s, [M(mat), M(mat)], w[0], w[1], thick, tall));
        }
        model.draw(s);
    }
}

fn up_to(p: Vec2) -> Vec3 {
    up(p, 0.0).with_y(0.0)
}

/// The two sides of `[u0, v0, u1, v1]`.
fn plan_of(r: [f32; 4]) -> [f32; 2] {
    [r[0], r[2]]
}

/// Thin bars that part a sheet of glass into panes.
fn bars(s: &mut Scene, trim: Ink, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], [across, rows]: [usize; 2]) {
    for i in 1..across {
        let u = a + (b - a) * i as f32 / across as f32;
        slab(s, trim, f, [u - 0.016, u + 0.016], [low, high], [0.048, 0.068]);
    }
    for i in 1..rows {
        let y = low + (high - low) * i as f32 / rows as f32;
        slab(s, trim, f, [a, b], [y - 0.014, y + 0.014], [0.047, 0.065]);
    }
}

/// The material that comes nearest to a colour, for what is seen from afar.
fn nearest(rgb: u32) -> Mat {
    const ALL: [(u32, Mat); 14] = [
        (0xf0efe9, Mat::Trim),
        (0x8a3b2c, Mat::RedBrick),
        (0xb08d68, Mat::TanBrick),
        (0xe6dcc0, Mat::Cream),
        (0x35383a, Mat::Charcoal),
        (0x8c8b86, Mat::Stone),
        (0x55585a, Mat::Slate),
        (0xb5532f, Mat::Terracotta),
        (0x9ba0a0, Mat::PaintGrey),
        (0x8fa08a, Mat::Sage),
        (0xa9bccb, Mat::PaleBlue),
        (0xe3cf8f, Mat::Butter),
        (0x5c4a3c, Mat::BrownShingle),
        (0x6b2f2c, Mat::Maroon),
    ];
    let part = |c: u32, k: u32| ((c >> k) & 255) as i32;
    ALL.into_iter()
        .min_by_key(|(c, _)| {
            [0, 8, 16]
                .iter()
                .map(|&k| (part(*c, k) - part(rgb, k)).pow(2))
                .sum::<i32>()
        })
        .unwrap()
        .1
}

/// Makes the detail of a parcel out of its `HOME`, at a place inside its building on the map.
#[macro_export]
macro_rules! home_detail {
    ($at:expr) => {
        $crate::home_detail!($at, false);
    };
    // A lot with no building on it takes `true`.
    ($at:expr, $open:expr) => {
        static MODEL: std::sync::LazyLock<$crate::city::world::kit::Model> = std::sync::LazyLock::new(|| HOME.model());
        static DETAIL: Detail = Detail {
            at: $at,
            open_ground: $open,
            cellars: || HOME.cellars(),
            doors: || HOME.doors(),
            tops: || HOME.tops(),
            contents: |s| HOME.draw(s, &MODEL),
            ground: |s, tile| HOME.ground(s, tile),
        };
    };
}

#[test]
fn projecting_gable_keeps_its_roof_but_stops_walls_at_the_facade() {
    let part = Part::new([0., 1., 3., 8.], 4., 0.5, Crown::Deep(6.)).walls_to(4.);
    assert_eq!(part.wall_plan(), [0., 1., 3., 4.]);
    assert_eq!(part.plan[3], 8.);
}
#[test]
fn long_labels_fit_the_board() {
    let sign = Plate {
        on: On::Front(0.),
        at: [0., 0.],
        text: "THE LONGEST LITTLE SHOP",
        dot: 0.1,
        mat: Mat::LitSign,
        board: Plank::Flat(1., 0.2, M(Mat::Concrete)),
    };
    assert!(sign.pixel() * (sign.text.len() * 6 - 1) as f32 <= 1.901);
    assert!(sign.pixel() * 7. <= 0.18);
}

#[test]
fn shed_closes_the_high_wall_without_lowering_the_soffit() {
    let mut s = Scene::default();
    Home::EMPTY.draw_roof(
        &mut s,
        0,
        [0., 0., 4., 6.],
        3.,
        0.5,
        Crown::Shed(On::Back(6.), 4.),
        M(Mat::Concrete),
    );
    let wall = &s.mat(Mat::Concrete).positions;
    assert!(wall.iter().any(|p| p[1] > 3.9));
    assert!(wall.iter().any(|p| p[1] < 3.));
    let trim = &s.mat(Mat::Trim).positions;
    assert!(trim.iter().any(|p| (p[1] - 2.936).abs() < 0.001));
    assert!(trim.iter().all(|p| p[1] > 2.93));
}

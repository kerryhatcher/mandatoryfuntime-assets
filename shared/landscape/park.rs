//! Parks from a list of what is in them: courts, playgrounds, shelters, tables, fences, lamps. Most of the county's parks have the same things in
//! them, so a park is written down as data, as a house is in `home`.
//!
//! Places are on the map. A thing has a turn in degrees: its own `u` is the axis x of the map at 0 and the axis z at 90, and its own `v` is a
//! quarter further. All stands on the ground at its middle.

use glam::{IVec2, Vec2, Vec3};

use super::{
    home::Home,
    kit::{Model, wound},
    outdoors,
    parcels::{
        five_star_stadium::{beam, stands::words},
        st_joseph_church::shapes::{
            Ink::{self, C, M},
            block, drum, sheet3,
        },
    },
    yard,
};
use crate::{
    city::{Mat, Scene},
    map,
};

/// Something flat on the ground: what it is of, its layer there and its outline.
pub struct Area(pub Mat, pub i32, pub &'static [[f32; 2]]);
/// A walk: what it is of, how wide it is, and its middle.
pub struct Walk(pub Mat, pub f32, pub &'static [[f32; 2]]);
/// A line of fence: how high it is, and its colour.
pub struct Net(pub f32, pub Mat, pub &'static [[f32; 2]]);
/// A low wall or a kerb of timber: how thick and how high it is, and what of.
pub struct Low(pub f32, pub f32, pub Mat, pub &'static [[f32; 2]]);
/// Something that stands there: its place, x and z, and its turn.
pub struct Fix(pub Set, pub [f32; 3]);

#[derive(Clone, Copy)]
pub enum Set {
    /// The lines of a court for basketball, so long along `u` and so wide.
    Basket(f32, f32),
    /// A hoop that looks along `u`, at the foot of its pole.
    Hoop,
    /// The lines and the net of a court for tennis. The net stands along `v`.
    Tennis,
    /// The same for pickleball.
    Pickle,
    /// The lines and the bases of a ball field from its plate, with `u` to second base: from base to base, and how long its foul lines are.
    Bases(f32, f32),
    /// Rows of seats, so long along `u`, which look to low `v`.
    Seats(f32, usize),
    /// Swings along `u`: how many bays with two seats each.
    Swings(usize, Ink),
    /// A deck under a roof, with steps from low `u` and a slide to high `u`: the posts, the roof and the slide.
    Tower(Ink, Ink, Ink),
    /// Half a ball of bars, with its radius.
    Dome(f32, Ink),
    /// Bars to hang from, so long along `u`.
    Bars(f32, Ink),
    /// An animal on a spring.
    Rider(Ink),
    /// A roof on posts: how long along `u` and how wide, the height of its eaves and of its ridge.
    Shelter(f32, f32, f32, f32, Ink),
    /// The same with a flat roof, walls at three sides and a bench. It is open to low `v`.
    Dugout(f32, f32, Ink),
    /// A table with a bench at each side, along `u`.
    Table,
    /// A bench along `u` that looks to low `v`.
    Bench,
    Bin,
    Grill,
    /// A mast: its height, and how many lamps it has. They look along `u`.
    Lamp(f32, usize),
    /// A pole with a flag, so high.
    Flag(f32),
    /// A mast of steel lattice with three legs, for aerials.
    Mast(f32),
    /// A board on two posts, to be read from low `v`: how wide and high it is, and what it says.
    Sign(f32, f32, &'static str),
    /// A board for the runs, as `Sign`, high on its posts.
    Score(f32, f32),
    /// A trunk, or some other post: its radius and height.
    Post(f32, f32, Ink),
    /// Something square, such as a cabinet: its size along `u` and `v` and its height.
    Case(f32, f32, f32, Ink),
}

pub struct Park {
    pub name: &'static str,
    pub areas: &'static [Area],
    pub walks: &'static [Walk],
    pub nets: &'static [Net],
    pub lows: &'static [Low],
    /// Kerbs of concrete, by their middle. Anybody steps over them.
    pub kerbs: &'static [&'static [[f32; 2]]],
    pub set: &'static [Fix],
    /// Water that nobody walks into.
    pub pools: &'static [&'static [[f32; 2]]],
    pub homes: &'static [&'static Home],
    /// Where the test starts to walk, the middle of what it walks over and how far it goes.
    pub walk: ([f32; 2], [f32; 2], f32),
}

impl Park {
    pub const EMPTY: Park = Park {
        name: "",
        areas: &[],
        walks: &[],
        nets: &[],
        lows: &[],
        kerbs: &[],
        set: &[],
        pools: &[],
        homes: &[],
        walk: ([0.0; 2], [0.0; 2], 0.0),
    };
}

/// The frame of a thing.
#[derive(Clone, Copy)]
struct Site {
    p: Vec2,
    u: Vec2,
    v: Vec2,
    y: f32,
}

impl Site {
    fn new([x, z, turn]: [f32; 3]) -> Self {
        let (p, u) = (Vec2::new(x, z), Vec2::from_angle(turn.to_radians()));
        Self {
            p,
            u,
            v: u.perp(),
            y: map::ground(p),
        }
    }
    fn at(&self, u: f32, v: f32) -> Vec2 {
        self.p + self.u * u + self.v * v
    }
    fn up(&self, u: f32, v: f32, y: f32) -> Vec3 {
        let p = self.at(u, v);
        Vec3::new(p.x, self.y + y, p.y)
    }
    fn plan(&self, [u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
        wound(
            [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
                .iter()
                .map(|&[u, v]| self.at(u, v).into())
                .collect(),
        )
    }
    fn along(&self) -> Vec3 {
        Vec3::new(self.u.x, 0.0, self.u.y)
    }
    fn across(&self) -> Vec3 {
        Vec3::new(self.v.x, 0.0, self.v.y)
    }
    /// The lowest and the highest ground under a plan.
    fn ground(&self, plan: [f32; 4]) -> [f32; 2] {
        let ys = self
            .plan(plan)
            .into_iter()
            .map(|p| map::ground(p.into()))
            .chain([self.y]);
        ys.fold([f32::MAX, f32::MIN], |[low, high], y| [low.min(y), high.max(y)])
    }
    /// A box in the way that something else is drawn in.
    fn felt(&self, m: &mut Model, plan: [f32; 4], high: f32) {
        let [low, top] = self.ground(plan);
        let [u0, v0, u1, v1] = plan;
        m.edge(
            self.at(u0, (v0 + v1) / 2.0),
            self.at(u1, (v0 + v1) / 2.0),
            v1 - v0,
            low - 0.3,
            top.max(self.y) + high,
        );
    }
}

const PAINT: i32 = 6;
const LINE: f32 = 0.05;

/// A line of paint on the ground through places in the frame of a court.
fn stripe(s: &mut Scene, tile: IVec2, site: &Site, line: &[[f32; 2]]) {
    for w in line.windows(2) {
        let (a, b) = (site.at(w[0][0], w[0][1]), site.at(w[1][0], w[1][1]));
        let more = (b - a).normalize_or_zero() * LINE / 2.0;
        s.lay(
            tile,
            Mat::WhitePaint,
            &wound(Model::band(a - more, b + more, LINE)),
            PAINT,
        );
    }
}
fn bow([u, v]: [f32; 2], r: f32, from: f32, to: f32, parts: usize) -> Vec<[f32; 2]> {
    (0..=parts)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / parts as f32).to_radians();
            [u + a.cos() * r, v + a.sin() * r]
        })
        .collect()
}

impl Set {
    /// Where the posts of a shelter stand.
    fn posts(long: f32, wide: f32) -> Vec<[f32; 2]> {
        let bays = (long / 3.6).round().max(1.0) as usize;
        (0..=bays)
            .flat_map(|i| {
                [-1.0, 1.0].map(|side| [(long - 0.8) * (i as f32 / bays as f32 - 0.5), side * (wide / 2.0 - 0.4)])
            })
            .collect()
    }

    /// What of it is in the way, and what can be walked on.
    fn build(self, m: &mut Model, site: &Site) {
        match self {
            Set::Basket(..) | Set::Bases(..) => {}
            Set::Hoop => site.felt(m, [-0.12, -0.12, 0.12, 0.12], 2.6),
            Set::Tennis => site.felt(m, [-0.06, -6.45, 0.06, 6.45], 1.07),
            Set::Pickle => site.felt(m, [-0.06, -3.4, 0.06, 3.4], 0.92),
            Set::Seats(long, rows) => site.felt(
                m,
                [-long / 2.0, 0.0, long / 2.0, rows as f32 * 0.6 + 0.1],
                rows as f32 * 0.22 + 1.0,
            ),
            Set::Swings(bays, _) => {
                let half = bays as f32 * 1.5;
                site.felt(m, [-half, -0.12, half, 0.12], 1.9);
                for i in 0..=bays {
                    let u = i as f32 * 3.0 - half;
                    site.felt(m, [u - 0.08, -1.05, u + 0.08, 1.05], 1.9);
                }
            }
            Set::Tower(..) => {
                let y = site.y;
                m.floor(
                    site.plan([-0.75, -0.75, 0.75, 0.75]),
                    y + DECK,
                    0.1,
                    Mat::Charcoal,
                    Mat::Charcoal,
                );
                outdoors::steps(
                    m,
                    site.at(-2.3, 0.0),
                    site.at(-0.72, 0.0),
                    0.9,
                    [map::ground(site.at(-2.3, 0.0)), y + DECK],
                    Mat::Charcoal,
                );
                m.ramp(
                    site.at(0.72, 0.0),
                    site.at(2.9, 0.0),
                    0.8,
                    y + DECK,
                    map::ground(site.at(2.9, 0.0)) + 0.25,
                    0.05,
                    Mat::Metal,
                    Mat::Metal,
                );
                for side in [-1.0, 1.0] {
                    m.edge(
                        site.at(-0.75, side * 0.78),
                        site.at(0.75, side * 0.78),
                        0.1,
                        y - 0.5,
                        y + DECK + 1.0,
                    );
                    m.edge(
                        site.at(-2.3, side * 0.5),
                        site.at(-0.72, side * 0.5),
                        0.08,
                        y - 0.5,
                        y + DECK + 0.9,
                    );
                    m.edge(
                        site.at(0.72, side * 0.45),
                        site.at(2.9, side * 0.45),
                        0.08,
                        y - 0.5,
                        y + DECK + 0.4,
                    );
                }
                // Nobody gets under the deck or the slide.
                m.edge(
                    site.at(-0.7, -0.75),
                    site.at(-0.7, 0.75),
                    0.08,
                    y - 0.5,
                    y + DECK - 0.15,
                );
                m.edge(site.at(2.6, -0.45), site.at(2.6, 0.45), 0.08, y - 0.5, y + 0.2);
                for a in [-0.75, 0.75] {
                    site.felt(m, [a - 0.06, -0.81, a + 0.06, -0.69], DECK + 1.9);
                    site.felt(m, [a - 0.06, 0.69, a + 0.06, 0.81], DECK + 1.9);
                }
            }
            Set::Dome(r, _) => m.felt.push((
                wound(outdoors::round(site.p, r + 0.05, 10)),
                site.y - 0.5,
                site.y + r + 0.1,
            )),
            Set::Bars(long, _) => {
                for u in [-long / 2.0, long / 2.0] {
                    site.felt(m, [u - 0.08, -0.55, u + 0.08, 0.55], 2.2);
                }
            }
            Set::Rider(_) => site.felt(m, [-0.42, -0.2, 0.42, 0.2], 0.9),
            Set::Shelter(long, wide, ..) => {
                for [u, v] in Self::posts(long, wide) {
                    site.felt(m, [u - 0.09, v - 0.09, u + 0.09, v + 0.09], 2.4);
                }
            }
            Set::Dugout(long, deep, _) => {
                let half = long / 2.0;
                site.felt(m, [-half, deep - 0.15, half, deep], 2.3);
                site.felt(m, [-half, deep - 0.75, half, deep - 0.15], 0.5);
                for u in [-half, half - 0.15] {
                    site.felt(m, [u, 0.0, u + 0.15, deep], 2.3);
                }
            }
            Set::Table => site.felt(m, [-0.95, -0.78, 0.95, 0.78], 0.8),
            Set::Bench => site.felt(m, [-0.85, -0.3, 0.85, 0.32], 0.95),
            Set::Bin => site.felt(m, [-0.32, -0.32, 0.32, 0.32], 1.0),
            Set::Grill => site.felt(m, [-0.32, -0.28, 0.32, 0.28], 1.05),
            Set::Lamp(..) => site.felt(m, [-0.2, -0.2, 0.2, 0.2], 2.6),
            Set::Flag(_) => site.felt(m, [-0.12, -0.12, 0.12, 0.12], 2.6),
            Set::Mast(_) => site.felt(m, [-0.62, -0.62, 0.62, 0.62], 2.6),
            Set::Sign(wide, high, _) => site.felt(m, [-wide / 2.0 - 0.1, -0.1, wide / 2.0 + 0.1, 0.1], high + 0.9),
            Set::Score(wide, _) => {
                for u in [-wide * 0.35, wide * 0.35] {
                    site.felt(m, [u - 0.12, -0.12, u + 0.12, 0.12], 2.6);
                }
            }
            Set::Post(r, high, _) => site.felt(m, [-r, -r, r, r], high.min(2.6)),
            Set::Case(a, b, high, _) => site.felt(m, [-a / 2.0, -b / 2.0, a / 2.0, b / 2.0], high),
        }
    }

    /// Its paint on the ground.
    fn paint(self, s: &mut Scene, tile: IVec2, site: &Site) {
        match self {
            Set::Basket(long, wide) => {
                let (a, b) = (long / 2.0, wide / 2.0);
                stripe(s, tile, site, &[[-a, -b], [a, -b], [a, b], [-a, b], [-a, -b]]);
                stripe(s, tile, site, &[[0.0, -b], [0.0, b]]);
                stripe(s, tile, site, &bow([0.0, 0.0], 1.8, 0.0, 360.0, 20));
                for side in [-1.0, 1.0] {
                    let u = |d: f32| side * (a - d);
                    stripe(
                        s,
                        tile,
                        site,
                        &[[u(0.0), -1.83], [u(5.8), -1.83], [u(5.8), 1.83], [u(0.0), 1.83]],
                    );
                    let middle = if side > 0.0 { 180.0 } else { 0.0 };
                    stripe(
                        s,
                        tile,
                        site,
                        &bow([u(5.8), 0.0], 1.8, middle - 90.0, middle + 90.0, 10),
                    );
                    let r = 6.02_f32.min(b - 0.5);
                    let arc = bow([u(1.6), 0.0], r, middle - 90.0, middle + 90.0, 18);
                    stripe(
                        s,
                        tile,
                        site,
                        &[[[u(0.0), arc[0][1]]].as_slice(), &arc, &[[u(0.0), arc[18][1]]]].concat(),
                    );
                }
            }
            Set::Tennis => {
                stripe(
                    s,
                    tile,
                    site,
                    &[
                        [-11.885, -5.485],
                        [11.885, -5.485],
                        [11.885, 5.485],
                        [-11.885, 5.485],
                        [-11.885, -5.485],
                    ],
                );
                for v in [-4.115, 4.115] {
                    stripe(s, tile, site, &[[-11.885, v], [11.885, v]]);
                }
                for u in [-6.4, 6.4] {
                    stripe(s, tile, site, &[[u, -4.115], [u, 4.115]]);
                }
                stripe(s, tile, site, &[[-6.4, 0.0], [6.4, 0.0]]);
            }
            Set::Pickle => {
                stripe(
                    s,
                    tile,
                    site,
                    &[[-6.7, -3.05], [6.7, -3.05], [6.7, 3.05], [-6.7, 3.05], [-6.7, -3.05]],
                );
                for u in [-1.0, 1.0] {
                    stripe(s, tile, site, &[[u * 2.13, -3.05], [u * 2.13, 3.05]]);
                    stripe(s, tile, site, &[[u * 2.13, 0.0], [u * 6.7, 0.0]]);
                }
            }
            Set::Bases(side, foul) => {
                let half = std::f32::consts::FRAC_1_SQRT_2;
                for v in [-1.0, 1.0] {
                    stripe(s, tile, site, &[[0.5, v * 0.5], [foul * half, v * foul * half]]);
                    let (u, v) = (side * half, v * side * half);
                    s.lay(
                        tile,
                        Mat::WhitePaint,
                        &wound(
                            [[u - 0.27, v], [u, v - 0.27], [u + 0.27, v], [u, v + 0.27]]
                                .iter()
                                .map(|&[u, v]| site.at(u, v).into())
                                .collect(),
                        ),
                        PAINT + 1,
                    );
                }
                let u = side * std::f32::consts::SQRT_2;
                s.lay(
                    tile,
                    Mat::WhitePaint,
                    &wound(
                        [[u - 0.27, 0.0], [u, -0.27], [u + 0.27, 0.0], [u, 0.27]]
                            .iter()
                            .map(|&[u, v]| site.at(u, v).into())
                            .collect(),
                    ),
                    PAINT,
                );
                s.lay(
                    tile,
                    Mat::WhitePaint,
                    &wound(
                        [[0.0, 0.0], [0.2, -0.22], [0.42, -0.22], [0.42, 0.22], [0.2, 0.22]]
                            .iter()
                            .map(|&[u, v]| site.at(u, v).into())
                            .collect(),
                    ),
                    PAINT,
                );
                s.lay(
                    tile,
                    Mat::WhitePaint,
                    &site.plan([side * 0.66, -0.3, side * 0.66 + 0.15, 0.3]),
                    PAINT,
                );
            }
            _ => {}
        }
    }

    fn draw(self, s: &mut Scene, site: &Site) {
        let steel = C(0x9aa1a5);
        let (u, v) = (site.along(), site.across());
        match self {
            Set::Basket(..) | Set::Bases(..) => {}
            Set::Hoop => {
                drum(
                    s,
                    steel,
                    site.p.into(),
                    (site.y - 0.3, 0.07),
                    (site.y + 3.4, 0.07),
                    8,
                    0.0,
                );
                beam(s, steel, site.up(0.0, 0.0, 3.35), site.up(1.15, 0.0, 3.35), 0.09, 0.09);
                beam(s, steel, site.up(0.0, 0.0, 2.75), site.up(1.15, 0.0, 3.25), 0.06, 0.06);
                block(s, C(0xe6e7e4), site.up(1.2, 0.0, 3.4), v, Vec3::new(1.8, 1.05, 0.05));
                for (w, h, y) in [(0.6, 0.045, 3.2), (0.6, 0.045, 3.6)] {
                    block(s, C(0xb23a2a), site.up(1.232, 0.0, y), v, Vec3::new(w, h, 0.012));
                }
                for by in [-0.3, 0.3] {
                    block(
                        s,
                        C(0xb23a2a),
                        site.up(1.232, by, 3.4),
                        v,
                        Vec3::new(0.045, 0.355, 0.012),
                    );
                }
                let rim = |i: usize| {
                    let a = i as f32 / 12.0 * std::f32::consts::TAU;
                    site.up(1.62 + a.cos() * 0.23, a.sin() * 0.23, 3.05)
                };
                for i in 0..12 {
                    beam(s, C(0xd0562c), rim(i), rim(i + 1), 0.025, 0.025);
                }
                beam(
                    s,
                    C(0xd0562c),
                    site.up(1.23, 0.0, 3.05),
                    site.up(1.4, 0.0, 3.05),
                    0.04,
                    0.12,
                );
            }
            Set::Tennis => {
                for by in [-6.4, 6.4] {
                    drum(
                        s,
                        C(0x2f4a3a),
                        site.at(0.0, by).into(),
                        (site.y - 0.2, 0.05),
                        (site.y + 1.07, 0.05),
                        8,
                        0.0,
                    );
                }
                // The net hangs a little lower in the middle.
                let top = |t: f32| 0.914 + 0.156 * (t / 6.4).powi(2);
                for i in 0..8 {
                    let (a, b) = (-6.4 + 1.6 * i as f32, -4.8 + 1.6 * i as f32);
                    beam(
                        s,
                        C(0xf0f0ea),
                        site.up(0.0, a, top(a)),
                        site.up(0.0, b, top(b)),
                        0.06,
                        0.03,
                    );
                    for h in [0.08, 0.26, 0.44, 0.62, 0.78] {
                        beam(s, C(0x23272a), site.up(0.0, a, h), site.up(0.0, b, h), 0.012, 0.012);
                    }
                    for k in 0..4 {
                        let t = a + 0.4 * k as f32 + 0.2;
                        beam(
                            s,
                            C(0x23272a),
                            site.up(0.0, t, 0.05),
                            site.up(0.0, t, top(t) - 0.04),
                            0.012,
                            0.012,
                        );
                    }
                }
            }
            Set::Pickle => {
                for by in [-3.35, 3.35] {
                    drum(
                        s,
                        C(0x23272a),
                        site.at(0.0, by).into(),
                        (site.y - 0.2, 0.04),
                        (site.y + 0.92, 0.04),
                        8,
                        0.0,
                    );
                }
                beam(
                    s,
                    C(0xf0f0ea),
                    site.up(0.0, -3.35, 0.88),
                    site.up(0.0, 3.35, 0.88),
                    0.05,
                    0.03,
                );
                for h in [0.12, 0.3, 0.48, 0.66] {
                    beam(
                        s,
                        C(0x23272a),
                        site.up(0.0, -3.3, h),
                        site.up(0.0, 3.3, h),
                        0.012,
                        0.012,
                    );
                }
                for i in 0..16 {
                    let v = i as f32 * 0.42 - 3.15;
                    beam(
                        s,
                        C(0x23272a),
                        site.up(0.0, v, 0.05),
                        site.up(0.0, v, 0.86),
                        0.012,
                        0.012,
                    );
                }
            }
            Set::Seats(long, rows) => {
                let metal = C(0xc3c8ca);
                for i in 0..rows {
                    let (y, d) = (i as f32 * 0.22 + 0.42, i as f32 * 0.6 + 0.15);
                    block(s, metal, site.up(0.0, d, y), u, Vec3::new(long, 0.05, 0.26));
                    if i > 0 {
                        block(
                            s,
                            metal,
                            site.up(0.0, d - 0.3, y - 0.42),
                            u,
                            Vec3::new(long, 0.05, 0.26),
                        );
                    }
                }
                let deep = (rows - 1) as f32 * 0.6 + 0.15;
                let top = (rows - 1) as f32 * 0.22 + 0.42;
                let frames = (long / 1.9).ceil() as usize;
                for i in 0..=frames {
                    let a = (long - 0.3) * (i as f32 / frames as f32 - 0.5);
                    beam(
                        s,
                        steel,
                        site.up(a, 0.1, 0.36),
                        site.up(a, deep, top - 0.06),
                        0.06,
                        0.05,
                    );
                    beam(
                        s,
                        steel,
                        site.up(a, 0.05, 0.03),
                        site.up(a, deep + 0.1, 0.03),
                        0.06,
                        0.05,
                    );
                    beam(
                        s,
                        steel,
                        site.up(a, deep, 0.03),
                        site.up(a, deep, top - 0.05),
                        0.05,
                        0.05,
                    );
                }
            }
            Set::Swings(bays, paint) => {
                let half = bays as f32 * 1.5;
                beam(
                    s,
                    paint,
                    site.up(-half, 0.0, 2.45),
                    site.up(half, 0.0, 2.45),
                    0.09,
                    0.09,
                );
                for i in 0..=bays {
                    let a = i as f32 * 3.0 - half;
                    for d in [-1.0, 1.0] {
                        beam(s, paint, site.up(a, d, -0.2), site.up(a, 0.0, 2.45), 0.08, 0.08);
                    }
                }
                for i in 0..bays * 2 {
                    let a = i as f32 * 1.5 - half + 0.75;
                    for d in [-0.24, 0.24] {
                        beam(
                            s,
                            C(0x40454a),
                            site.up(a + d, 0.0, 0.52),
                            site.up(a + d, 0.0, 2.42),
                            0.018,
                            0.018,
                        );
                    }
                    block(s, C(0x24282b), site.up(a, 0.0, 0.5), u, Vec3::new(0.5, 0.03, 0.16));
                }
            }
            Set::Tower(posts, roof, slide) => tower(s, site, posts, roof, slide),
            Set::Dome(r, paint) => {
                const AROUND: usize = 10;
                let on = |ring: usize, i: usize| {
                    let (a, up) = (
                        (i as f32 + ring as f32 * 0.5) / AROUND as f32 * std::f32::consts::TAU,
                        ring as f32 / 3.0 * std::f32::consts::FRAC_PI_2,
                    );
                    site.up(a.cos() * r * up.cos(), a.sin() * r * up.cos(), up.sin() * r)
                };
                for ring in 0..3 {
                    for i in 0..AROUND {
                        beam(s, paint, on(ring, i), on(ring, i + 1), 0.035, 0.035);
                        beam(
                            s,
                            paint,
                            on(ring, i),
                            if ring == 2 {
                                site.up(0.0, 0.0, r)
                            } else {
                                on(ring + 1, i)
                            },
                            0.035,
                            0.035,
                        );
                        if ring < 2 {
                            beam(s, paint, on(ring, i + 1), on(ring + 1, i), 0.035, 0.035);
                        }
                    }
                }
            }
            Set::Bars(long, paint) => {
                for a in [-long / 2.0, long / 2.0] {
                    for d in [-0.5, 0.5] {
                        beam(s, paint, site.up(a, d, -0.2), site.up(a, d, 2.2), 0.07, 0.07);
                    }
                    for h in [0.4, 0.85, 1.3] {
                        beam(s, paint, site.up(a, -0.5, h), site.up(a, 0.5, h), 0.04, 0.04);
                    }
                }
                for d in [-0.5, 0.5] {
                    beam(
                        s,
                        paint,
                        site.up(-long / 2.0, d, 2.2),
                        site.up(long / 2.0, d, 2.2),
                        0.07,
                        0.07,
                    );
                }
                for i in 1..(long / 0.35) as usize {
                    let a = i as f32 * 0.35 - long / 2.0;
                    beam(s, paint, site.up(a, -0.5, 2.2), site.up(a, 0.5, 2.2), 0.035, 0.035);
                }
            }
            Set::Rider(paint) => {
                drum(
                    s,
                    C(0x2b2f33),
                    site.p.into(),
                    (site.y - 0.05, 0.12),
                    (site.y + 0.36, 0.1),
                    8,
                    0.0,
                );
                block(s, paint, site.up(0.0, 0.0, 0.5), u, Vec3::new(0.75, 0.28, 0.22));
                block(s, paint, site.up(0.3, 0.0, 0.76), u, Vec3::new(0.18, 0.3, 0.2));
                block(s, C(0xd9b632), site.up(-0.08, 0.0, 0.66), u, Vec3::new(0.3, 0.05, 0.26));
            }
            Set::Shelter(long, wide, eave, ridge, roof) => {
                let post = C(0x6e6a5e);
                // The roof is as high as that over the highest ground under it.
                let rise = site.ground([-long / 2.0, -wide / 2.0, long / 2.0, wide / 2.0])[1] - site.y;
                let (eave, ridge) = (eave + rise, ridge + rise);
                for [a, b] in Self::posts(long, wide) {
                    let foot = map::ground(site.at(a, b)) - site.y;
                    beam(s, post, site.up(a, b, foot - 0.2), site.up(a, b, eave), 0.14, 0.14);
                }
                let (a, b) = (long / 2.0, wide / 2.0);
                let drop = (ridge - eave) * 0.4 / (b - 0.4);
                let (ln, lf) = (site.up(-a, -b, eave - drop + 0.05), site.up(a, -b, eave - drop + 0.05));
                let (rn, rf) = (site.up(-a, b, eave - drop + 0.05), site.up(a, b, eave - drop + 0.05));
                let (mn, mf) = (site.up(-a, 0.0, ridge), site.up(a, 0.0, ridge));
                let t = Vec3::Y * 0.06;
                let (ln_b, lf_b, rn_b, rf_b, mn_b, mf_b) = (ln - t, lf - t, rn - t, rf - t, mn - t, mf - t);
                let center = (mn + mf) * 0.5;
                sheet3(s, roof, &[ln, lf, mf, mn], center + Vec3::Y * 9.0);
                sheet3(s, roof, &[rn, rf, mf, mn], center + Vec3::Y * 9.0);
                sheet3(s, C(0xa89c84), &[ln_b, lf_b, mf_b, mn_b], center - Vec3::Y * 9.0);
                sheet3(s, C(0xa89c84), &[rn_b, rf_b, mf_b, mn_b], center - Vec3::Y * 9.0);
                let out_l = ((ln + lf) * 0.5 - center).with_y(0.0);
                let out_r = ((rn + rf) * 0.5 - center).with_y(0.0);
                let out_n = (mn - mf).with_y(0.0);
                sheet3(s, C(0xa89c84), &[ln_b, lf_b, lf, ln], (ln + lf) * 0.5 + out_l * 9.0);
                sheet3(s, C(0xa89c84), &[rn_b, rf_b, rf, rn], (rn + rf) * 0.5 + out_r * 9.0);
                sheet3(s, C(0xa89c84), &[ln_b, mn_b, mn, ln], mn + out_n * 9.0);
                sheet3(s, C(0xa89c84), &[mn_b, rn_b, rn, mn], mn + out_n * 9.0);
                sheet3(s, C(0xa89c84), &[lf_b, mf_b, mf, lf], mf - out_n * 9.0);
                sheet3(s, C(0xa89c84), &[mf_b, rf_b, rf, mf], mf - out_n * 9.0);
                for d in [-1.0, 1.0] {
                    beam(
                        s,
                        post,
                        site.up(-a + 0.2, d * (b - 0.4), eave - 0.08),
                        site.up(a - 0.2, d * (b - 0.4), eave - 0.08),
                        0.2,
                        0.1,
                    );
                    for side in [-a, a] {
                        beam(
                            s,
                            roof,
                            site.up(side, d * b, eave - drop + 0.02),
                            site.up(side, 0.0, ridge - 0.03),
                            0.12,
                            0.05,
                        );
                    }
                    beam(
                        s,
                        roof,
                        site.up(-a, d * b, eave - drop + 0.02),
                        site.up(a, d * b, eave - drop + 0.02),
                        0.12,
                        0.05,
                    );
                }
            }
            Set::Dugout(long, deep, roof) => {
                let half = long / 2.0;
                let wall = C(0xa9a69c);
                block(s, wall, site.up(0.0, deep - 0.075, 1.05), u, Vec3::new(long, 2.5, 0.15));
                for a in [-half + 0.075, half - 0.075] {
                    block(
                        s,
                        wall,
                        site.up(a, (deep - 0.146) / 2.0, 1.05),
                        v,
                        Vec3::new(deep - 0.146, 2.498, 0.148),
                    );
                }
                block(
                    s,
                    roof,
                    site.up(0.0, deep / 2.0 - 0.15, 2.38),
                    u,
                    Vec3::new(long + 0.4, 0.14, deep + 0.7),
                );
                block(
                    s,
                    C(0x8a6a4a),
                    site.up(0.0, deep - 0.4, 0.45),
                    u,
                    Vec3::new(long - 0.5, 0.06, 0.32),
                );
                for a in [-half + 0.6, 0.0, half - 0.6] {
                    block(s, wall, site.up(a, deep - 0.4, 0.2), u, Vec3::new(0.2, 0.44, 0.26));
                }
            }
            Set::Table => {
                let wood = C(0x8a7a60);
                block(s, wood, site.up(0.0, 0.0, 0.74), u, Vec3::new(1.83, 0.05, 0.72));
                for d in [-0.62, 0.62] {
                    block(s, wood, site.up(0.0, d, 0.44), u, Vec3::new(1.83, 0.05, 0.27));
                }
                for a in [-0.6, 0.6] {
                    beam(s, steel, site.up(a, -0.7, 0.4), site.up(a, 0.7, 0.4), 0.05, 0.05);
                    for d in [-1.0, 1.0] {
                        beam(
                            s,
                            steel,
                            site.up(a, d * 0.55, -0.05),
                            site.up(a, d * 0.22, 0.71),
                            0.05,
                            0.05,
                        );
                    }
                }
            }
            Set::Bench => {
                let wood = C(0x4e6a52);
                block(s, wood, site.up(0.0, -0.02, 0.44), u, Vec3::new(1.6, 0.05, 0.42));
                block(s, wood, site.up(0.0, 0.23, 0.7), u, Vec3::new(1.6, 0.34, 0.05));
                for a in [-0.6, 0.6] {
                    beam(
                        s,
                        C(0x2b2f33),
                        site.up(a, 0.22, -0.05),
                        site.up(a, 0.24, 0.8),
                        0.05,
                        0.05,
                    );
                    beam(
                        s,
                        C(0x2b2f33),
                        site.up(a, -0.2, -0.05),
                        site.up(a, -0.2, 0.42),
                        0.05,
                        0.05,
                    );
                }
            }
            Set::Bin => {
                drum(
                    s,
                    C(0x2f4a3a),
                    site.p.into(),
                    (site.y - 0.05, 0.28),
                    (site.y + 0.86, 0.29),
                    12,
                    0.0,
                );
                drum(
                    s,
                    C(0x1f2a24),
                    site.p.into(),
                    (site.y + 0.858, 0.31),
                    (site.y + 0.95, 0.2),
                    12,
                    0.0,
                );
            }
            Set::Grill => {
                let black = C(0x25282a);
                drum(
                    s,
                    black,
                    site.p.into(),
                    (site.y - 0.1, 0.045),
                    (site.y + 0.754, 0.045),
                    8,
                    0.0,
                );
                block(s, black, site.up(0.0, 0.0, 0.77), u, Vec3::new(0.52, 0.04, 0.42));
                for d in [-0.21, 0.21] {
                    block(s, black, site.up(0.0, d, 0.9), u, Vec3::new(0.52, 0.24, 0.02));
                }
                block(s, black, site.up(-0.25, 0.0, 0.9), v, Vec3::new(0.404, 0.238, 0.02));
                block(s, C(0x5a5f62), site.up(0.0, 0.0, 0.97), u, Vec3::new(0.46, 0.015, 0.38));
            }
            Set::Lamp(tall, heads) => {
                drum(
                    s,
                    C(0x84796a),
                    site.p.into(),
                    (site.y - 0.3, 0.17),
                    (site.y + tall, 0.1),
                    10,
                    0.0,
                );
                let rows = heads.div_ceil(4);
                for i in 0..heads {
                    let (row, k) = (i / 4, i % 4);
                    let count = (heads - row * 4).min(4);
                    let (d, y) = (
                        (k as f32 - (count - 1) as f32 / 2.0) * 0.75,
                        tall - 0.3 - row as f32 * 0.9,
                    );
                    beam(
                        s,
                        steel,
                        site.up(0.2, d, y + 0.1),
                        site.up(0.55, d, y - 0.08),
                        0.44,
                        0.44,
                    );
                    beam(
                        s,
                        C(0xf4efdc),
                        site.up(0.55, d, y - 0.08),
                        site.up(0.57, d, y - 0.09),
                        0.38,
                        0.38,
                    );
                }
                for row in 0..rows {
                    let half = ((heads - row * 4).min(4) as f32 - 1.0) * 0.375 + 0.2;
                    let y = tall - 0.3 - row as f32 * 0.9;
                    beam(s, steel, site.up(0.14, -half, y), site.up(0.14, half, y), 0.09, 0.09);
                }
            }
            Set::Sign(wide, high, text) => {
                for a in [-wide / 2.0, wide / 2.0] {
                    beam(
                        s,
                        C(0x5a4a38),
                        site.up(a, 0.0, -0.3),
                        site.up(a, 0.0, high + 0.85),
                        0.12,
                        0.12,
                    );
                }
                block(
                    s,
                    C(0x2c4d3a),
                    site.up(0.0, 0.0, 0.7 + high / 2.0),
                    u,
                    Vec3::new(wide - 0.12, high, 0.06),
                );
                let lines: Vec<&str> = text.split('|').collect();
                let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32 * 6.0;
                let dot = ((wide - 0.3) / longest).min((high - 0.1) / (lines.len() as f32 * 9.0));
                for (i, line) in lines.iter().enumerate() {
                    let y = 0.7 + high * (1.0 - (i as f32 + 0.5) / lines.len() as f32);
                    // Whoever reads it from low v has the axis u to the left when it points there.
                    let right = Vec3::Y.cross(-v).normalize();
                    words(s, C(0xf2efe2), line, site.up(0.0, -0.036, y), right, Vec3::Y, dot);
                }
            }
            Set::Score(wide, high) => {
                for a in [-wide * 0.35, wide * 0.35] {
                    beam(s, steel, site.up(a, 0.0, -0.3), site.up(a, 0.0, 2.7 + high), 0.16, 0.16);
                }
                block(
                    s,
                    C(0x1f3d2e),
                    site.up(0.0, -0.13, 2.6 + high / 2.0),
                    u,
                    Vec3::new(wide, high, 0.12),
                );
                let right = Vec3::Y.cross(-v).normalize();
                words(
                    s,
                    C(0xf2f0ea),
                    "HOME    GUEST",
                    site.up(0.0, -0.196, 2.6 + high * 0.78),
                    right,
                    Vec3::Y,
                    wide / 95.0,
                );
                for d in [-0.28, 0.28] {
                    block(
                        s,
                        C(0x0b0d0c),
                        site.up(d * wide, -0.194, 2.6 + high * 0.38),
                        u,
                        Vec3::new(wide * 0.22, high * 0.4, 0.02),
                    );
                }
            }
            Set::Flag(tall) => super::parcels::fort_hawkins::grounds::flag(s, site.p, site.y, tall, site.u),
            Set::Mast(tall) => {
                let leg = |k: usize, y: f32| {
                    let (a, r) = (k as f32 * std::f32::consts::TAU / 3.0, 0.52 - 0.34 * y / tall);
                    site.up(a.cos() * r, a.sin() * r, y)
                };
                let steps = (tall / 1.1).round().max(2.0) as usize;
                for k in 0..3 {
                    beam(s, steel, leg(k, -0.2), leg(k, tall), 0.05, 0.05);
                    for i in 0..steps {
                        let [low, high] = [i, i + 1].map(|i| tall * i as f32 / steps as f32);
                        beam(s, steel, leg(k, low), leg((k + 1) % 3, high), 0.022, 0.022);
                    }
                }
                beam(
                    s,
                    steel,
                    site.up(0.0, 0.0, tall - 0.2),
                    site.up(0.0, 0.0, tall + 2.2),
                    0.04,
                    0.04,
                );
            }
            Set::Post(r, high, paint) => drum(
                s,
                paint,
                site.p.into(),
                (site.y - 0.3, r),
                (site.y + high, r * 0.9),
                10,
                0.0,
            ),
            Set::Case(a, b, high, paint) => block(
                s,
                paint,
                site.up(0.0, 0.0, high / 2.0 - 0.1),
                u,
                Vec3::new(a, high + 0.2, b),
            ),
        }
    }
}

/// How high the deck of a tower is.
const DECK: f32 = 1.2;

fn tower(s: &mut Scene, site: &Site, posts: Ink, roof: Ink, slide: Ink) {
    for a in [-0.75, 0.75] {
        for b in [-0.75, 0.75] {
            beam(s, posts, site.up(a, b, -0.3), site.up(a, b, DECK + 2.0), 0.1, 0.1);
        }
    }
    // Rails with bars at the two closed sides, and at the sides of the steps.
    for b in [-0.78, 0.78] {
        for h in [0.12, 0.9] {
            beam(
                s,
                posts,
                site.up(-0.7, b, DECK + h),
                site.up(0.7, b, DECK + h),
                0.045,
                0.045,
            );
        }
        for i in 1..10 {
            let a = -0.7 + 0.14 * i as f32;
            beam(
                s,
                posts,
                site.up(a, b, DECK + 0.12),
                site.up(a, b, DECK + 0.9),
                0.022,
                0.022,
            );
        }
        let side = b.signum() * 0.5;
        let foot = map::ground(site.at(-2.3, 0.0)) - site.y;
        beam(
            s,
            posts,
            site.up(-2.3, side, foot + 0.85),
            site.up(-0.8, side, DECK + 0.85),
            0.045,
            0.045,
        );
        beam(
            s,
            posts,
            site.up(-2.3, side, foot - 0.1),
            site.up(-2.3, side, foot + 0.87),
            0.045,
            0.045,
        );
        // The high sides of the slide.
        let end = map::ground(site.at(2.9, 0.0)) - site.y + 0.25;
        beam(
            s,
            slide,
            site.up(0.75, side * 0.86, DECK + 0.1),
            site.up(2.9, side * 0.86, end + 0.1),
            0.26,
            0.05,
        );
    }
    let end = map::ground(site.at(2.9, 0.0)) - site.y + 0.25;
    let bed = [
        site.up(0.75, -0.4, DECK + 0.02),
        site.up(0.75, 0.4, DECK + 0.02),
        site.up(2.9, 0.4, end + 0.02),
        site.up(2.9, -0.4, end + 0.02),
    ];
    let bed_bot = bed.map(|p| p - Vec3::Y * 0.04);
    let bed_mid = (bed[0] + bed[2]) * 0.5;
    sheet3(s, slide, &bed, bed_mid + Vec3::Y * 9.0);
    sheet3(s, slide, &bed_bot, bed_mid - Vec3::Y * 9.0);
    for i in 0..4 {
        let j = (i + 1) % 4;
        let mid = (bed[i] + bed[j]) * 0.5;
        sheet3(
            s,
            slide,
            &[bed_bot[i], bed_bot[j], bed[j], bed[i]],
            mid + (mid - bed_mid).with_y(0.0) * 9.0,
        );
    }
    // The roof: closed four-sided pyramid with bottom cap.
    let top = site.up(0.0, 0.0, DECK + 2.75);
    let base_c = site.up(0.0, 0.0, DECK + 1.97);
    let edge = [[-0.95, -0.95], [0.95, -0.95], [0.95, 0.95], [-0.95, 0.95]].map(|[a, b]| site.up(a, b, DECK + 1.97));
    for i in 0..4 {
        let face = [edge[i], edge[(i + 1) % 4], top];
        let middle = (face[0] + face[1]) / 2.0;
        let out = middle - base_c;
        sheet3(s, roof, &face, top + out * 9.0 + Vec3::Y * 9.0);
    }
    sheet3(s, C(0x5a5f62), &edge, base_c - Vec3::Y * 9.0);
}

fn line(points: &[[f32; 2]]) -> Vec<Vec2> {
    points.iter().map(|&p| p.into()).collect()
}

impl Park {
    pub fn models(&self) -> Vec<Model> {
        self.homes.iter().map(|h| h.model()).collect()
    }

    pub fn model(&self) -> Model {
        let mut m = Model::default();
        for Fix(set, at) in self.set {
            set.build(&mut m, &Site::new(*at));
        }
        for Low(thick, high, mat, points) in self.lows {
            for w in line(points).windows(2) {
                for (a, b) in outdoors::pieces(w, 1.5) {
                    let more = (b - a).normalize() * thick * 0.45;
                    let [y0, y1] = [map::ground(a), map::ground(b)];
                    m.solid(
                        *mat,
                        Model::band(a - more, b + more, *thick),
                        y0.min(y1) - 0.4,
                        y0.max(y1) + high,
                    );
                    // Felt higher than it is: nobody steps onto it from the high side of a slope, and is then held by it.
                    m.edge(
                        a - more,
                        b + more,
                        *thick,
                        y0.min(y1) - 0.4,
                        y0.max(y1) + high.max(0.75),
                    );
                }
            }
        }
        for pool in self.pools {
            // A rim of concrete, and nobody goes over it.
            for i in 0..pool.len() {
                let (a, b) = (Vec2::from(pool[i]), Vec2::from(pool[(i + 1) % pool.len()]));
                m.edge(
                    a,
                    b,
                    0.3,
                    map::ground(a).min(map::ground(b)) - 0.3,
                    map::ground(a).max(map::ground(b)) + 1.2,
                );
            }
        }
        m
    }

    pub(in crate::city) fn ground(&self, s: &mut Scene, tile: IVec2) {
        for home in self.homes {
            home.ground(s, tile);
        }
        for Area(mat, layer, plan) in self.areas {
            s.lay(tile, *mat, plan, *layer);
        }
        for Walk(mat, wide, points) in self.walks {
            s.lay_path(tile, *mat, &line(points), *wide, 4);
        }
        for pool in self.pools {
            s.lay(tile, Mat::Water, pool, 5);
        }
        for Fix(set, at) in self.set {
            set.paint(s, tile, &Site::new(*at));
        }
    }

    pub(in crate::city) fn draw(&self, s: &mut Scene, model: &Model, models: &[Model]) {
        model.draw(s);
        for (home, model) in self.homes.iter().zip(models) {
            home.draw(s, model);
        }
        for Net(high, mat, points) in self.nets {
            outdoors::fence(s, &line(points), *high, (0.24, 0.012), *mat);
            if *high > 2.4 {
                // High nets have a rail in the middle too.
                for (seg_idx, (a, b)) in outdoors::pieces(&line(points), 2.4).into_iter().enumerate() {
                    let dz = (seg_idx % 2) as f32 * 0.0006;
                    beam(
                        s,
                        M(*mat),
                        outdoors::up(a, high / 2.0),
                        outdoors::up(b, high / 2.0),
                        0.04 + dz,
                        0.03 + dz,
                    );
                }
            }
        }
        for kerb in self.kerbs {
            yard::low_wall(s, &line(kerb), 0.15, [0.3, 0.14], Mat::Concrete);
        }
        for Fix(set, at) in self.set {
            set.draw(s, &Site::new(*at));
        }
    }
}

/// The `DETAIL` of a parcel with a `PARK`: a place in it, and whether the map has no building there.
#[macro_export]
macro_rules! park_detail {
    ($at:expr, $open:expr) => {
        static MODEL: std::sync::LazyLock<$crate::city::world::kit::Model> = std::sync::LazyLock::new(|| PARK.model());
        static MODELS: std::sync::LazyLock<Vec<$crate::city::world::kit::Model>> =
            std::sync::LazyLock::new(|| PARK.models());
        static DETAIL: Detail = Detail {
            at: $at,
            open_ground: $open,
            cellars: || PARK.homes.iter().flat_map(|h| h.cellars()).collect(),
            doors: || PARK.homes.iter().flat_map(|h| h.doors()).collect(),
            tops: || PARK.homes.iter().flat_map(|h| h.tops()).collect(),
            contents: |s| PARK.draw(s, &MODEL, &MODELS),
            ground: |s, tile| PARK.ground(s, tile),
        };
    };
}

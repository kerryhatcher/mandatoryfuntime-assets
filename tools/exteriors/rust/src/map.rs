//! Elevation grids, footprint and street context for parcel models.
pub mod streets;
use crate::{
    GROUND_Y,
    city::{Mat, world},
    junctions::Corner,
};
use glam::*;
use std::{
    collections::{HashMap, HashSet},
    sync::{LazyLock, OnceLock},
};

/// The contents of the data files, listed by `build.rs`.
mod parts {
    include!(concat!(env!("OUT_DIR"), "/parts.rs"));
}

/// The middle of the map, and how far from it the player may walk.
pub const CENTRE: Vec2 = Vec2::new(0.0, 35.0);

/// The side of a tile, and how many there are each way from block (0, 0).
pub const TILE: f32 = 250.0;
pub const TILES: i32 = 41;

/// The tile that a place is in.
pub fn tile_of(p: Vec2) -> IVec2 {
    (p / TILE).floor().as_ivec2()
}

/// A tile and the eight round it. Nothing on the map reaches further than that.
pub fn around(tile: IVec2) -> impl Iterator<Item = IVec2> {
    (-1..=1).flat_map(move |x| (-1..=1).map(move |z| tile + IVec2::new(x, z)))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Flat,
    /// A small building with a pitched roof, which rises to a ridge along its middle.
    House,
    /// A small building of a more complicated shape, with a roof that slopes up from every wall.
    Hipped,
    /// The part of a large building that stands above the rest of its roof.
    Tower,
    Church,
    /// The City Auditorium.
    Dome,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ground {
    Paved,
    Water,
    Wood,
    Park,
    Grass,
    Dirt,
    Lot,
    Pool,
}

pub struct MapBuilding {
    /// Ordinal among building rows in the sorted source files, before fitting.
    pub source: usize,
    pub outline: Vec<[f32; 2]>,
    /// The height of its walls above the ground.
    pub height: f32,
    /// How far a pitched roof rises above them. For a tower, about the height that its walls start at:
    /// `city::foot_of_part` has where that is by the heights of the game.
    pub rise: f32,
    pub kind: Kind,
}

/// The marked lanes of a road. None at all is an unmarked road.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lanes {
    /// How many go against the way the road's line is drawn, and how many along it.
    pub against: u8,
    pub along: u8,
    /// Whether there is one in the middle for turning left from both sides.
    pub middle: bool,
}

impl Lanes {
    /// The lines between the lanes of a road this wide, as metres to the right of its middle.
    pub fn lines(self, width: f32) -> Vec<(f32, Line)> {
        let count = self.against + self.along + self.middle as u8;
        if count == 0 {
            return Vec::new();
        }
        let lane = (width / count as f32).min(3.4);
        let at = |n: u8| (n as f32 - count as f32 / 2.0) * lane;
        let edge = self.against + self.middle as u8;
        (1..count)
            .map(|n| {
                let line = match () {
                    _ if self.middle && n == self.against => Line::TurnLane { inside: 1.0 },
                    _ if self.middle && n == edge => Line::TurnLane { inside: -1.0 },
                    _ if n == edge => Line::DoubleYellow,
                    _ => Line::Dashes,
                };
                (at(n), line)
            })
            .collect()
    }

    /// Reads them from three digits: against, along, middle.
    fn from_code(code: f32) -> Self {
        let code = code as u16;
        Self {
            against: (code / 100) as u8,
            along: (code / 10 % 10) as u8,
            middle: code % 10 > 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Line {
    /// White, between lanes that go the same way.
    Dashes,
    DoubleYellow,
    /// Solid yellow with yellow dashes beside it, on the side of the turning lane.
    TurnLane {
        inside: f32,
    },
}

pub struct Road {
    pub points: Vec<[f32; 2]>,
    pub width: f32,
    pub lanes: Lanes,
    pub sidewalks: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Deck {
    Road,
    Path,
    Rail,
    /// An old railway bridge without its tracks.
    Bare,
}

pub struct Bridge {
    pub deck: Deck,
    pub width: f32,
    pub lanes: Lanes,
    /// The middle of the deck's top.
    pub line: Vec<Vec3>,
    /// The corners of the box round the deck.
    pub bounds: [Vec2; 2],
}

pub struct Pier {
    /// Where it meets the deck, and the width of that deck.
    pub top: Vec3,
    pub width: f32,
    /// The way the deck runs, in degrees.
    pub heading: f32,
}

/// What is in one tile. Lines and areas are cut where they cross into the next.
#[derive(Default)]
pub struct Tile {
    pub buildings: Vec<MapBuilding>,
    pub areas: Vec<(Ground, Vec<[f32; 2]>)>,
    pub roads: Vec<Road>,
    /// Where the kerbs of two roads are rounded off.
    pub corners: Vec<Corner>,
    pub paths: Vec<(f32, Vec<[f32; 2]>)>,
    pub crossings: Vec<(Crossing, Vec<[f32; 2]>)>,
    /// The streets that were traced from photos: each surface, with its material and layer, and
    /// each line of paint, with its width.
    pub surfaces: Vec<(Mat, i32, Vec<[f32; 2]>)>,
    pub stripes: Vec<(Mat, f32, Vec<[f32; 2]>)>,
    pub rails: Vec<Vec<[f32; 2]>>,
    pub lamps: Vec<[f32; 2]>,
    /// Centre, and heading in degrees.
    pub cars: Vec<([f32; 2], f32)>,
    /// The trees that were surveyed one by one.
    pub trees: Vec<Tree>,
    pub hydrants: Vec<Hydrant>,
    /// Power lines and substations: see tools/power.py.
    pub supports: Vec<Support>,
    pub spans: Vec<Span>,
    pub fences: Vec<Fence>,
    /// The rights-of-way of the power lines that cross the tile, or pass near: the ends of each
    /// span, and how far to each side of it there are no trees.
    pub corridors: Vec<([Vec2; 2], f32)>,
    /// Radio and cellular towers: see tools/towers.py.
    pub towers: Vec<Tower>,
    /// The middles of the towers' compounds that reach into the tile, or near it.
    pub yards: Vec<Vec2>,
    /// Pieces of earth bank with flat tops, and the boards that name the dams.
    pub banks: Vec<Bank>,
    pub boards: Vec<Board>,
    pub floodwalls: Vec<Floodwall>,
    pub ramps: Vec<Ramp>,
    pub tanks: Vec<Tank>,
    pub tank_fences: Vec<Fence>,
    /// The fenced ground round a site's tanks: its near and far corners.
    pub tank_yards: Vec<[[f32; 2]; 2]>,
}

/// What holds a tank up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    /// A bowl on one stem.
    Column,
    /// A bowl on a braced frame.
    Legs,
    /// A cylinder standing on the ground.
    Ground,
}

/// A water tank. See tools/tanks.py.
#[derive(Debug, Clone, Copy)]
pub struct Tank {
    pub at: [f32; 2],
    pub stand: Stand,
    /// Whether the height was measured, not judged from a shadow.
    pub seen: bool,
    pub height: f32,
    pub width: f32,
}

/// A straight piece of concrete wall on a levee, or a post of its gate.
#[derive(Debug, Clone, Copy)]
pub struct Floodwall {
    pub ends: [[f32; 2]; 2],
    pub low: f32,
    pub high: f32,
    pub thick: f32,
}

/// A straight piece of an earth bank, no longer than 8 m.
#[derive(Debug, Clone, Copy)]
pub struct Bank {
    pub ends: [[f32; 2]; 2],
    /// The height of its flat top at each end.
    pub tops: [f32; 2],
    pub width: f32,
    /// How far out each side runs for each metre that it drops: first the side to a walker's left,
    /// going from the first end to the second, which on the levee is the river's.
    pub slope: [f32; 2],
    pub surface: Surface,
}

/// What lies on a bank's crest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Gravel,
    Grass,
    /// Grass, with two gravel wheel tracks.
    Tracks,
}

/// A dirt ramp from the ground to the levee's crest. See data/levee-ramps.csv.
#[derive(Debug, Clone, Copy)]
pub struct Ramp {
    pub top: [f32; 2],
    pub foot: [f32; 2],
    /// The height it reaches.
    pub high: f32,
    pub width: f32,
}

/// The board that names a dam. See tools/dams.py.
#[derive(Debug, Clone)]
pub struct Board {
    pub at: [f32; 2],
    /// The way it faces.
    pub out: Vec2,
    /// Its lines: the dam's name, number, and what its failure would do.
    pub words: [String; 3],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mast {
    /// Narrow, the same width all the way up, and held by wires.
    Guyed,
    /// Stands by itself, wide at the foot.
    Lattice,
    /// One tube.
    Mono,
    /// On a building.
    Roof,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light {
    Red,
    White,
    /// White by day, red by night.
    Dual,
    Unlit,
    Unknown,
}

#[derive(Debug, Clone, Copy)]
pub struct Tower {
    pub at: [f32; 2],
    pub kind: Mast,
    /// Seen in a photo, not guessed from the height.
    pub seen: bool,
    pub height: f32,
    pub light: Light,
    /// In orange and white bands.
    pub painted: bool,
    /// Where a guyed mast's wires come down. Made up: they are clear of roads and buildings.
    pub anchors: Option<[[f32; 2]; 3]>,
    /// Whether there is room for a fenced compound round its foot.
    pub yard: bool,
}

/// What holds up a power line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pylon {
    Lattice,
    /// Two poles and a beam between them.
    HFrame,
    Three,
    Pole,
}

#[derive(Debug, Clone, Copy)]
pub struct Support {
    pub at: [f32; 2],
    pub kind: Pylon,
    /// The way the line runs.
    pub heading: f32,
    /// How far above the ground it reaches.
    pub height: f32,
}

/// The wires from one support to the next.
#[derive(Debug, Clone, Copy)]
pub struct Span {
    pub ends: [[f32; 2]; 2],
    /// How far above the ground the lowest of them comes.
    pub low: f32,
    /// How far to each side of it the right-of-way is clear of trees.
    pub clear: f32,
}

/// A piece of a substation's fence, no longer than [`FENCE_PIECE`].
#[derive(Debug, Clone, Copy)]
pub struct Fence {
    pub ends: [[f32; 2]; 2],
    /// The gate is on the side nearest a road. Where it really is, is not mapped.
    pub gate: bool,
}

/// A fire hydrant, from the Macon Water Authority: see tools/hydrants.py.
#[derive(Debug, Clone, Copy)]
pub struct Hydrant {
    pub at: [f32; 2],
    /// Not marked as inoperable or inactive.
    pub works: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Crossing {
    /// Two white lines.
    Lines,
    Ladder,
    /// Brick between two lines.
    Brick,
}

#[derive(Debug, Clone, Copy)]
pub struct Tree {
    pub at: [f32; 2],
    /// Of its crown.
    pub radius: f32,
    pub height: f32,
}

#[derive(Default)]
pub struct Map {
    pub bridges: Vec<Bridge>,
    pub piers: Vec<Pier>,
    pub tiles: HashMap<IVec2, Tile>,
    /// Which of the county's street lights stands at a place of `lamps`, by the bits of the place: its number in `street_lights.rs`.
    pub listed: HashMap<[u32; 2], usize>,
}

impl Map {
    pub fn tile(&self, tile: IVec2) -> &Tile {
        static EMPTY: LazyLock<Tile> = LazyLock::new(Tile::default);
        self.tiles.get(&tile).unwrap_or(&EMPTY)
    }

    pub fn buildings(&self) -> impl Iterator<Item = &MapBuilding> {
        self.tiles.values().flat_map(|tile| &tile.buildings)
    }
}

pub static MAP: LazyLock<Map> = LazyLock::new(|| {
    let mut map = parse(parts::MAP);
    correct_roads(&mut map, include_str!("../data/road-fixes.txt"));
    map
});

/// A stretch of road that was corrected: where it was, where it is, how wide it was and how much
/// narrower it is now.
type Refit = ([Vec2; 2], [Vec2; 2], f32, f32);

/// Leads a road from one of its points to the next by the points between them. Its old line gets as many, as far along, so that both still go together.
fn bend(old: &mut Vec<[f32; 2]>, new: &mut Vec<[f32; 2]>, ends: [[u32; 2]; 2], between: &[[f32; 2]]) {
    let bits = |p: [f32; 2]| p.map(f32::to_bits);
    let found = old
        .windows(2)
        .enumerate()
        .find_map(|(k, pair)| match [bits(pair[0]), bits(pair[1])] {
            way if way == ends => Some((k, false)),
            [a, b] if [b, a] == ends => Some((k, true)),
            _ => None,
        });
    let Some((k, back)) = found else { return };
    let mut line: Vec<Vec2> = between.iter().map(|&p| p.into()).collect();
    if back {
        line.reverse();
    }
    let (first, last) = (Vec2::from(new[k]), Vec2::from(new[k + 1]));
    let mut far = 0.0;
    let along: Vec<f32> = std::iter::once(&first)
        .chain(&line)
        .zip(line.iter().chain([&last]))
        .map(|(a, b)| {
            far += a.distance(*b);
            far
        })
        .collect();
    let (a, b) = (Vec2::from(old[k]), Vec2::from(old[k + 1]));
    old.splice(
        k + 1..k + 1,
        along[..line.len()].iter().map(|s| a.lerp(b, s / far).into()),
    );
    new.splice(k + 1..k + 1, line.into_iter().map(Into::into));
}

/// Gives the roads that hydrants showed wrong the width and place of the county's pavement, and
/// takes the lamps and cars beside them along. See tools/road_fit.py.
fn correct_roads(map: &mut Map, fixes: &str) {
    let bits = |p: [f32; 2]| [p[0].to_bits(), p[1].to_bits()];
    let (mut widths, mut moves, mut unparked, mut gone, mut through) =
        (HashMap::new(), HashMap::new(), Vec::new(), Vec::new(), Vec::new());
    let mut no_sidewalk = Vec::new();
    for words in fixes.lines().map(|line| line.split_whitespace().collect::<Vec<_>>()) {
        let number = |i: usize| {
            words[i]
                .parse::<f32>()
                .unwrap_or_else(|_| panic!("bad road fix: {words:?}"))
        };
        match words.first() {
            Some(&"no-sidewalk") => no_sidewalk.push((bits([number(1), number(2)]), bits([number(3), number(4)]))),
            Some(&"width") => {
                widths.insert((bits([number(2), number(3)]), bits([number(4), number(5)])), number(1));
            }
            Some(&"move") => {
                moves.insert(bits([number(1), number(2)]), [number(3), number(4)]);
            }
            // From one corner to the other of a stretch where the photo shows that nobody can park.
            Some(&"unparked") => unparked.push([number(1), number(2), number(3), number(4)]),
            // From one point of a road to another of the same: that stretch is only on paper.
            Some(&"gone") => gone.push([bits([number(1), number(2)]), bits([number(3), number(4)])]),
            // From one point of a road to the next, by points that were measured between them.
            Some(&"through") => {
                let points: Vec<[f32; 2]> = (5..words.len())
                    .step_by(2)
                    .map(|i| [number(i), number(i + 1)])
                    .collect();
                through.push(([bits([number(1), number(2)]), bits([number(3), number(4)])], points));
            }
            _ => {}
        }
    }
    // Each stretch of road that changed: where it was, where it is, and how much narrower.
    let mut changed: HashMap<IVec2, Vec<Refit>> = HashMap::new();
    // The stretches that are only on paper, with the width of their roads.
    let mut paper: Vec<(Vec<[f32; 2]>, f32)> = Vec::new();
    for tile in map.tiles.values_mut() {
        for mut road in std::mem::take(&mut tile.roads) {
            let (mut old, width) = (road.points.clone(), road.width);
            if let (Some(&first), Some(&last)) = (old.first(), old.last()) {
                let ends = (bits(first), bits(last));
                road.sidewalks &= !no_sidewalk.contains(&ends);
                road.width = widths.get(&ends).copied().unwrap_or(width);
            }
            for p in &mut road.points {
                *p = moves.get(&bits(*p)).copied().unwrap_or(*p);
            }
            for (ends, between) in &through {
                bend(&mut old, &mut road.points, *ends, between);
            }
            let place = |end: [u32; 2]| old.iter().position(|&p| bits(p) == end);
            let cut = gone
                .iter()
                .find_map(|&[a, b]| Some((place(a)?, place(b)?)))
                .map(|(a, b)| a.min(b)..a.max(b));
            if road.points != old || road.width != width {
                for (k, (was, is)) in old.windows(2).zip(road.points.windows(2)).enumerate() {
                    if cut.as_ref().is_some_and(|cut| cut.contains(&k)) {
                        continue;
                    }
                    let (was, is) = ([was[0].into(), was[1].into()], [is[0].into(), is[1].into()]);
                    let middle: Vec2 = (was[0] + was[1]) / 2.0;
                    changed
                        .entry(tile_of(middle))
                        .or_default()
                        .push((was, is, width, width - road.width));
                }
            }
            let Some(cut) = cut else {
                tile.roads.push(road);
                continue;
            };
            paper.push((old[cut.start..=cut.end].to_vec(), width));
            for part in [&road.points[..=cut.start], &road.points[cut.end..]]
                .into_iter()
                .filter(|part| part.len() > 1)
            {
                tile.roads.push(Road {
                    points: part.to_vec(),
                    ..road
                });
            }
        }
    }
    let there = |p: [f32; 2]| !paper.iter().any(|(line, width)| over(p.into(), line, width + 4.0));
    // What stood beside a road, or was parked on it, keeps its distance from the kerb.
    let carry = |p: [f32; 2]| {
        let p = Vec2::from(p);
        let beside = around(tile_of(p))
            .filter_map(|tile| changed.get(&tile))
            .flatten()
            .filter_map(|&(was, is, width, less)| {
                let along = was[1] - was[0];
                let t = (p - was[0]).dot(along) / along.length_squared().max(1e-6);
                let aside = (p - was[0]).dot(along.perp().normalize_or_zero());
                ((0.0..=1.0).contains(&t) && aside.abs() < width / 2.0 + 1.5).then_some((aside, t, is, less))
            });
        match beside.min_by(|a, b| a.0.abs().total_cmp(&b.0.abs())) {
            Some((aside, t, is, less)) => {
                let aside = aside.signum() * (aside.abs() - less / 2.0).max(0.0);
                (is[0].lerp(is[1], t) + (is[1] - is[0]).perp().normalize_or_zero() * aside).into()
            }
            None => p.into(),
        }
    };
    let mut lamps: Vec<[f32; 2]> = Vec::new();
    let mut cars: Vec<([f32; 2], f32)> = Vec::new();
    for tile in map.tiles.values_mut() {
        lamps.extend(tile.lamps.drain(..).filter(|&p| there(p)).map(carry));
        let parks = |[x, z]: [f32; 2]| {
            !unparked
                .iter()
                .any(|&[x0, z0, x1, z1]| (x0..=x1).contains(&x) && (z0..=z1).contains(&z))
        };
        cars.extend(
            tile.cars
                .drain(..)
                .filter(|(at, _)| parks(*at) && there(*at))
                .map(|(at, heading)| (carry(at), heading)),
        );
    }
    for at in lamps {
        map.tiles.entry(tile_of(at.into())).or_default().lamps.push(at);
    }
    for car in cars {
        map.tiles.entry(tile_of(car.0.into())).or_default().cars.push(car);
    }
}

/// Whether `p` is on the roadway, mapped or traced.
pub const CELL: f32 = 5.0;
/// Downtown has a height every metre, and near the player its squares are drawn in this many
/// steps each way.
pub const STEPS: i32 = 5;
pub const FINE: f32 = CELL / STEPS as f32;

/// Heights at evenly spaced points. `first` is the column and row of the first, counted from
/// block (0, 0).
pub struct Heights {
    pub step: f32,
    pub first: IVec2,
    pub size: IVec2,
    heights: Vec<f32>,
}

impl Heights {
    pub fn get(&self, i: i32, j: i32) -> Option<f32> {
        let at = IVec2::new(i, j) - self.first;
        let inside = at.cmpge(IVec2::ZERO).all() && at.cmplt(self.size).all();
        inside.then(|| self.heights[(at.y * self.size.x + at.x) as usize])
    }

    /// As `get`, with places off the edge taken as on it.
    fn nearest(&self, i: i32, j: i32) -> f32 {
        let at = (IVec2::new(i, j) - self.first).clamp(IVec2::ZERO, self.size - 1);
        self.heights[(at.y * self.size.x + at.x) as usize]
    }
}

/// Downtown's ground, the whole map's, and the horizon's.
static GROUND: LazyLock<[Heights; 3]> = LazyLock::new(|| {
    [parts::GROUND_1M, parts::GROUND_10M, parts::GROUND_100M].map(|parts| {
        let (step, first, size, heights) = join(parts, |b: [u8; 2]| GROUND_Y + i16::from_le_bytes(b) as f32 / 100.0);
        Heights {
            step: step as f32,
            first,
            size,
            heights,
        }
    })
});

/// Puts a grid's parts together. Gives the metres between its points, its first column and row, its
/// size, and what `read` makes of each point, row by row.
fn join<T: Copy + Default, const N: usize>(
    parts: &[&[u8]],
    read: impl Fn([u8; N]) -> T,
) -> (i32, IVec2, IVec2, Vec<T>) {
    let head = |part: &[u8]| -> [i32; 5] {
        std::array::from_fn(|i| i32::from_le_bytes(part[4 * i..4 * i + 4].try_into().unwrap()))
    };
    let (mut first, mut end) = (IVec2::MAX, IVec2::MIN);
    for [_, i, j, nx, nz] in parts.iter().map(|part| head(part)) {
        first = first.min(IVec2::new(i, j));
        end = end.max(IVec2::new(i + nx, j + nz));
    }
    let size = end - first;
    let mut all = vec![T::default(); (size.x * size.y) as usize];
    let mut count = 0;
    for part in parts {
        let [_, i, j, nx, _] = head(part);
        for (row, bytes) in part[20..].chunks_exact(nx as usize * N).enumerate() {
            let start = ((j - first.y + row as i32) * size.x + i - first.x) as usize;
            for (to, from) in all[start..start + nx as usize].iter_mut().zip(bytes.as_chunks::<N>().0) {
                *to = read(*from);
            }
            count += nx as usize;
        }
    }
    assert_eq!(count, all.len(), "a part of a grid in data/ is missing");
    (head(parts[0])[0], first, size, all)
}

/// Whether the square at column `i` and row `j` is downtown, and has a height every metre,
/// or is in a patch that a model brings along, or lies along a measured track.
pub fn is_fine(square: IVec2) -> bool {
    is_downtown(square)
        || BESIDE_TRACKS.squares.contains_key(&square)
        || world::patches().any(|patch| patch.has(square))
}

fn is_downtown(square: IVec2) -> bool {
    let land = &GROUND[0];
    let at = square - land.first / STEPS;
    at.cmpge(IVec2::ZERO).all() && at.cmplt(land.size / STEPS).all()
}

/// Ground outside of downtown that a model has at every metre, for what is too small for the plain squares. It
/// is made of whole squares, and at its edge it is as straight as the squares round it, so that it joins them.
pub struct Patch {
    /// The first column and row, in metres, both on a corner of a square.
    pub first: IVec2,
    /// How many heights there are along x.
    pub wide: i32,
    /// Row by row, in centimetres. Where it is `i16::MIN`, the ground is as in the plain squares.
    pub heights: &'static [i16],
}

impl Patch {
    /// The two corners of it that are furthest apart.

    /// The first square, and the one after the last.
    fn squares(&self) -> (IVec2, IVec2) {
        let first = self.first / STEPS;
        (
            first,
            first + (IVec2::new(self.wide, self.heights.len() as i32 / self.wide) - 1) / STEPS,
        )
    }

    fn has(&self, square: IVec2) -> bool {
        let (first, end) = self.squares();
        square.cmpge(first).all() && square.cmplt(end).all()
    }

    /// The height at a column and row in metres, which nothing but the inside of the patch has.
    fn get(&self, i: i32, j: i32) -> Option<f32> {
        let (at, end) = (
            IVec2::new(i, j) - self.first,
            IVec2::new(self.wide, self.heights.len() as i32 / self.wide) - 1,
        );
        (at.cmpgt(IVec2::ZERO).all() && at.cmplt(end).all())
            .then(|| self.heights[(at.y * self.wide + at.x) as usize])
            .filter(|&height| height != i16::MIN)
            .map(|height| height as f32 / 100.0)
    }
}

/// The ground along the measured tracks outside of downtown, which has a height every metre there, so that a bed fits in. See `tools/track_ground.py`.
struct BesideTracks {
    squares: HashMap<IVec2, Beside>,
    /// The tiles with any of them.
    tiles: HashSet<IVec2>,
}

struct Beside {
    /// Of each metre from the square's first corner on, row by row, in centimetres, as two bytes each.
    surveyed: &'static [u8],
    /// The same as the models and the beds leave it.
    levelled: OnceLock<[f32; (STEPS * STEPS) as usize]>,
}

static BESIDE_TRACKS: LazyLock<BesideTracks> = LazyLock::new(|| {
    let number = |bytes: &[u8], at: usize| i16::from_le_bytes([bytes[2 * at], bytes[2 * at + 1]]);
    // Each square is its column, its row and its heights.
    let long = 2 * (2 + (STEPS * STEPS) as usize);
    let squares: HashMap<IVec2, Beside> = parts::GROUND_TRACKS
        .iter()
        .flat_map(|part| part.chunks_exact(long))
        .map(|square| {
            (
                IVec2::new(number(square, 0) as i32, number(square, 1) as i32),
                Beside {
                    surveyed: &square[4..],
                    levelled: OnceLock::new(),
                },
            )
        })
        .collect();
    let across = (TILE / CELL) as i32;
    let tiles = squares
        .keys()
        .map(|square| square.div_euclid(IVec2::splat(across)))
        .collect();
    BesideTracks { squares, tiles }
});

impl BesideTracks {
    /// The height at a column and row in metres. The edge of these squares has none, unless downtown is beyond it: it is as straight as the
    /// plain squares there, so that it joins them.
    fn get(&self, i: i32, j: i32) -> Option<f32> {
        let point = IVec2::new(i, j);
        let square = point.div_euclid(IVec2::splat(STEPS));
        let within = point - square * STEPS;
        for x in 0..=i32::from(within.x == 0) {
            for y in 0..=i32::from(within.y == 0) {
                let beside = square - IVec2::new(x, y);
                if is_downtown(beside) {
                    return Some(FINE_CORNERS.get(i, j));
                }
                if !self.squares.contains_key(&beside) {
                    return None;
                }
            }
        }
        let land = &self.squares[&square];
        let levelled = land.levelled.get_or_init(|| {
            std::array::from_fn(|n| {
                let at = square * STEPS + IVec2::new(n as i32 % STEPS, n as i32 / STEPS);
                world::levelled(
                    at.as_vec2() * FINE,
                    GROUND_Y + i16::from_le_bytes([land.surveyed[2 * n], land.surveyed[2 * n + 1]]) as f32 / 100.0,
                )
            })
        });
        Some(levelled[(within.y * STEPS + within.x) as usize])
    }
}

/// The height at (`u`, `v`) of a square, from 0 to 1 each way, with these heights at its corners:
/// the first, the one along x, the one along z, and the last. It is two triangles, split from
/// its +x corner to its +z corner, exactly as `city.rs` draws it.
fn in_square([first, right, down, last]: [f32; 4], u: f32, v: f32) -> f32 {
    if u + v <= 1.0 {
        first + (right - first) * u + (down - first) * v
    } else {
        last + (down - last) * (1.0 - u) + (right - last) * (1.0 - v)
    }
}

/// The height of the corner at column `i` and row `j` of the squares.
fn grid_height(i: i32, j: i32) -> f32 {
    GROUND[0].get(i * STEPS, j * STEPS).unwrap_or_else(|| {
        let rough = |i: i32, j: i32| GROUND[1].nearest(i, j);
        let (a, b) = (
            IVec2::new(i.div_euclid(2), j.div_euclid(2)),
            IVec2::new((i + 1).div_euclid(2), (j + 1).div_euclid(2)),
        );
        (rough(a.x, a.y) + rough(b.x, a.y) + rough(a.x, b.y) + rough(b.x, b.y)) / 4.0
    })
}

/// The heights of the corners of the squares, as the models leave them. Each corner is asked for again and again while the city is drawn, and
/// `world::levelled` asks every place whether it changes the ground there, so blocks of them are kept once they are known.
struct Corners {
    /// The height at a column and row, worked out anew.
    height: fn(i32, i32) -> f32,
    /// The first block, how many there are each way, and the heights in each, row by row.
    first: IVec2,
    size: IVec2,
    blocks: Vec<OnceLock<Box<[f32]>>>,
}

impl Corners {
    /// How many corners a block has each way.
    const SIDE: i32 = 16;

    /// For the corners from one to another.
    fn new(height: fn(i32, i32) -> f32, from: IVec2, to: IVec2) -> Self {
        let first = from.div_euclid(IVec2::splat(Self::SIDE));
        let size = to.div_euclid(IVec2::splat(Self::SIDE)) + 1 - first;
        Self {
            height,
            first,
            size,
            blocks: (0..size.x * size.y).map(|_| OnceLock::new()).collect(),
        }
    }

    fn get(&self, i: i32, j: i32) -> f32 {
        let corner = IVec2::new(i, j);
        let block = corner.div_euclid(IVec2::splat(Self::SIDE));
        let at = block - self.first;
        if at.cmplt(IVec2::ZERO).any() || at.cmpge(self.size).any() {
            return (self.height)(i, j);
        }
        let start = block * Self::SIDE;
        let heights = self.blocks[(at.y * self.size.x + at.x) as usize].get_or_init(|| {
            (0..Self::SIDE * Self::SIDE)
                .map(|n| (self.height)(start.x + n % Self::SIDE, start.y + n / Self::SIDE))
                .collect()
        });
        let within = corner - start;
        heights[(within.y * Self::SIDE + within.x) as usize]
    }
}

fn plain_corner(i: i32, j: i32) -> f32 {
    world::levelled(Vec2::new(i as f32, j as f32) * CELL, grid_height(i, j))
}

fn fine_corner(i: i32, j: i32) -> f32 {
    world::levelled(Vec2::new(i as f32, j as f32) * FINE, GROUND[0].nearest(i, j))
}

static PLAIN_CORNERS: LazyLock<Corners> = LazyLock::new(|| {
    let far = (TILES as f32 * TILE / CELL) as i32;
    Corners::new(plain_corner, IVec2::splat(-far), IVec2::splat(far))
});
static FINE_CORNERS: LazyLock<Corners> =
    LazyLock::new(|| Corners::new(fine_corner, GROUND[0].first, GROUND[0].first + GROUND[0].size));

/// The height of the ground.
pub fn ground(p: Vec2) -> f32 {
    ground_as(p, true)
}

/// The height of the ground as it is drawn: in its small steps, or in plain squares, for a tile
/// some way off.
pub fn ground_as(p: Vec2, fine: bool) -> f32 {
    let around = |p: Vec2, step: f32, height: &dyn Fn(i32, i32) -> f32| {
        let (at, corner) = (p / step, (p / step).floor());
        let (i, j) = (corner.x as i32, corner.y as i32);
        in_square(
            [height(i, j), height(i + 1, j), height(i, j + 1), height(i + 1, j + 1)],
            at.x - corner.x,
            at.y - corner.y,
        )
    };
    let plain = |p: Vec2| around(p, CELL, &|i, j| PLAIN_CORNERS.get(i, j));
    let square = (p / CELL).floor().as_ivec2();
    if fine && is_downtown(square) {
        around(p, FINE, &|i, j| FINE_CORNERS.get(i, j))
    } else if fine && let Some(patch) = world::patches().find(|patch| patch.has(square)) {
        around(p, FINE, &|i, j| {
            patch
                .get(i, j)
                .unwrap_or_else(|| plain(Vec2::new(i as f32, j as f32) * FINE))
        })
    } else if fine && BESIDE_TRACKS.squares.contains_key(&square) {
        around(p, FINE, &|i, j| {
            BESIDE_TRACKS
                .get(i, j)
                .unwrap_or_else(|| plain(Vec2::new(i as f32, j as f32) * FINE))
        })
    } else {
        plain(p)
    }
}

/// The side of a square of the canopy.
pub fn ground_normal(p: Vec2) -> Vec3 {
    let reach = if is_fine((p / CELL).floor().as_ivec2()) {
        FINE
    } else {
        CELL
    };
    let slope = |step: Vec2| (ground(p - step) - ground(p + step)) / (2.0 * reach);
    Vec3::new(slope(Vec2::X * reach), 1.0, slope(Vec2::Y * reach)).normalize()
}

fn round_outline(map: &mut Map, outline: Vec<[f32; 2]>) -> (&mut Tile, Vec<[f32; 2]>) {
    let (low, high) = outline
        .iter()
        .fold((Vec2::MAX, Vec2::MIN), |(l, h), &p| (l.min(p.into()), h.max(p.into())));
    (map.tiles.entry(tile_of((low + high) / 2.0)).or_default(), outline)
}

/// Finds the tile that some points belong to. A tile's own lines never leave it, so the middle
/// of the first stretch is in it.
fn in_tile(map: &mut Map, points: Vec<[f32; 2]>) -> (&mut Tile, Vec<[f32; 2]>) {
    let next = points[1.min(points.len() - 1)];
    let middle = (Vec2::from(points[0]) + Vec2::from(next)) / 2.0;
    (map.tiles.entry(tile_of(middle)).or_default(), points)
}

fn parse(texts: &[&str]) -> Map {
    let mut map = Map::default();
    let mut source = 0;
    for (text, line) in texts
        .iter()
        .flat_map(|text| text.lines().map(move |line| (text, line)))
        .filter(|(_, line)| !line.starts_with('#'))
    {
        let words: Vec<&str> = line.split(' ').collect();
        let number = |i: usize| {
            words[i]
                .parse::<f32>()
                .unwrap_or_else(|_| panic!("bad number in: {line}"))
        };
        let points = |from: usize| {
            (from..words.len() - 1)
                .step_by(2)
                .map(|i| [number(i), number(i + 1)])
                .collect::<Vec<_>>()
        };
        match words[0] {
            "building" => {
                let mut plan = points(4);
                world::parcels::cherry_st_596::fit_neighbor(&mut plan);
                let (tile, outline) = round_outline(&mut map, plan);
                let kind = match words[3] {
                    "house" => Kind::House,
                    "hipped" => Kind::Hipped,
                    "tower" => Kind::Tower,
                    "church" => Kind::Church,
                    "dome" => Kind::Dome,
                    _ => Kind::Flat,
                };
                tile.buildings.push(MapBuilding {
                    source,
                    outline,
                    height: number(1),
                    rise: number(2),
                    kind,
                });
                source += 1;
            }
            "area" => {
                let ground = match words[1] {
                    "paved" => Ground::Paved,
                    "water" => Ground::Water,
                    "wood" => Ground::Wood,
                    "park" => Ground::Park,
                    "dirt" => Ground::Dirt,
                    "lot" => Ground::Lot,
                    "pool" => Ground::Pool,
                    _ => Ground::Grass,
                };
                let (tile, outline) = round_outline(&mut map, points(2));
                tile.areas.push((ground, outline));
            }
            "road" => {
                let (tile, points) = in_tile(&mut map, points(4));
                tile.roads.push(Road {
                    width: number(1),
                    lanes: Lanes::from_code(number(2)),
                    sidewalks: number(3) > 0.0,
                    points,
                });
            }
            // tools/ground.py gives these their heights, in a file of their own.
            "bridge" if text.starts_with("# Macon") => {}
            "bridge" => {
                let line: Vec<Vec3> = (4..words.len() - 2)
                    .step_by(3)
                    .map(|i| Vec3::new(number(i), number(i + 1) + GROUND_Y, number(i + 2)))
                    .collect();
                let (low, high) = line
                    .iter()
                    .fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(p.xz()), h.max(p.xz())));
                let deck = match words[1] {
                    "road" => Deck::Road,
                    "path" => Deck::Path,
                    "rail" => Deck::Rail,
                    _ => Deck::Bare,
                };
                let width = number(2);
                map.bridges.push(Bridge {
                    deck,
                    width,
                    lanes: Lanes::from_code(number(3)),
                    line,
                    bounds: [low - width, high + width],
                });
            }
            "pier" => map.piers.push(Pier {
                width: number(1),
                heading: number(2),
                top: Vec3::new(number(3), number(4) + GROUND_Y, number(5)),
            }),
            "path" => {
                let (tile, points) = in_tile(&mut map, points(2));
                tile.paths.push((number(1), points));
            }
            "crossing" => {
                let style = match words[1] {
                    "ladder" => Crossing::Ladder,
                    "brick" => Crossing::Brick,
                    _ => Crossing::Lines,
                };
                let (tile, points) = in_tile(&mut map, points(2));
                tile.crossings.push((style, points));
            }
            "surface" => {
                let mat = Mat::paving(words[1]).unwrap_or_else(|| panic!("unknown surface: {line}"));
                let (tile, outline) = round_outline(&mut map, points(3));
                tile.surfaces.push((mat, number(2) as i32, outline));
            }
            "stripe" => {
                let mat = Mat::paving(words[1]).unwrap_or_else(|| panic!("unknown paint: {line}"));
                let (tile, points) = in_tile(&mut map, points(3));
                tile.stripes.push((mat, number(2), points));
            }
            "rail" => {
                let (tile, points) = in_tile(&mut map, points(1));
                tile.rails.push(points);
            }
            "lamp" => {
                let (tile, points) = in_tile(&mut map, points(1));
                tile.lamps.extend(points);
            }
            "car" => {
                let (tile, points) = in_tile(&mut map, points(2));
                tile.cars.push((points[0], number(1)));
            }
            "hydrant" => {
                let (tile, points) = in_tile(&mut map, points(2));
                tile.hydrants.push(Hydrant {
                    at: points[0],
                    works: number(1) > 0.0,
                });
            }
            "tower" => {
                // Filed where the mast stands: what follows its place is where its wires come down.
                let mut points = points(7);
                let held = points.split_off(1);
                let (tile, points) = in_tile(&mut map, points);
                let kind = match words[1] {
                    "guyed" => Mast::Guyed,
                    "lattice" => Mast::Lattice,
                    "roof" => Mast::Roof,
                    _ => Mast::Mono,
                };
                let light = match words[5] {
                    "red" => Light::Red,
                    "white" => Light::White,
                    "dual" => Light::Dual,
                    "none" => Light::Unlit,
                    _ => Light::Unknown,
                };
                tile.towers.push(Tower {
                    at: points[0],
                    kind,
                    seen: words[2] == "seen",
                    height: number(3),
                    light,
                    painted: words[6] == "paint",
                    anchors: held.first_chunk::<3>().copied(),
                    yard: false,
                });
            }
            "support" => {
                let (tile, points) = in_tile(&mut map, points(6));
                let kind = match words[1] {
                    "lattice" => Pylon::Lattice,
                    "hframe" => Pylon::HFrame,
                    "three" => Pylon::Three,
                    _ => Pylon::Pole,
                };
                tile.supports.push(Support {
                    at: points[0],
                    kind,
                    heading: number(3),
                    height: number(4),
                });
            }
            // A span belongs to the tile of its middle, and is not cut.
            "span" => {
                let ends = [[number(2), number(3)], [number(4), number(5)]];
                let (tile, _) = round_outline(&mut map, ends.to_vec());
                tile.spans.push(Span {
                    ends,
                    low: number(6),
                    clear: number(8),
                });
            }
            // add_power cuts these up.
            "substation" => {}
            "tree" => {
                let (tile, points) = in_tile(&mut map, points(3));
                tile.trees.push(Tree {
                    at: points[0],
                    radius: number(1),
                    height: number(2),
                });
            }
            other => panic!("unknown map line: {other}"),
        }
    }
    map
}

/// How far `p` is from the line from `a` to `b`.
pub fn distance_to_line(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + (b - a) * t)
}

/// Whether any of the points of a line, drawn `width` wide, cover `p`.
pub fn over(p: Vec2, points: &[[f32; 2]], width: f32) -> bool {
    points
        .windows(2)
        .any(|pair| distance_to_line(p, pair[0].into(), pair[1].into()) < width / 2.0)
}

/// Whether a road, path or railway passes within `margin` of `p`.
pub fn on_way(p: Vec2, margin: f32) -> bool {
    way_on(&MAP, p, margin)
}

fn way_on(map: &Map, p: Vec2, margin: f32) -> bool {
    around(tile_of(p)).map(|tile| map.tile(tile)).any(|tile| {
        tile.roads
            .iter()
            .any(|road| over(p, &road.points, road.width + 2.0 * margin))
            || tile
                .paths
                .iter()
                .any(|(width, points)| over(p, points, width + 2.0 * margin))
            || tile.rails.iter().any(|points| over(p, points, 3.0 + 2.0 * margin))
    })
}

pub fn toward_road(p: Vec2) -> Vec2 {
    let tiles = || around(tile_of(p)).map(|tile| MAP.tile(tile));
    let kerbs = tiles()
        .flat_map(|tile| &tile.surfaces)
        .filter(|(mat, ..)| *mat == Mat::Asphalt)
        .map(|(.., outline)| outline.iter().chain(outline.first()).copied().collect::<Vec<_>>());
    let lines = tiles()
        .flat_map(|tile| &tile.roads)
        .map(|road| road.points.clone())
        .chain(kerbs);
    let nearest = |line: Vec<[f32; 2]>| {
        let point = |pair: &[[f32; 2]]| {
            let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
            a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0)
        };
        line.windows(2)
            .map(point)
            .min_by(|a, b| p.distance_squared(*a).total_cmp(&p.distance_squared(*b)))
    };
    let road = lines
        .filter_map(nearest)
        .min_by(|a, b| p.distance_squared(*a).total_cmp(&p.distance_squared(*b)));
    road.and_then(|road| (road - p).try_normalize()).unwrap_or(Vec2::X)
}

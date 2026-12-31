//! Building, paving, vegetation and sign primitives in parcel coordinates.
use crate::types::*;
use std::collections::HashMap;
#[path = "../../../../shared/utilities/street_devices.rs"]
pub(crate) mod devices;
pub mod layers;
pub mod network;
#[path = "../../../../shared/railroads/track.rs"]
pub mod railroads;
pub mod region;
pub mod roads;
#[path = "../../../../shared/lighting/street_lights.rs"]
pub(crate) mod street_lights;
use std::{
    f32::consts::PI,
    sync::{LazyLock, OnceLock},
};

use crate::{
    GROUND_Y,
    batch::{Batch, contains, cut_to_grid, edges, outward, triangulate},
    fronts::{self, Street, StreetFront, Top, Windows},
    map::{self, Kind, MAP, MapBuilding},
};

#[path = "world/mod.rs"]
pub mod world;
use world::{
    outlines::*,
    parcels::{self, mule_barn_and_florist::CORNER_END},
};

/// Corners of an outline, as `[x, z]` in metres, with a positive shoelace area.
pub type Outline = &'static [[f32; 2]];

/// The top of the lab and of the recess beside it. The shop's upper floor starts here.
const LAB_TOP: f32 = 3.16;
/// The far side of the open recess next to the lab, in world x. The lab's windows look
/// into the recess, and through its open front to the plaza.
pub const RECESS_X: f32 = 5.4;
/// Height of the corner building's street level, above its floor.
const UPSTAIRS: f32 = 3.16;

/// Windows further than this from the plaza are drawn flat.
const DETAIL_RADIUS: f32 = 150.0;

/// A spot on the ground.
pub fn on_ground([x, z]: [f32; 2]) -> Vec3 {
    Vec3::new(x, map::ground(Vec2::new(x, z)), z)
}

/// Whether a wall that faces `out` is one of the row's fronts on the plaza.
fn faces_plaza(out: Vec3) -> bool {
    out.x > 0.5 && out.z > 0.3
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mat {
    Lawn,
    Dirt,
    Water,
    Steel,
    FreshLeaf,
    OrangeLeaf,
    RedLeaf,
    DarkLeaf,
    Bark,
    Concrete,
    Asphalt,
    Paver,
    RedPaver,
    Mulch,
    WhitePaint,
    YellowPaint,
    RedBrick,
    TanBrick,
    Cream,
    Charcoal,
    Stone,
    TowerWall,
    Trim,
    Roof,
    Slate,
    Terracotta,
    Navy,
    Copper,
    Cobble,
    Green,
    Orange,
    Yellow,
    Glass,
    LitGlass,
    SignGlow,
    Metal,
    Purple,
    RedCloth,
    DarkCloth,
    Buff,
    Maroon,
    Lemon,
    GreyBrick,
    Olive,
    PaleBlue,
    PaintGrey,
    Ivy,
    Sage,
    Rose,
    Gold,
    Coral,
    Plum,
    Teal,
    BlueCloth,
    OrangeBrick,
    Putty,
    Stucco,
    Shingle,
    BrownShingle,
    OakFloor,
    Pine,
    Butter,
    Sunny,
    ClearGlass,
    WhiteCar,
    SilverCar,
    BlueCar,
    BlackCar,
    Rubber,
    TailLight,
    RedLight,
    GreenLight,
    /// The heads of street lamps, and of nothing else, so that they can go on and off by themselves.
    LampWhite,
    LampOrange,
    LampGas,
    /// As `SignGlow` and as `LitGlass`, for lamps in the open: on posts in yards, parks and car parks. A lantern at a door stays lit.
    LampPale,
    LampWarm,
    /// As `LitGlass`, for the windows of a house as one sees them from the street, and as `SignGlow`, for signs outside. They go on and off with the
    /// day. What is in a room is a lamp and stays lit, so it is never one of these.
    LitWindow,
    LitSign,
    /// White, to be tinted with any colour: see `world/art.rs`.
    Paint,
    /// From photos, with relief: see `surfaces.rs`.
    RealPaving,
    RealRubble,
    RealRock,
    RealBark,
    RealGrass,
    RealLitter,
    RealLeaves,
    RealConcrete,
    RealWater,
    RealFall,
    RealWalk,
    RealGranite,
}

impl Mat {
    /// A surface or paint by its name in `world/streets`.
    pub fn paving(name: &str) -> Option<Self> {
        use Mat::*;
        let known = [
            Asphalt,
            Concrete,
            RedPaver,
            Terracotta,
            Lawn,
            Mulch,
            Water,
            Green,
            WhitePaint,
            YellowPaint,
        ];
        known.into_iter().find(|mat| format!("{mat:?}") == name)
    }

    /// Base colour, roughness, and how strongly it glows.
    pub fn look(self) -> ([f32; 3], f32, f32) {
        use Mat::*;
        match self {
            Lawn => ([0.13, 0.20, 0.08], 0.90, 0.0),
            Dirt => ([0.30, 0.22, 0.15], 0.94, 0.0),
            Water => ([0.03, 0.06, 0.09], 0.08, 0.0),
            Steel => ([0.40, 0.38, 0.36], 0.36, 0.0),
            FreshLeaf => ([0.20, 0.33, 0.08], 0.72, 0.0),
            OrangeLeaf => ([0.50, 0.25, 0.06], 0.74, 0.0),
            RedLeaf => ([0.42, 0.08, 0.04], 0.74, 0.0),
            DarkLeaf => ([0.05, 0.16, 0.07], 0.68, 0.0),
            Bark => ([0.12, 0.08, 0.05], 0.92, 0.0),
            Concrete => ([0.36, 0.35, 0.33], 0.86, 0.0),
            Asphalt => ([0.13, 0.135, 0.145], 0.84, 0.0),
            Paver => ([0.50, 0.42, 0.33], 0.85, 0.0),
            RedPaver => ([0.42, 0.19, 0.13], 0.84, 0.0),
            Mulch => ([0.20, 0.11, 0.06], 0.93, 0.0),
            WhitePaint => ([0.75, 0.75, 0.72], 0.62, 0.0),
            YellowPaint => ([0.70, 0.50, 0.10], 0.62, 0.0),
            RedBrick => ([0.44, 0.17, 0.11], 0.88, 0.0),
            TanBrick => ([0.46, 0.35, 0.24], 0.88, 0.0),
            Cream => ([0.60, 0.53, 0.40], 0.72, 0.0),
            Charcoal => ([0.09, 0.10, 0.12], 0.72, 0.0),
            Stone => ([0.62, 0.61, 0.58], 0.78, 0.0),
            TowerWall => ([0.42, 0.42, 0.43], 0.58, 0.0),
            Trim => ([0.82, 0.81, 0.77], 0.56, 0.0),
            Roof => ([0.66, 0.68, 0.71], 0.82, 0.0),
            Slate => ([0.22, 0.31, 0.38], 0.56, 0.0),
            Glass => ([0.03, 0.04, 0.06], 0.12, 0.0),
            LitGlass | LitWindow | LampWarm => ([1.0, 0.72, 0.40], 0.45, 1.3),
            SignGlow | LitSign | LampPale => ([1.0, 0.92, 0.75], 0.45, 3.0),
            Metal => ([0.07, 0.07, 0.08], 0.42, 0.0),
            Purple => ([0.42, 0.13, 0.40], 0.75, 0.0),
            Terracotta => ([0.56, 0.22, 0.15], 0.86, 0.0),
            Navy => ([0.09, 0.15, 0.20], 0.55, 0.0),
            Copper => ([0.28, 0.47, 0.41], 0.62, 0.0),
            Cobble => ([0.33, 0.31, 0.30], 0.88, 0.0),
            Green => ([0.30, 0.52, 0.20], 0.65, 0.0),
            Orange => ([0.80, 0.42, 0.12], 0.64, 0.0),
            Yellow => ([0.80, 0.60, 0.08], 0.58, 0.0),
            RedCloth => ([0.75, 0.12, 0.08], 0.85, 0.0),
            DarkCloth => ([0.08, 0.10, 0.16], 0.85, 0.0),
            Buff => ([0.56, 0.46, 0.38], 0.86, 0.0),
            Maroon => ([0.33, 0.09, 0.07], 0.86, 0.0),
            Lemon => ([0.66, 0.50, 0.25], 0.74, 0.0),
            GreyBrick => ([0.54, 0.52, 0.42], 0.88, 0.0),
            Olive => ([0.36, 0.34, 0.20], 0.72, 0.0),
            PaleBlue => ([0.47, 0.57, 0.64], 0.72, 0.0),
            PaintGrey => ([0.38, 0.39, 0.41], 0.72, 0.0),
            Ivy => ([0.08, 0.20, 0.14], 0.68, 0.0),
            Sage => ([0.48, 0.55, 0.45], 0.74, 0.0),
            Rose => ([0.68, 0.46, 0.43], 0.76, 0.0),
            Gold => ([0.68, 0.47, 0.16], 0.52, 0.0),
            Coral => ([0.66, 0.28, 0.15], 0.84, 0.0),
            Plum => ([0.29, 0.09, 0.15], 0.76, 0.0),
            Teal => ([0.22, 0.42, 0.42], 0.74, 0.0),
            BlueCloth => ([0.06, 0.20, 0.42], 0.85, 0.0),
            OrangeBrick => ([0.50, 0.21, 0.12], 0.88, 0.0),
            Putty => ([0.66, 0.63, 0.54], 0.74, 0.0),
            Stucco => ([0.56, 0.53, 0.45], 0.82, 0.0),
            Shingle => ([0.19, 0.20, 0.205], 0.88, 0.0),
            BrownShingle => ([0.21, 0.17, 0.15], 0.88, 0.0),
            OakFloor => ([0.30, 0.15, 0.08], 0.72, 0.0),
            Pine => ([0.38, 0.23, 0.11], 0.68, 0.0),
            Butter => ([0.78, 0.71, 0.48], 0.72, 0.0),
            Sunny => ([0.84, 0.72, 0.17], 0.72, 0.0),

            ClearGlass => ([0.60, 0.70, 0.76], 0.1, 0.0),
            WhiteCar => ([0.80, 0.80, 0.80], 0.3, 0.0),
            SilverCar => ([0.40, 0.42, 0.45], 0.3, 0.0),
            BlueCar => ([0.07, 0.12, 0.28], 0.3, 0.0),
            BlackCar => ([0.03, 0.03, 0.035], 0.3, 0.0),
            Rubber => ([0.02, 0.02, 0.02], 1.0, 0.0),
            TailLight => ([0.35, 0.02, 0.02], 0.4, 0.0),
            RedLight => ([1.0, 0.08, 0.04], 0.5, 6.0),
            GreenLight => ([0.10, 1.0, 0.45], 0.5, 6.0),
            LampWhite => ([1.0, 0.96, 0.88], 0.5, 3.0),
            LampOrange => ([1.0, 0.62, 0.24], 0.5, 3.0),
            LampGas => ([1.0, 0.68, 0.34], 0.5, 1.6),
            Paint => ([1.0, 1.0, 1.0], 0.9, 0.0),
            // The mean colours of the pictures, which a test checks.
            RealPaving => ([0.44, 0.32, 0.285], 0.75, 0.0),
            RealRubble => ([0.42, 0.40, 0.40], 0.9, 0.0),
            RealRock => ([0.36, 0.38, 0.45], 0.85, 0.0),
            RealBark => ([0.285, 0.17, 0.12], 0.95, 0.0),
            RealGrass => ([0.365, 0.37, 0.33], 0.95, 0.0),
            RealLitter => ([0.45, 0.375, 0.33], 0.9, 0.0),
            RealLeaves => ([0.325, 0.335, 0.315], 0.55, 0.0),
            RealConcrete => ([0.435, 0.38, 0.33], 0.9, 0.0),
            RealWalk => ([0.41, 0.405, 0.41], 0.8, 0.0),
            RealGranite => ([0.55, 0.54, 0.545], 0.85, 0.0),
            RealWater => ([0.10, 0.12, 0.11], 0.08, 0.0),
            RealFall => ([0.50, 0.55, 0.57], 0.3, 0.0),
        }
    }
}

/// The dressing of the street side of a building, from the street photos.
/// Shares run from 0 at the left end to 1 at the right, as seen from the street.
struct Front<'a> {
    /// Picks the walls that have this front, by the direction they face.
    faces: fn(Vec3) -> bool,
    /// The upper floors, the stone or brick at street level, and the window surrounds.
    mat: Mat,
    base: Mat,
    trim: Mat,
    sign: &'static str,
    upper: Upper<'a>,
    /// Raised parts of the parapet: from, to, and extra height.
    parapet: &'a [(f32, f32, f32)],
    crown: Crown,
    /// Shop windows and doors at street level.
    street: &'a [(f32, f32, Opening)],
}

/// The windows on the upper floors of a front.
enum Upper<'a> {
    /// Dark bays that stand out from the wall, two storeys tall.
    Bays(u32),
    /// Sash windows, as a share along the front with a width and height.
    Sashes(&'a [f32], f32, f32),
    /// The same with round heads.
    Arched(&'a [f32], f32, f32),
    /// Nothing, or something that is drawn elsewhere.
    Plain,
    /// Tall windows boarded over at the top: the share along the front and width of each, and
    /// the height they all have.
    Boarded(&'a [(f32, f32)], f32),
}

/// What runs along the top of a front.
#[derive(Clone, Copy, PartialEq)]
enum Crown {
    None,
    /// A thin stone line.
    Line,
    /// Two stone lines with stone diamonds between them.
    Diamonds,
    /// A deep white cornice on a row of dentils.
    Cornice,
    /// A row of small brackets, built out of the wall.
    Corbels,
    /// A low gable across the whole front.
    Gable(Mat),
}

#[derive(Clone, Copy, PartialEq)]
enum Opening {
    Window,
    Door,
    /// A door under a curved white hood.
    HoodedDoor,
    /// A real gap in the wall, this high: the lab's door, or the recess.
    Gap(f32),
    /// A dark, round-headed opening.
    Arch,
    /// A shop window under an awning.
    Awning(Mat),
    /// An ordinary window with this surround, in a house or an office.
    Sash(Mat),
    /// A dark way in for cars.
    Garage,
    /// A shopfront behind pale shutters.
    Shutter,
}

struct Building<'a> {
    outline: &'a [[f32; 2]],
    height: f32,
    storeys: u32,
    wall: Mat,
    front: Option<Front<'a>>,
    /// How far above the ground its walls start. Above 0 for a tower on a larger building.
    start: f32,
}

impl Building<'_> {
    /// The height of its ground floor: the street in front of its shopfront, or else the
    /// average height of the ground along its walls.
    fn floor(&self) -> f32 {
        let front = self.front.as_ref().and_then(|front| {
            let faced = edges(self.outline).filter(|&(a, b)| (front.faces)(outward(a, b)));
            faced.max_by(|(a, b), (c, d)| a.distance(*b).total_cmp(&c.distance(*d)))
        });
        match front {
            Some((a, b)) => ground_by(a, b),
            None => average_ground(self.outline),
        }
    }
}

/// The ground just outside the middle of a wall.
fn ground_by(a: Vec3, b: Vec3) -> f32 {
    let at = (a + b) / 2.0 + outward(a, b) * 0.5;
    map::ground(Vec2::new(at.x, at.z))
}

/// The average height of the ground along the walls of an outline.
pub fn average_ground(outline: &[[f32; 2]]) -> f32 {
    let (sum, length) = edges(outline).fold((0.0, 0.0), |(sum, length), (a, b)| {
        (sum + ground_by(a, b) * a.distance(b), length + a.distance(b))
    });
    sum / length
}

/// The height at which the walls of a raised part start: the roof that it stands on, and the lowest of them if there are several.
/// The import tool averages the ground in another way, so by its number a part could hover.
pub fn foot_of_part(part: &MapBuilding) -> f32 {
    let floor = average_ground(&part.outline);
    let top = floor + part.height;
    let below: Vec<(&MapBuilding, f32)> = map::around(map::tile_of(part.outline[0].into()))
        .flat_map(|tile| &MAP.tile(tile).buildings)
        .filter(|b| !std::ptr::eq(*b, part) && overlap(bounds(&b.outline), bounds(&part.outline)))
        .map(|b| (b, average_ground(&b.outline) + b.height))
        .filter(|(_, roof)| *roof < top)
        .collect();
    let roof_at = |p: Vec2| {
        below
            .iter()
            .filter(|(b, _)| contains(&b.outline, p))
            .map(|(_, roof)| *roof)
            .reduce(f32::max)
    };
    // The sheet of a roof lies 2 cm below the top of its walls.
    under_walls(&part.outline)
        .into_iter()
        .filter_map(roof_at)
        .reduce(f32::min)
        .map_or(floor + part.rise, |roof| roof - 0.02)
}

/// Places just inside the walls of an outline, 2 metres apart at most.
fn under_walls(outline: &[[f32; 2]]) -> Vec<Vec2> {
    let along = edges(outline).flat_map(|(a, b)| {
        let count = (a.distance(b) / 2.0).ceil().max(1.0) as usize;
        (0..count).map(move |i| (a.lerp(b, (i as f32 + 0.5) / count as f32) - outward(a, b) * 0.7).xz())
    });
    along.filter(|p| contains(outline, *p)).collect()
}

fn rect(x0: f32, z0: f32, x1: f32, z1: f32) -> [[f32; 2]; 4] {
    [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// A rectangle centred on `at` and turned by `heading` degrees.
fn turned(at: [f32; 2], heading: f32, width: f32, length: f32) -> [[f32; 2]; 4] {
    let (s, c) = heading.to_radians().sin_cos();
    rect(-width / 2.0, -length / 2.0, width / 2.0, length / 2.0)
        .map(|[x, z]| [at[0] + x * c + z * s, at[1] - x * s + z * c])
}

/// Whether the ground round a place is drawn as finely as it ever is: in small steps downtown, and in plain squares
/// elsewhere.
fn finest(fine: bool, p: [f32; 2]) -> bool {
    fine || !map::is_fine((Vec2::from(p) / map::CELL).floor().as_ivec2())
}

/// Something for each tile of the map, worked out when it is first asked for.
struct PerTile<T>(LazyLock<Vec<OnceLock<T>>>);

impl<T> PerTile<T> {
    const fn new() -> Self {
        Self(LazyLock::new(|| {
            (0..4 * map::TILES * map::TILES).map(|_| OnceLock::new()).collect()
        }))
    }

    /// None is off the map.
    fn get(&self, tile: IVec2, make: impl FnOnce() -> T) -> Option<&T> {
        let at = tile + map::TILES;
        let inside = at.cmpge(IVec2::ZERO).all() && at.cmplt(IVec2::splat(2 * map::TILES)).all();
        let make = || make();
        inside.then(|| self.0[(at.y * 2 * map::TILES + at.x) as usize].get_or_init(make))
    }
}

/// Things on the ground of a tile with the box round each, and which of them are near each small square of the map.
pub(crate) struct Near<T> {
    items: Vec<([f32; 4], T)>,
    /// The box round all of them. Most tiles that are asked have nothing near the place.
    whole: [f32; 4],
    squares: HashMap<IVec2, Vec<u32>>,
}

impl<T> Near<T> {}

/// All of them, with their boxes.
impl<'a, T> IntoIterator for &'a Near<T> {
    type Item = &'a ([f32; 4], T);
    type IntoIter = std::slice::Iter<'a, ([f32; 4], T)>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}
/// A number from 0 to 1 that is always the same for a place.
pub fn chance(at: IVec2, salt: u32) -> f32 {
    let mut n = (at.x as u32).wrapping_mul(0x9E37_79B1)
        ^ (at.y as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}

fn bounds(outline: &[[f32; 2]]) -> [f32; 4] {
    outline.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
        [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]
    })
}

fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// The grid can repeat corners. Three entries can still be a line, which would be kept
/// on both sides of every cut sharing that edge. Keep even very small real triangles.
fn has_area(piece: &[Vec2]) -> bool {
    if piece.len() < 3 {
        return false;
    }
    let a = piece[0];
    let Some(&b) = piece.iter().find(|&&p| p != a) else {
        return false;
    };
    piece.iter().any(|&p| (b - a).perp_dot(p - a) != 0.0)
}

/// What is left of a convex piece without the part that is in a convex hole, as convex pieces that wind the same way.
fn cut_out(piece: &[Vec2], hole: &[[f32; 2]]) -> Vec<Vec<Vec2>> {
    if !has_area(piece) {
        return Vec::new();
    }
    let middle = hole.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / hole.len() as f32;
    let (mut rest, mut left) = (piece.to_vec(), Vec::new());
    for (i, &a) in hole.iter().enumerate() {
        let (a, b) = (Vec2::from(a), Vec2::from(hole[(i + 1) % hole.len()]));
        let across = (b - a).perp() * (b - a).perp().dot(middle - a).signum();
        let half = |keep: f32| {
            let depth = |p: Vec2| across.dot(p - a) * keep;
            let mut half = Vec::new();
            for (k, &p) in rest.iter().enumerate() {
                let q = rest[(k + 1) % rest.len()];
                if depth(p) >= 0.0 {
                    half.push(p);
                }
                if depth(p) * depth(q) < 0.0 {
                    half.push(p.lerp(q, depth(p) / (depth(p) - depth(q))));
                }
            }
            half
        };
        let (outer, inner) = (half(-1.0), half(1.0));
        // No intersection with the hole. Do not split the piece along extensions of its edges.
        if !has_area(&inner) {
            return vec![piece.to_vec()];
        }
        if has_area(&outer) {
            left.push(outer);
        }
        rest = inner;
    }
    left
}

type GroundCut<'a> = ([f32; 4], &'a [[f32; 2]]);

fn piece_bounds(piece: &[Vec2]) -> [f32; 4] {
    let (low, high) = piece
        .iter()
        .fold((piece[0], piece[0]), |(a, b), &p| (a.min(p), b.max(p)));
    [low.x, low.y, high.x, high.y]
}

/// Most metre-wide pieces reach no openings. Only allocate for an overlapping cut,
/// then check each smaller piece against the remaining openings.
fn around_cellars(piece: &[Vec2], holes: &[GroundCut<'_>], draw: &mut impl FnMut(&[Vec2])) {
    if !has_area(piece) {
        return;
    }
    if !holes.is_empty() {
        let area = piece_bounds(piece);
        for (i, &(bounds, hole)) in holes.iter().enumerate() {
            if overlap(area, bounds) {
                for part in cut_out(piece, hole) {
                    around_cellars(&part, &holes[i + 1..], draw);
                }
                return;
            }
        }
    }
    draw(piece);
}

/// Whether `p` is within `margin` of a box.
fn near_box(b: &[f32; 4], p: Vec2, margin: f32) -> bool {
    p.x > b[0] - margin && p.x < b[2] + margin && p.y > b[1] - margin && p.y < b[3] + margin
}

type Batches = HashMap<(IVec2, Mat), Batch>;

/// Optional parcel meshes. Street recipes and shared instances draw normally.
#[derive(Default)]
struct Appearance {
    artwork: Batches,
    signage: Batches,
}

#[derive(Default)]
pub struct Scene {
    gameplay: crate::gameplay::Gameplay,
    appearance: Option<Box<Appearance>>,
    batches: Batches,
    model: Option<&'static str>,
    counters: HashMap<&'static str, usize>,
    instances: Vec<(String, &'static str, Batches)>,
    chunk: IVec2,
    seed: u32,
    /// Whether everything goes into one tile's batches, wherever it is.
    one_tile: bool,
    /// The height of the ground floor of the building in hand.
    floor: f32,
    /// Whether the ground is drawn in small steps where it has them, rather than in plain squares.
    fine: bool,
    dark: Batch,
    dark_solid: Batch,
    dark_count: usize,
}

impl Scene {
    /// The outermost layer owns nested calls, including letters on painted murals.
    fn decorate(&mut self, layer: fn(&mut Appearance) -> &mut Batches, draw: impl FnOnce(&mut Self)) {
        let Some(mut layers) = self.appearance.take() else {
            return draw(self);
        };
        std::mem::swap(&mut self.batches, layer(&mut layers));
        draw(self);
        std::mem::swap(&mut self.batches, layer(&mut layers));
        self.appearance = Some(layers);
    }

    fn artwork(&mut self, draw: impl FnOnce(&mut Self)) {
        self.decorate(|a| &mut a.artwork, draw);
    }

    fn signage(&mut self, draw: impl FnOnce(&mut Self)) {
        self.decorate(|a| &mut a.signage, draw);
    }

    /// Puts what follows into the square of ground round `at`.
    fn go_to(&mut self, at: [f32; 2]) {
        if !self.one_tile {
            self.chunk = map::tile_of(at.into());
        }
    }

    pub(crate) fn shared_model(&mut self, model: &'static str) {
        assert!(self.model.replace(model).is_none(), "one model per instance");
    }

    /// Give each placement its own local pivot, model ID and selectable node.
    pub(crate) fn instance(&mut self, family: &'static str, draw: impl FnOnce(&mut Scene)) {
        let count = self.counters.entry(family).or_default();
        *count += 1;
        let id = format!("{family}-{count:02}");
        self.named_instance(id, draw);
    }

    /// Survey placements have a stable ID independent of the family counters.
    fn named_instance(&mut self, id: String, draw: impl FnOnce(&mut Scene)) {
        let mut object = Scene {
            fine: self.fine,
            one_tile: self.one_tile,
            ..Scene::default()
        };
        draw(&mut object);
        let model = object.model.expect("shared model ID");
        assert!(object.instances.is_empty(), "nested placement in {id}");
        self.instances.push((id, model, object.batches));
    }

    /// Register a complete object drawn by an exterior-only recipe.
    fn place(&mut self, family: &'static str, model: &'static str, draw: impl FnOnce(&mut Scene)) {
        self.instance(family, |s| {
            s.shared_model(model);
            draw(s);
        });
    }

    pub(crate) fn mat(&mut self, mat: Mat) -> &mut Batch {
        self.batches.entry((self.chunk, mat)).or_default()
    }

    /// A number from 0 to 1, the same sequence on each run.
    fn random(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    /// A marking or surface that follows the ground. Each layer is a centimetre above the
    /// last, so none of them fight. The top layer stays below the lab's floor. The map's layers are below 0, so
    /// the hand-dressed corner covers them.
    fn paint(&mut self, mat: Mat, outline: &[[f32; 2]], layer: i32) {
        let lift = Vec3::Y * layer as f32 * 0.01;
        let fine = self.fine;
        let batch = self.mat(mat);
        let mut known = HashMap::default();
        let area = bounds(outline);
        let cellars: Vec<_> = world::cellars()
            .iter()
            .map(|cellar| (bounds(&cellar.0), cellar))
            .filter(|(rect, cellar)| overlap(*rect, area) && finest(fine, cellar.0[0]))
            .map(|(rect, cellar)| (rect, cellar.0.as_slice()))
            .collect();
        let mut nearby = Vec::new();
        for corners in triangulate(outline) {
            // Clockwise on the plan is upwards.
            let mut lay_flat = |piece: &[Vec2]| {
                batch.shared_fan(&mut known, piece.iter().rev().copied(), |p| {
                    (
                        Vec3::new(p.x, map::ground_as(p, fine), p.y) + lift,
                        map::ground_normal(p),
                    )
                });
            };
            cut_to_grid(corners.map(|i| outline[i].into()), map::CELL, |piece| {
                let middle = piece.iter().sum::<Vec2>() / piece.len() as f32;
                if fine && map::is_fine((middle / map::CELL).floor().as_ivec2()) {
                    // A paved area at Poplar spans dozens of cuts. Narrow the list once
                    // per 5 m piece before splitting it along the 1 m grid.
                    if !cellars.is_empty() {
                        let area = piece_bounds(piece);
                        nearby.clear();
                        nearby.extend(cellars.iter().copied().filter(|(rect, _)| overlap(*rect, area)));
                    }
                    for i in 2..piece.len() {
                        cut_to_grid([piece[0], piece[i - 1], piece[i]], map::FINE, |part| {
                            around_cellars(part, &nearby, &mut lay_flat)
                        });
                    }
                } else {
                    around_cellars(piece, &cellars, &mut lay_flat);
                }
            });
        }
    }

    fn map_building(&mut self, b: &MapBuilding, wall: Mat) {
        let known = if b.kind == Kind::Tower {
            None
        } else {
            fronts::of(&b.outline).first().copied()
        };
        let slates = known.map_or(Mat::Slate, |front| front.roof.mat());
        self.building(&Building {
            outline: &b.outline,
            height: b.height,
            storeys: known.map_or((b.height / 3.5).round().max(1.0) as u32, |front| front.storeys),
            wall,
            front: None,
            start: if b.kind == Kind::Tower {
                (foot_of_part(b) - average_ground(&b.outline)).max(0.01)
            } else {
                0.0
            },
        });
        let middle = corners_middle(&b.outline);
        let top = self.floor + b.height;
        match b.kind {
            Kind::Flat | Kind::Tower => {}
            Kind::House => ridge_roof(self.mat(slates), &b.outline, top, b.rise),
            Kind::Hipped => hipped_roof(self.mat(slates), &b.outline, top, b.rise),
            Kind::Church => {
                ridge_roof(self.mat(Mat::Slate), &b.outline, top, b.rise);
                self.mat(Mat::Stone).block(
                    middle + Vec3::Y * (top + 7.0 - b.height / 2.0),
                    Vec3::X,
                    Vec3::new(5.0, b.height + 14.0, 5.0),
                );
                self.spire(middle + Vec3::Y * (top + 7.0), 5.0, 15.0);
            }
            // The City Auditorium's great copper dome.
            Kind::Dome => self.dome(middle + Vec3::Y * (top - 1.0), 18.0),
        }
    }

    fn building(&mut self, b: &Building) {
        if b.start == 0.0 {
            self.gameplay.solids.push(b.outline.to_vec());
        }
        self.floor = b.floor();
        let top = self.floor + b.height;
        // The walls go down into the ground, however it slopes.
        let foot = edges(b.outline)
            .map(|(a, _)| map::ground(Vec2::new(a.x, a.z)))
            .fold(self.floor, f32::min)
            - 1.0;
        let foot = if b.start > 0.0 { self.floor + b.start } else { foot };
        // A part that stands on a roof has no windows in the walls below that, which are another building's.
        let lowest = if b.start > 0.0 { foot + 1.2 } else { f32::NEG_INFINITY };
        let corner = b.outline == CORNER;
        // Seal the main building shell top and bottom; roof sits flush with wall tops.
        self.mat(Mat::Roof).sheet(b.outline, top, true);
        self.mat(b.wall).sheet(b.outline, foot, false);

        let detailed = Vec2::from(b.outline[0]).distance(map::CENTRE) < DETAIL_RADIUS;
        let storey = if corner {
            (b.height - UPSTAIRS) / 2.0
        } else {
            b.height / b.storeys as f32
        };
        let known = if b.start > 0.0 {
            Vec::new()
        } else {
            fronts::of(b.outline)
        };
        for (a, z) in edges(b.outline) {
            let (length, out) = (a.distance(z), outward(a, z));
            // Right, as seen from the street.
            let right = Vec3::Y.cross(out);
            let middle = (a + z) / 2.0;
            let probe = middle + out * 0.6;
            // How high the neighbour hides this wall.
            let hidden = neighbour_height(b.outline, Vec2::new(probe.x, probe.z));
            self.mat(b.wall).quad(
                [
                    a + Vec3::Y * foot,
                    z + Vec3::Y * foot,
                    z + Vec3::Y * top,
                    a + Vec3::Y * top,
                ],
                out,
            );
            if hidden >= top || length < 1.0 {
                continue;
            }
            if detailed || length > 6.0 {
                self.mat(Mat::Trim).block(
                    middle + out * 0.1 + Vec3::Y * (top - 0.2),
                    right,
                    Vec3::new(length + 0.2, 0.45, 0.34),
                );
            }

            if let Some(front) = b.front.as_ref().filter(|front| (front.faces)(out) && length > 5.0) {
                self.front(front, middle, right, out, length, b);
                continue;
            }
            // Every side but its back is on a street.
            if b.outline == VAULT && out.z < 0.5 {
                self.vault_front(middle, right, out, length);
                continue;
            }
            // The rounded corner has a bay of its own, over a shop window.
            if corner && out.x > 0.9 && length > 3.0 {
                self.bays(middle, right, out, storey);
                self.street_level(&CORNER_END, middle, right, out, length);
                continue;
            }
            // The parts of the wall that a photo shows, as distances from its middle to the right.
            let mut taken: Vec<(f32, f32)> = Vec::new();
            for front in &known {
                if let Some((from, to)) = front.span(a.xz(), z.xz()) {
                    let along = (z - a).normalize();
                    self.street_front(front, a + along * (from + to) / 2.0, right, out, to - from, top);
                    let ends = [from, to].map(|d| (a + along * d - middle).dot(right));
                    taken.push((ends[0].min(ends[1]), ends[0].max(ends[1])));
                }
            }
            let gap = 2.9;
            let count = (length / gap).floor() as usize;
            for i in 0..count {
                let aside = (i as f32 + 0.5 - count as f32 / 2.0) * length / count as f32;
                if taken.iter().any(|&(from, to)| aside > from - 0.7 && aside < to + 0.7) {
                    continue;
                }
                let along = right * aside;
                let spot = middle + along + out * 0.3;
                let earth = map::ground(Vec2::new(spot.x, spot.z));
                // Downhill, the basement has windows too.
                for floor in -8..b.storeys as i32 {
                    let y = self.floor + storey * (floor as f32 + 0.55);
                    // The florist has its own ground floor.
                    let at_street = floor < 1 && corner && out.z < -0.9;
                    if at_street
                        || y < earth + 1.0
                        || y < lowest
                        || y < hidden + 1.2
                        || y + if detailed { 1.1 } else { 0.7 } > top - 0.3
                    {
                        continue;
                    }
                    let at = middle + along + Vec3::Y * y;
                    if detailed {
                        self.window(at, right, out, 1.1, 1.7, Mat::Trim);
                    } else {
                        self.flat_window(at, right, out);
                    }
                }
            }
        }
    }

    /// A window for buildings away from the plaza: thin closed trim and glass boxes close to the wall.
    fn flat_window(&mut self, at: Vec3, right: Vec3, out: Vec3) {
        let glass = if self.random() < 0.3 {
            Mat::LitWindow
        } else {
            Mat::Glass
        };
        if matches!(glass, Mat::LitWindow) {
            self.gameplay.window(at + out * 0.05, out, [1.05, 1.25, 0.0]);
        }
        for (mat, width, height, gap) in [(Mat::Trim, 1.3, 1.5, 0.03), (glass, 1.05, 1.25, 0.05)] {
            self.mat(mat)
                .block(at + out * (gap - 0.005), right, Vec3::new(width, height, 0.01));
        }
    }

    /// A sash window in a surround of `trim`, with a stone sill. Some are lit. Wide windows
    /// are divided by an upright. Gives its glass.
    fn window(&mut self, at: Vec3, right: Vec3, out: Vec3, width: f32, height: f32, trim: Mat) -> Mat {
        let glass = if self.random() < 0.3 {
            Mat::LitWindow
        } else {
            Mat::Glass
        };
        if matches!(glass, Mat::LitWindow) {
            self.gameplay.window(at + out * 0.05, out, [width, height, 0.06]);
        }
        self.mat(trim)
            .block(at + out * 0.02, right, Vec3::new(width + 0.24, height + 0.24, 0.08));
        self.mat(glass)
            .block(at + out * 0.05, right, Vec3::new(width, height, 0.06));
        self.mat(trim)
            .block(at + out * 0.07, right, Vec3::new(width - 0.002, 0.07, 0.06));
        if width > 1.5 {
            self.mat(Mat::Metal)
                .block(at + out * 0.07, right, Vec3::new(0.12, height - 0.002, 0.07));
        }
        self.mat(Mat::Trim).block(
            at + out * 0.08 - Vec3::Y * (height / 2.0 + 0.16),
            right,
            Vec3::new(width + 0.45, 0.13, 0.2),
        );
        glass
    }

    /// A dark bay, two storeys tall, with windows on its face and sides, and a flared top.
    fn bays(&mut self, at: Vec3, right: Vec3, out: Vec3, storey: f32) {
        let upstairs = self.floor - GROUND_Y + UPSTAIRS;
        let up = |y: f32| Vec3::Y * (upstairs + y);
        let tall = 2.0 * storey - 0.6;
        self.mat(Mat::Navy)
            .block(at + out * 0.4 + up(tall / 2.0), right, Vec3::new(2.1, tall, 0.8));
        for floor in 0..2 {
            let middle = at + up(storey * (floor as f32 + 0.48));
            for side in [-0.5, 0.5] {
                let glass = if self.random() < 0.4 {
                    Mat::LitWindow
                } else {
                    Mat::Glass
                };
                self.mat(glass)
                    .block(middle + out * 0.8 + right * side, right, Vec3::new(0.82, 2.0, 0.05));
                self.mat(glass).block(
                    middle + out * 0.42 + right * side * 2.1,
                    right,
                    Vec3::new(0.05, 2.0, 0.5),
                );
                self.mat(Mat::Trim)
                    .block(middle + out * 0.83 + right * side, right, Vec3::new(0.82, 0.05, 0.04));
            }
            // A pale line under each row of windows.
            self.mat(Mat::Trim)
                .block(middle + out * 0.42 - Vec3::Y * 1.16, right, Vec3::new(2.2, 0.07, 0.88));
        }
        self.mat(Mat::Navy)
            .block(at + out * 0.45 + up(tall + 0.1), right, Vec3::new(2.4, 0.3, 1.1));
        self.mat(Mat::Trim)
            .block(at + out * 0.45 + up(tall + 0.28), right, Vec3::new(2.5, 0.07, 1.2));
    }

    /// The street side of a building: its facing, upper windows, parapet and shopfront.
    fn front(&mut self, front: &Front, middle: Vec3, right: Vec3, out: Vec3, length: f32, b: &Building) {
        let floor = self.floor;
        let up = |y: f32| Vec3::Y * (floor + y);
        let along = |share: f32| right * (share - 0.5) * length;
        let storey = if b.outline == CORNER {
            3.4
        } else {
            b.height / b.storeys as f32
        };
        if b.outline != CORNER && b.height > 3.4 {
            self.mat(front.mat).block(
                middle + out * 0.022 + up((b.height + 3.29) / 2.0),
                right,
                Vec3::new(length, b.height - 3.29, 0.1),
            );
        }
        match front.upper {
            Upper::Bays(count) => {
                for i in 0..count {
                    self.bays(middle + along((i as f32 + 0.5) / count as f32), right, out, storey);
                }
            }
            Upper::Boarded(..) | Upper::Plain => {}
            Upper::Sashes(shares, width, height) | Upper::Arched(shares, width, height) => {
                let arched = matches!(front.upper, Upper::Arched(..));
                for floor in 1..b.storeys {
                    let y = 3.3 + (b.height - 3.9) * (floor as f32 - 0.5) / (b.storeys - 1) as f32;
                    for &share in shares {
                        let at = middle + along(share) + out * 0.07 + up(y);
                        let glass = self.window(at, right, out, width, height, front.trim);
                        // A keystone and splayed end blocks over the wide windows, or a plain lintel.
                        let over = at + Vec3::Y * (height / 2.0 + 0.3);
                        if arched {
                            let head = at + Vec3::Y * (height / 2.0 - 0.002);
                            self.half_round(front.trim, head + out * 0.065, right, out, width / 2.0 + 0.14);
                            self.half_round(glass, head + out * 0.085, right, out, width / 2.0);
                        } else if width > 1.5 {
                            for x in [-0.55, 0.0, 0.55] {
                                self.mat(Mat::Trim).block(
                                    over + right * x * width + out * 0.03,
                                    right,
                                    Vec3::new(0.26, 0.42, 0.12),
                                );
                            }
                        } else {
                            self.mat(front.trim)
                                .block(over - Vec3::Y * 0.06, right, Vec3::new(width + 0.3, 0.2, 0.12));
                        }
                    }
                }
            }
        }
        if let Upper::Boarded(windows, height) = front.upper {
            for floor in 1..b.storeys {
                let y = 3.3 + (b.height - 3.9) * (floor as f32 - 0.5) / (b.storeys - 1) as f32;
                for &(share, width) in windows {
                    let at = middle + along(share) + out * 0.07 + up(y);
                    self.window(at, right, out, width, height, front.trim);
                    self.mat(Mat::Olive).block(
                        at + out * 0.1 + Vec3::Y * height * 0.28,
                        right,
                        Vec3::new(width, height * 0.42, 0.08),
                    );
                }
            }
        }
        // Raised steps of the parapet, each with a stone cap, over a stone string course.
        for &(from, to, rise) in front.parapet {
            let at = middle + along((from + to) / 2.0) - out * 0.12;
            let width = (to - from) * length;
            self.mat(front.mat)
                .block(at + up(b.height + rise / 2.0), right, Vec3::new(width, rise, 0.36));
            self.mat(Mat::Stone).block(
                at + up(b.height + rise + 0.05),
                right,
                Vec3::new(width + 0.1, 0.12, 0.46),
            );
        }
        let line = |scene: &mut Self, y: f32| {
            scene
                .mat(Mat::Trim)
                .block(middle + out * 0.1 + up(y), right, Vec3::new(length, 0.12, 0.12))
        };
        // Evenly spaced places along the front, about `gap` apart.
        let spaced = |gap: f32| {
            let count = (length / gap).round().max(1.0);
            (0..count as usize).map(move |i| right * ((i as f32 + 0.5) / count - 0.5) * length)
        };
        match front.crown {
            Crown::None => {}
            Crown::Line => line(self, b.height - 0.85),
            Crown::Diamonds => {
                line(self, b.height - 0.55);
                line(self, b.height - 1.15);
                for x in spaced(length / 6.0) {
                    let at = middle + x + out * 0.11 + up(b.height - 0.85);
                    let diag = (right + Vec3::Y).normalize();
                    let up_d = (Vec3::Y - right).normalize();
                    self.mat(Mat::Trim)
                        .tilted_block(at, diag, up_d, Vec3::new(0.24, 0.24, 0.02));
                }
            }
            Crown::Cornice => {
                self.mat(Mat::Trim).block(
                    middle + out * 0.4 + up(b.height - 0.35),
                    right,
                    Vec3::new(length + 0.7, 0.35, 0.9),
                );
                self.mat(Mat::Trim).block(
                    middle + out * 0.2 + up(b.height - 0.65),
                    right,
                    Vec3::new(length + 0.3, 0.12, 0.4),
                );
                for x in spaced(0.45) {
                    self.mat(Mat::Trim).block(
                        middle + x + out * 0.3 + up(b.height - 0.56),
                        right,
                        Vec3::new(0.2, 0.14, 0.5),
                    );
                }
            }
            Crown::Corbels => {
                self.mat(front.mat).block(
                    middle + out * 0.14 + up(b.height - 0.7),
                    right,
                    Vec3::new(length, 0.2, 0.24),
                );
                for x in spaced(0.55) {
                    self.mat(front.mat).block(
                        middle + x + out * 0.12 + up(b.height - 1.02),
                        right,
                        Vec3::new(0.24, 0.44, 0.18),
                    );
                }
            }
            Crown::Gable(mat) => {
                self.gable(mat, middle - out * 0.1 + up(b.height), right, out, length, 2.0, 0.4);
                self.gable(
                    Mat::Trim,
                    middle + out * 0.12 + up(b.height + 0.35),
                    right,
                    out,
                    length * 0.62,
                    1.2,
                    0.04,
                );
                self.gable(
                    mat,
                    middle + out * 0.15 + up(b.height + 0.5),
                    right,
                    out,
                    length * 0.5,
                    0.9,
                    0.04,
                );
            }
        }
        self.street_level(front, middle, right, out, length);
    }

    /// A front from the county's photos, on a wall that rises to `top`.
    fn street_front(&mut self, f: &StreetFront, middle: Vec3, right: Vec3, out: Vec3, length: f32, top: f32) {
        let before = self.floor;
        let step = middle + out * 0.5;
        self.floor = map::ground(step.xz());
        // On a steep street, or behind a porch, the front may stand higher than its foot.
        let height = top - self.floor;
        let up = |y: f32| Vec3::Y * y;
        let floor = Vec3::Y * self.floor;
        let shares = |n: u32| (0..n).map(move |i| (i as f32 + 0.5) / n as f32).collect::<Vec<f32>>();
        let (windows, each) = (shares(f.count), length / f.count.max(1) as f32);
        let rows = f.storeys.max(1) - 1;
        let level = (height - 3.9) / rows.max(1) as f32;
        let tall = (level * 0.6).clamp(1.0, 2.2);

        // The street level, in units of about 7 metres for shops and one per window for houses.
        let units = (length / 7.0).round().max(1.0) as u32;
        let mut street = Vec::new();
        let mut each_unit = |parts: &[(f32, f32, Opening)]| {
            for i in 0..units {
                let place = |share: f32| (i as f32 + share) / units as f32;
                street.extend(
                    parts
                        .iter()
                        .map(|&(from, to, opening)| (place(from), place(to), opening)),
                );
            }
        };
        match f.street {
            Street::Shop => each_unit(&[
                (0.06, 0.40, Opening::Window),
                (0.42, 0.58, Opening::Door),
                (0.60, 0.94, Opening::Window),
            ]),
            Street::Awning(cloth) => each_unit(&[(0.05, 0.95, Opening::Awning(cloth))]),
            Street::Arches => each_unit(&[
                (0.06, 0.32, Opening::Arch),
                (0.37, 0.63, Opening::Arch),
                (0.68, 0.94, Opening::Arch),
            ]),
            Street::Garage => each_unit(&[(0.06, 0.94, Opening::Garage)]),
            Street::Shutters => each_unit(&[(0.05, 0.95, Opening::Shutter)]),
            Street::Door | Street::Porch(_) | Street::Portico => {
                let places = ((length / 3.0).round() as u32).max(3) | 1;
                for (i, share) in shares(places).into_iter().enumerate() {
                    let (half, opening) = if i as u32 == places / 2 {
                        (0.65f32, Opening::Door)
                    } else {
                        (0.5, Opening::Sash(f.trim))
                    };
                    let half = half.min(length / places as f32 * 0.4) / length;
                    street.push((share - half, share + half, opening));
                }
            }
        }
        let upper = match f.windows {
            _ if rows == 0 => Upper::Plain,
            Windows::Sash => Upper::Sashes(&windows, (each * 0.6).min(1.1), tall),
            Windows::Wide => Upper::Sashes(&windows, (each * 0.75).min(3.2), tall),
            Windows::Arched => Upper::Arched(&windows, (each * 0.6).min(1.4), tall * 0.8),
            _ => Upper::Plain,
        };
        let crown = match f.top {
            Top::None => Crown::None,
            Top::Line => Crown::Line,
            Top::Cornice => Crown::Cornice,
            Top::Corbels => Crown::Corbels,
            Top::Gable => Crown::Gable(f.wall),
        };
        let front = Front {
            faces: |_| true,
            mat: f.wall,
            base: f.base,
            trim: f.trim,
            sign: "",
            upper,
            parapet: &[],
            crown,
            street: &street,
        };
        self.front(
            &front,
            middle,
            right,
            out,
            length,
            &Building {
                outline: &[],
                height,
                storeys: f.storeys,
                wall: f.wall,
                front: None,
                start: 0.0,
            },
        );

        // The upper windows that are not one by one in a wall.
        let face = middle + floor + out * 0.1;
        match f.windows {
            Windows::Strips if rows > 0 => {
                for share in &windows {
                    let at = face + right * (share - 0.5) * length + up(3.7 + (height - 4.9) / 2.0);
                    self.mat(Mat::Glass)
                        .block(at, right, Vec3::new((each * 0.4).min(1.1), height - 4.9, 0.06));
                    for row in 0..rows {
                        let y = level * (row as f32 + 1.0 - rows as f32 / 2.0) - 0.3;
                        self.mat(f.wall).block(
                            at + up(y) + out * 0.02,
                            right,
                            Vec3::new((each * 0.4).min(1.1), 0.5, 0.06),
                        );
                    }
                }
            }
            Windows::Ribbon | Windows::Decks => {
                let open = f.windows == Windows::Decks;
                for row in 0..rows {
                    let at = face + up(3.3 + level * (row as f32 + 0.55));
                    self.mat(if open { Mat::Metal } else { Mat::Glass }).block(
                        at,
                        right,
                        Vec3::new(length - 0.6, level * 0.45, 0.06),
                    );
                    let posts = (length / if open { 6.0 } else { 2.0 }).round().max(1.0);
                    for i in 0..=posts as usize {
                        let x = right * (i as f32 / posts - 0.5) * (length - 0.6);
                        let wide = if open { 0.5 } else { 0.08 };
                        self.mat(if open { f.wall } else { Mat::Steel }).block(
                            at + x + out * 0.03,
                            right,
                            Vec3::new(wide, level * 0.45, 0.08),
                        );
                        if !open && self.random() < 0.3 && (i as f32) < posts {
                            let pane = at + x + right * (length - 0.6) / posts / 2.0 + out * 0.02;
                            self.mat(Mat::LitWindow).block(
                                pane,
                                right,
                                Vec3::new((length - 0.6) / posts - 0.1, level * 0.45, 0.05),
                            );
                        }
                    }
                }
            }
            Windows::Bays => {
                for (share, row) in windows.iter().flat_map(|&share| (0..rows).map(move |row| (share, row))) {
                    let wide = (each * 0.7).min(2.6);
                    let at = face + right * (share - 0.5) * length + up(3.3 + level * (row as f32 + 0.45));
                    self.mat(f.trim)
                        .block(at + out * 0.35, right, Vec3::new(wide, level * 0.75, 0.8));
                    for x in [-0.25, 0.25] {
                        let glass = if self.random() < 0.4 {
                            Mat::LitWindow
                        } else {
                            Mat::Glass
                        };
                        self.mat(glass).block(
                            at + right * x * wide + out * 0.76,
                            right,
                            Vec3::new(wide * 0.4, level * 0.5, 0.05),
                        );
                    }
                    self.mat(f.wall).block(
                        at + out * 0.38 + up(level * 0.42),
                        right,
                        Vec3::new(wide + 0.2, 0.25, 1.0),
                    );
                }
            }
            _ => {}
        }

        // Porches and porticoes: a low deck, columns, and what they hold up.
        let porch = match f.street {
            Street::Porch(floors) => Some((2.0, if floors > 1 { height - 0.3 } else { 3.2 }, floors > 1)),
            Street::Portico => Some((2.4, height - 0.5, false)),
            _ => None,
        };
        if let Some((deep, high, gallery)) = porch {
            let whole = length.min(26.0);
            let mid = middle + floor + out * deep / 2.0;
            self.mat(f.base)
                .block(mid - up(0.4), right, Vec3::new(whole, 1.1, deep));
            self.mat(Mat::Trim)
                .block(mid + up(high), right, Vec3::new(whole + 0.4, 0.4, deep + 0.4));
            if gallery {
                self.mat(Mat::Trim)
                    .block(mid + up(3.3), right, Vec3::new(whole, 0.25, deep));
            }
            let thick = if f.street == Street::Portico { 0.6 } else { 0.24 };
            let columns = (whole / if f.street == Street::Portico { 3.4 } else { 2.7 })
                .round()
                .max(1.0) as usize;
            for i in 0..=columns {
                let x = right * (i as f32 / columns as f32 - 0.5) * (whole - thick);
                let at = mid + x + out * (deep / 2.0 - thick / 2.0);
                self.mat(Mat::Trim)
                    .block(at + up(high / 2.0), right, Vec3::new(thick, high, thick));
            }
            // The rails stop short of the steps in the middle.
            for (y, side) in [0.15, 3.4]
                .into_iter()
                .take(if gallery { 2 } else { 1 })
                .flat_map(|y| [(y, -1.0), (y, 1.0)])
            {
                let rail = mid + right * side * (whole / 4.0 + 0.4) + out * (deep / 2.0 - 0.1) + up(y + 0.75);
                if f.street != Street::Portico {
                    self.mat(Mat::Trim)
                        .block(rail, right, Vec3::new(whole / 2.0 - 0.8, 0.08, 0.08));
                    self.mat(Mat::Trim)
                        .block(rail - up(0.55), right, Vec3::new(whole / 2.0 - 0.8, 0.06, 0.06));
                }
            }
        }
        self.floor = before;
    }

    /// The street level of a front: stone or brick facing, shop windows, doors and the sign.
    fn street_level(&mut self, front: &Front, middle: Vec3, right: Vec3, out: Vec3, length: f32) {
        let floor = self.floor;
        let up = |y: f32| Vec3::Y * (floor + y);
        // The facing, in pieces round any real gaps, with a header over each gap.
        // It goes on down, in case the street slopes away.
        let mut piece = |from: f32, to: f32, y0: f32| {
            let at = middle + right * ((from + to) / 2.0 - 0.5) * length + out * 0.03 + up((y0 + 3.3) / 2.0);
            self.mat(front.base)
                .block(at, right, Vec3::new((to - from) * length, 3.3 - y0, 0.12));
        };
        let mut done = 0.0;
        for &(from, to, opening) in front.street {
            if let Opening::Gap(height) = opening {
                piece(done, from, -1.5);
                piece(from, to, height);
                done = to;
            }
        }
        piece(done, 1.0, -1.5);
        self.mat(Mat::Trim)
            .block(middle + out * 0.1 + up(3.3), right, Vec3::new(length, 0.16, 0.2));
        for &(from, to, opening) in front.street {
            if let Opening::Gap(_) = opening {
                continue;
            }
            let width = (to - from) * length;
            let at = middle + right * ((from + to) / 2.0 - 0.5) * length + out * 0.1;
            if let Opening::Sash(trim) = opening {
                self.window(at + up(1.7), right, out, width, 1.7, trim);
                continue;
            }
            let tall = if opening == Opening::Arch {
                3.1 - width / 2.0
            } else {
                2.55
            };
            self.mat(Mat::Metal)
                .block(at + up(tall / 2.0), right, Vec3::new(width, tall, 0.06));
            match opening {
                Opening::Gap(_) | Opening::Sash(_) | Opening::Garage => {}
                Opening::Shutter => {
                    self.mat(Mat::Stone)
                        .block(at + out * 0.03 + up(1.25), right, Vec3::new(width - 0.2, 2.3, 0.05));
                }
                Opening::Arch => {
                    self.half_round(Mat::Metal, at + out * 0.031 + up(tall - 0.002), right, out, width / 2.0);
                    self.mat(Mat::LitWindow).block(
                        at + out * 0.03 + up(tall / 2.0 + 0.1),
                        right,
                        Vec3::new(width - 0.4, tall - 0.5, 0.04),
                    );
                }
                Opening::Window | Opening::Awning(_) => {
                    let panes = (width / 1.6).round().max(1.0);
                    for i in 0..panes as usize {
                        let x = right * ((i as f32 + 0.5) / panes - 0.5) * width;
                        self.mat(Mat::LitWindow).block(
                            at + x + out * 0.03 + up(1.35),
                            right,
                            Vec3::new(width / panes - 0.1, 1.7, 0.04),
                        );
                    }
                }
                Opening::Door | Opening::HoodedDoor => {
                    self.mat(Mat::LitWindow).block(
                        at + out * 0.03 + up(1.45),
                        right,
                        Vec3::new((width - 0.3).min(1.0), 1.7, 0.04),
                    );
                    self.mat(Mat::Yellow).block(
                        at + out * 0.06 + right * 0.4 + up(1.05),
                        right,
                        Vec3::new(0.04, 0.25, 0.05),
                    );
                }
            }
            if opening == Opening::HoodedDoor {
                self.mat(Mat::Trim)
                    .block(at + out * 0.5 + up(2.8), right, Vec3::new(width + 0.8, 0.18, 1.1));
                self.mat(Mat::Trim)
                    .block(at + out * 0.45 + up(3.0), right, Vec3::new(width * 0.6, 0.3, 0.9));
            }
            if let Opening::Awning(cloth) = opening {
                let (wall, lip) = (at + up(2.75), at + out * 1.2 + up(2.05));
                let normal = (out * 0.7 + Vec3::Y * 1.2).normalize();
                let slope_len = wall.distance(lip);
                self.mat(cloth).tilted_block(
                    (wall + lip) * 0.5 - normal * 0.02,
                    right,
                    normal,
                    Vec3::new(width, 0.04, slope_len),
                );
                self.mat(cloth)
                    .block(lip - Vec3::Y * 0.1, right, Vec3::new(width - 0.002, 0.2, 0.03));
            }
        }
        if !front.sign.is_empty() {
            self.signage(|s| {
                // Keep the board and its margins clear of the projecting door hood.
                let mut pixel = 0.05_f32;
                for &(from, to, opening) in front.street {
                    if opening == Opening::HoodedDoor {
                        let edge = (from - 0.5).max(0.5 - to) * length - 0.4;
                        let available = 2.0 * (edge - 0.1) - 0.3;
                        if available > 0.0 {
                            pixel = pixel.min(available / (front.sign.len() * 6) as f32);
                        }
                    }
                }
                let board = middle + out * 0.16 + up(2.95);
                s.mat(Mat::Charcoal).block(
                    board,
                    right,
                    Vec3::new(front.sign.len() as f32 * 6.0 * pixel + 0.3, 0.5, 0.1),
                );
                s.text(front.sign, board + out * 0.07, right, out, pixel);
            });
        }
    }

    /// A thin closed half circle standing on `at`.
    fn half_round(&mut self, mat: Mat, at: Vec3, right: Vec3, out: Vec3, radius: f32) {
        if radius <= 1e-4 {
            return;
        }
        let back = -out * 0.012;
        let rim = |i: usize| {
            let (s, c) = (i as f32 * PI / 10.0).sin_cos();
            at + (right * c + Vec3::Y * s) * radius
        };
        let batch = self.mat(mat);
        for i in 0..10 {
            let (p0, p1) = (rim(i), rim(i + 1));
            batch.triangle([at, p0, p1], out);
            batch.triangle([at + back, p0 + back, p1 + back], -out);
            let mid = ((p0 + p1) * 0.5 - at).normalize_or_zero();
            batch.quad([p0 + back, p1 + back, p1, p0], mid);
        }
        let (r0, r1) = (rim(0), rim(10));
        batch.quad([r0 + back, at + back, at, r0], Vec3::NEG_Y);
        batch.quad([at + back, r1 + back, r1, at], Vec3::NEG_Y);
    }

    /// A closed gable or pediment, standing on the middle of its base, `depth` thick.
    fn gable(&mut self, mat: Mat, at: Vec3, right: Vec3, out: Vec3, width: f32, rise: f32, depth: f32) {
        let (side, thick) = (right * width / 2.0, out * depth / 2.0);
        let (left, tip, end) = (at - side, at + Vec3::Y * rise, at + side);
        for n in [out, -out] {
            self.mat(mat).triangle([left, end, tip].map(|p| p + n * depth / 2.0), n);
        }
        for (foot, lean) in [(left, -right), (end, right)] {
            let normal = (lean * rise + Vec3::Y * width / 2.0).normalize();
            self.mat(mat)
                .quad([foot - thick, foot + thick, tip + thick, tip - thick], normal);
        }
        self.mat(mat)
            .quad([left - thick, end - thick, end + thick, left + thick], Vec3::NEG_Y);
    }

    /// A closed copper dome with a lantern on top, from stacked rings.
    fn dome(&mut self, centre: Vec3, radius: f32) {
        let ring = |share: f32, side: usize| {
            let turn = (side % 20) as f32 * PI / 10.0;
            centre
                + Quat::from_rotation_y(turn)
                    * Vec3::new(
                        radius * (share * PI / 2.0).cos(),
                        radius * (share * PI / 2.0).sin(),
                        0.0,
                    )
        };
        let top = centre + Vec3::Y * radius;
        for level in 0..6 {
            let (low, high) = (level as f32 / 6.0, (level + 1) as f32 / 6.0);
            for side in 0..20 {
                let next = (side + 1) % 20;
                if level == 5 {
                    let (a, b) = (ring(low, side), ring(low, next));
                    let normal = ((a + b + top) / 3.0 - centre).normalize();
                    self.mat(Mat::Copper).triangle([a, b, top], normal);
                } else {
                    let corners = [ring(low, side), ring(low, next), ring(high, next), ring(high, side)];
                    let normal = (corners.iter().sum::<Vec3>() / 4.0 - centre).normalize();
                    self.mat(Mat::Copper).quad(corners, normal);
                }
            }
        }
        for side in 0..20 {
            let next = (side + 1) % 20;
            self.mat(Mat::Copper)
                .triangle([centre, ring(0.0, side), ring(0.0, next)], Vec3::NEG_Y);
        }
        self.mat(Mat::Trim)
            .block(centre + Vec3::Y * (radius + 1.0), Vec3::X, Vec3::new(1.6, 2.4, 1.6));
        self.mat(Mat::Copper)
            .block(centre + Vec3::Y * (radius + 2.5), Vec3::X, Vec3::new(1.9, 0.6, 1.9));
    }

    /// A closed four-sided pointed spire standing on `base`.
    fn spire(&mut self, base: Vec3, width: f32, height: f32) {
        let tip = base + Vec3::Y * height;
        let corner =
            |i: usize| base + Quat::from_rotation_y((i % 4) as f32 * PI / 2.0 + PI / 4.0) * Vec3::X * width * 0.71;
        for i in 0..4 {
            let (a, b) = (corner(i), corner((i + 1) % 4));
            let normal = ((a + b) / 2.0 - base + Vec3::Y * width * 0.1).normalize();
            self.mat(Mat::Copper).triangle([a, b, tip], normal);
        }
        self.mat(Mat::Copper)
            .quad([corner(0), corner(1), corner(2), corner(3)], Vec3::NEG_Y);
    }

    /// Glowing 5x7 pixel letters, centred on `at` and read from the side `out` points to.
    fn text(&mut self, text: &str, at: Vec3, right: Vec3, out: Vec3, pixel: f32) {
        self.letters(Mat::LitSign, text, at, right, out, pixel);
    }

    /// Words on a wall, in any material. Each dot of a letter is `pixel` wide.
    fn letters(&mut self, mat: Mat, text: &str, at: Vec3, right: Vec3, out: Vec3, pixel: f32) {
        self.letters_along(mat, text, at, (right, Vec3::Y), out, pixel);
    }

    /// As `letters`, for words that run any way on a wall: the way they read, and the way their tops point.
    fn letters_along(&mut self, mat: Mat, text: &str, at: Vec3, (right, up): (Vec3, Vec3), out: Vec3, pixel: f32) {
        self.signage(|s| {
            let start = -(text.len() as f32 * 6.0 - 1.0) / 2.0;
            for (i, c) in text.chars().enumerate() {
                for (row, bits) in letter(c).into_iter().enumerate() {
                    for column in (0..5).filter(|column| bits >> (4 - column) & 1 == 1) {
                        let x = start + i as f32 * 6.0 + column as f32 + 0.5;
                        let centre = at + right * x * pixel + up * (3.0 - row as f32) * pixel;
                        let (u, v) = (right * pixel / 2.0, up * pixel / 2.0);
                        s.mat(mat)
                            .quad([centre - u - v, centre + u - v, centre + u + v, centre - u + v], out);
                    }
                }
            }
        });
    }

    fn car(&mut self, at: [f32; 2], heading: f32) {
        // It leans with the street.
        self.car_on(on_ground(at), map::ground_normal(at.into()), heading);
    }

    /// A car on any floor. `up` is square to it.
    fn car_on(&mut self, base: Vec3, up: Vec3, heading: f32) {
        let paint = self.random();
        self.instance("car", |s| crate::cars::passenger(s, base, up, heading, paint));
    }

    /// A box that fills a rectangle on the plan, given by its lowest and highest x and z, between two heights.
    fn fill(&mut self, mat: Mat, [x0, z0, x1, z1]: [f32; 4], y0: f32, y1: f32) {
        let middle = Vec3::new(x0 + x1, y0 + y1, z0 + z1) / 2.0;
        self.mat(mat)
            .block(middle, Vec3::X, Vec3::new(x1 - x0, y1 - y0, z1 - z0));
    }

    /// The part of a level surface that is in `tile`, on the ground.
    fn paint_in(&mut self, tile: IVec2, mat: Mat, outline: &[[f32; 2]], layer: i32) {
        for corners in triangulate(outline) {
            cut_to_grid(corners.map(|i| outline[i].into()), map::TILE, |piece| {
                let middle = piece.iter().sum::<Vec2>() / piece.len() as f32;
                if map::tile_of(middle) == tile {
                    let piece: Vec<[f32; 2]> = piece.iter().map(|&p| p.into()).collect();
                    self.paint(mat, &piece, layer);
                }
            });
        }
    }
}

/// The average of an outline's corners.
pub fn corners_middle(outline: &[[f32; 2]]) -> Vec3 {
    outline.iter().map(|&[x, z]| Vec3::new(x, 0.0, z)).sum::<Vec3>() / outline.len() as f32
}

/// A pitched roof that rises from the walls to a ridge along the middle of the building.
/// tools/osm_to_city.py has checked that every wall can see both ends of the ridge.
pub fn ridge_roof(batch: &mut Batch, outline: &[[f32; 2]], top: f32, rise: f32) {
    let middle = corners_middle(outline);
    let (a, b) = edges(outline)
        .max_by(|(a, b), (c, d)| a.distance(*b).total_cmp(&c.distance(*d)))
        .unwrap();
    let along = (b - a).normalize();
    let across = along.cross(Vec3::Y);
    let spread = |way: Vec3| {
        let (low, high) = edges(outline)
            .map(|(p, _)| (p - middle).dot(way))
            .fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
        high - low
    };
    let base = top + 0.002;
    let half = ((spread(along) - spread(across)) / 2.0).max(0.0);
    let up = Vec3::Y * (base + rise);
    let ends = [middle - along * half + up, middle + along * half + up];
    let nearest = |p: Vec3| ends[((p - middle).dot(along) > 0.0) as usize];
    let mut slope = |a: Vec3, b: Vec3, c: Vec3| {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        batch.triangle([a, b, c], if normal.y < 0.0 { -normal } else { normal });
    };
    for (a, b) in edges(outline) {
        let (c, d) = (nearest(a), nearest(b));
        let (a, b) = (a + Vec3::Y * base, b + Vec3::Y * base);
        slope(a, b, c);
        if c != d {
            slope(b, d, c);
        }
    }
    batch.sheet(outline, base, false);
}

/// A closed roof that slopes up from every wall at the same angle, whatever the building's shape.
fn hipped_roof(batch: &mut Batch, outline: &[[f32; 2]], top: f32, rise: f32) {
    let base = top + 0.002;
    let inwards = |p: Vec2| {
        edges(outline)
            .map(|(a, b)| map::distance_to_line(p, a.xz(), b.xz()))
            .fold(f32::MAX, f32::min)
    };
    let mut pieces: Vec<Vec<(Vec2, f32)>> = Vec::new();
    for corners in triangulate(outline) {
        cut_to_grid(corners.map(|i| outline[i].into()), 1.25, |piece| {
            pieces.push(piece.iter().rev().map(|&p| (p, inwards(p))).collect());
        });
    }
    let deepest = pieces.iter().flatten().fold(0.1, |deepest: f32, p| deepest.max(p.1));
    for piece in pieces {
        let corners: Vec<Vec3> = piece
            .iter()
            .map(|&(p, deep)| Vec3::new(p.x, base + rise * deep / deepest, p.y))
            .collect();
        // The direction of the whole piece, however thin some of its corners are.
        let turn: Vec3 = (1..corners.len() - 1)
            .map(|i| (corners[i] - corners[0]).cross(corners[i + 1] - corners[0]))
            .sum();
        let normal = turn.normalize_or(Vec3::Y);
        let normal = if normal.y < 0.0 { -normal } else { normal };
        batch.fan(corners.into_iter().map(|at| (at, normal)));
        let flat: Vec<Vec3> = piece.iter().map(|&(p, _)| Vec3::new(p.x, base, p.y)).collect();
        batch.fan(flat.into_iter().map(|at| (at, Vec3::NEG_Y)));
    }
}

/// The parts of a tile that are drawn one at a time.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Part {
    /// All that stands on the ground.
    Contents,
    /// The ground in plain squares, and in small steps.
    Ground,
    FineGround,
}

/// An empty scene for a part of a tile.
fn for_tile(tile: IVec2, part: Part) -> Scene {
    Scene {
        seed: (chance(tile, 77) * 1e9) as u32,
        one_tile: true,
        fine: part != Part::Ground,
        ..default()
    }
}

/// The box, outline and top of every building in a tile.
pub fn tops(tile: IVec2) -> &'static [([f32; 4], &'static [[f32; 2]], f32)] {
    static TOPS: PerTile<Vec<([f32; 4], &'static [[f32; 2]], f32)>> = PerTile::new();
    let make = || {
        let by_hand = world::buildings().filter(|b| map::tile_of(b.outline[0].into()) == tile);
        let by_hand = by_hand.map(|b| (bounds(b.outline), b.outline, b.floor() + b.height));
        let height = |b: &MapBuilding| b.height + if b.kind == Kind::Tower { 0.0 } else { b.rise };
        let buildings = &MAP.tile(tile).buildings;
        let plain = buildings.iter().filter(|b| !world::is_replaced(b)).map(|b| {
            (
                bounds(&b.outline),
                b.outline.as_slice(),
                average_ground(&b.outline) + height(b),
            )
        });
        // This is worked out once and kept, so nothing is lost by never freeing the outlines.
        let parts = world::details_in(tile)
            .flat_map(|detail| (detail.tops)().leak().iter())
            .map(|(outline, top)| (bounds(outline), outline.as_slice(), *top));
        by_hand.chain(plain).chain(parts).collect()
    };
    TOPS.get(tile, make).map_or(&[], Vec::as_slice)
}

/// The height of the top of the nearby building at `p`. With none, it is far below ground.
fn neighbour_height(own: &[[f32; 2]], p: Vec2) -> f32 {
    map::around(map::tile_of(p))
        .flat_map(tops)
        .filter(|(area, outline, _)| near_box(area, p, 0.0) && *outline != own && contains(outline, p))
        .fold(-1000.0, |tallest, (.., height)| tallest.max(*height))
}

/// The heading of the line from `a` to `b`, in degrees, as `turned` takes it.
fn heading(a: Vec2, b: Vec2) -> f32 {
    (b - a).x.atan2((b - a).y).to_degrees()
}

/// A line moved `aside` metres to one side.
fn offset(points: &[[f32; 2]], aside: f32) -> Vec<[f32; 2]> {
    (0..points.len())
        .map(|i| {
            let (before, after) = (
                Vec2::from(points[i.saturating_sub(1)]),
                Vec2::from(points[(i + 1).min(points.len() - 1)]),
            );
            (Vec2::from(points[i]) + (after - before).normalize_or_zero().perp() * aside).into()
        })
        .collect()
}
pub(crate) fn letter(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 27, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '3' => [31, 2, 4, 2, 1, 17, 14],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        '&' => [12, 18, 20, 8, 21, 18, 13],
        '5' => [31, 16, 30, 1, 1, 17, 14],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        ',' => [0, 0, 0, 0, 12, 4, 8],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        '\'' => [4, 4, 8, 0, 0, 0, 0],
        _ => [0; 7],
    }
}

#[test]
fn repeated_grid_edges_do_not_multiply_cellar_fragments() {
    let hole = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    let cuts = [(bounds(&hole), hole.as_slice()); 64];
    let mut pieces = vec![];
    for piece in [
        [Vec2::ZERO, Vec2::ZERO, Vec2::Y],
        [Vec2::ZERO, Vec2::X, Vec2::X * 2.],
        [Vec2::ZERO, Vec2::X * 2., Vec2::Y * 2.],
    ] {
        around_cellars(&piece, &cuts, &mut |p| pieces.push(p.to_vec()));
    }
    assert_eq!(pieces.len(), 2);
    assert!(pieces.iter().all(|p| has_area(p)));
    assert!(has_area(&[Vec2::ZERO, Vec2::X, Vec2::Y * 1e-8]));
}

#[test]
fn long_storefront_board_clears_the_hooded_door() {
    let front = Front {
        faces: |_| true,
        mat: Mat::Concrete,
        base: Mat::Concrete,
        trim: Mat::Trim,
        sign: "A LONG STORE NAME",
        upper: Upper::Plain,
        parapet: &[],
        crown: Crown::None,
        street: &[(0.75, 0.9, Opening::HoodedDoor)],
    };
    let mut s = Scene {
        appearance: Some(Box::default()),
        ..Scene::default()
    };
    s.street_level(&front, Vec3::ZERO, Vec3::X, Vec3::Z, 8.);
    let layer = s.appearance.unwrap().signage;
    let edge = layer
        .values()
        .flat_map(|batch| &batch.positions)
        .map(|p| p[0].abs())
        .fold(0_f32, f32::max);
    assert!((edge - 1.5).abs() < 0.001);
}

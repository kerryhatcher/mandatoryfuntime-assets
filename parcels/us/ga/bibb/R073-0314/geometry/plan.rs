//! The plan of the museum: its walls with their openings, its floors, the curving stair and the things that stand in it.
//! What is drawn and what stops a player both come from here.
//!
//! Places are `[x, z]` in metres east and south of the middle of the rotunda. Heights are above the ground floor.
//! "North" is the Cherry Street front. The dimensions were read off CEB Architects' 2022 plans of both floors.

use super::*;

/// The middle of the rotunda, in the block coordinates of the map.
pub(super) const MIDDLE: Vec2 = Vec2::new(504.0, 202.2);

/// The height of the ground floor above the lab's floor: a little above the ground at the front door, and above
/// every other place under the building.
pub(super) fn base() -> f32 {
    map::ground(Vec2::new(MIDDLE.x, 181.0)) + 0.22
}

/// The second floor, the ceilings, and the top of the parapet.
pub(super) const UPPER: f32 = 5.8;

pub(super) const UPPER_CEILING: f32 = UPPER + 3.6;
pub(super) const PARAPET: f32 = 12.1;
/// Where the ground floor's outside walls end and the upper ones begin, which is also the underside of the upper floor.
pub(super) const JOINT: f32 = 5.4;
/// Below the lowest ground round the building.
pub(super) const FOOT: f32 = -3.0;

pub(super) const DRUM: Vec2 = Vec2::new(10.0, 8.8);

/// The four columns of each porch, about 1.2 m across, and how far north and south of the middle they stand.
pub(super) const PORCH_COLUMNS: [f32; 4] = [-10.97, -3.66, 3.66, 10.97];
pub(super) const PORCH_LINE: f32 = 16.5;

/// A straight flight of steps or a ramp: the middle of its foot and of its head, its width, the heights of the two
/// ends, how deep it is (little, to walk under it), and whether it is smooth.
pub(super) struct Flight {
    pub foot: Vec2,
    pub head: Vec2,
    pub width: f32,
    pub rise: (f32, f32),
    pub thick: f32,
    pub smooth: bool,
}

/// What an opening in a wall is filled with.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Fill {
    /// A passage.
    Open,
    Window,
    Door(Leaf),
}

/// A door: its name and label, which way it swings (towards the first side of its wall, or away), whether it starts
/// open, the name of a second leaf that makes it a pair, and whether it is glass above.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Leaf {
    pub id: &'static str,
    pub label: &'static str,
    pub into: f32,
    pub open: bool,
    pub pair: Option<&'static str>,
    pub glazed: bool,
}

/// An opening, `at` metres along its wall to its middle.
#[derive(Clone, Copy)]
pub(super) struct Gap {
    pub at: f32,
    pub width: f32,
    pub sill: f32,
    pub head: f32,
    pub fill: Fill,
}

/// A straight piece of wall. Its first side is to the right of someone walking from `a` to `b` on the map with north up.
pub(super) struct Run {
    pub a: Vec2,
    pub b: Vec2,
    pub low: f32,
    pub high: f32,
    pub thick: f32,
    pub sides: [Mat; 2],
    pub gaps: Vec<Gap>,
}

impl Run {
    pub fn along(&self) -> Vec2 {
        (self.b - self.a).normalize()
    }

    pub fn length(&self) -> f32 {
        self.a.distance(self.b)
    }

    /// The parts round its openings: from and to along it, foot and top.
    pub fn pieces(&self) -> Vec<(f32, f32, f32, f32)> {
        let (mut from, mut pieces) = (0.0, Vec::new());
        for gap in &self.gaps {
            let (s0, s1) = (gap.at - gap.width / 2.0, gap.at + gap.width / 2.0);
            pieces.extend([
                (from, s0, self.low, self.high),
                (s0, s1, self.low, gap.sill),
                (s0, s1, gap.head, self.high),
            ]);
            from = s1;
        }
        pieces.push((from, self.length(), self.low, self.high));
        pieces.retain(|(s0, s1, low, high)| s1 - s0 > 0.01 && high - low > 0.01);
        pieces
    }

    /// The plan of a part of it, from `s0` to `s1` along it, and from `d0` to `d1` towards its first side.
    pub fn part(&self, s0: f32, s1: f32, d0: f32, d1: f32) -> [Vec2; 4] {
        let (a, o) = (self.along(), self.along().perp());
        [(s0, d0), (s1, d0), (s1, d1), (s0, d1)].map(|(s, d)| self.a + a * s + o * d)
    }
}

const OUTSIDE: f32 = 0.3;
const WHITE: Mat = Mat::Trim;

fn v([x, z]: [f32; 2]) -> Vec2 {
    Vec2::new(x, z)
}

/// An opening whose middle is at a place on the map, on the wall from `a` to `b`.
fn gap(a: [f32; 2], b: [f32; 2], at: [f32; 2], width: f32, (sill, head): (f32, f32), fill: Fill) -> Gap {
    Gap {
        at: (v(at) - v(a)).dot((v(b) - v(a)).normalize()),
        width,
        sill,
        head,
        fill,
    }
}

fn leaf(id: &'static str, label: &'static str, into: f32) -> Leaf {
    Leaf {
        id,
        label,
        into,
        open: true,
        pair: None,
        glazed: false,
    }
}

fn door(a: [f32; 2], b: [f32; 2], at: [f32; 2], width: f32, floor: f32, leaf: Leaf) -> Gap {
    gap(a, b, at, width, (floor, floor + 2.3), Fill::Door(leaf))
}

/// Windows of this width at these places.
fn windows(a: [f32; 2], b: [f32; 2], places: &[f32], width: f32, heights: (f32, f32), fill: Fill) -> Vec<Gap> {
    let along = (v(b) - v(a)).normalize();
    // Each place is the x of a wall that runs east and west, and the z of one that runs north and south.
    let at = |p: f32| {
        if along.x.abs() > 0.5 {
            (p - a[0]) * along.x
        } else {
            (p - a[1]) * along.y
        }
    };
    let mut gaps: Vec<Gap> = places
        .iter()
        .map(|&p| Gap {
            at: at(p),
            width,
            sill: heights.0,
            head: heights.1,
            fill,
        })
        .collect();
    gaps.sort_by(|a, b| a.at.total_cmp(&b.at));
    gaps
}

/// An outside wall of a storey, walked clockwise round the building, so that its first side is indoors.
fn outer(a: [f32; 2], b: [f32; 2], upper: bool, mut gaps: Vec<Gap>) -> Run {
    let (low, high) = if upper { (JOINT, PARAPET) } else { (FOOT, JOINT) };
    gaps.sort_by(|a, b| a.at.total_cmp(&b.at));
    Run {
        a: v(a),
        b: v(b),
        low,
        high,
        thick: OUTSIDE,
        sides: [WHITE, Mat::Gold],
        gaps,
    }
}

fn ground_outside(runs: &mut Vec<Run>) {
    let outside = |id, label, into| Leaf {
        open: false,
        glazed: true,
        ..leaf(id, label, into)
    };
    let tall = |a, b, x0: f32, x1: f32, door: Option<Gap>| {
        // A window wall in wooden frames, from a low sill to the ceiling.
        let count = ((x1 - x0) / 1.5) as usize;
        let each = (x1 - x0) / count as f32;
        let places: Vec<f32> = (0..count)
            .map(|i| x0 + each * (i as f32 + 0.5))
            .filter(|x| door.is_none_or(|d| (x - (a_x(a) + d.at)).abs() > 1.3))
            .collect();
        let mut gaps = windows(a, b, &places, each - 0.14, (0.35, 3.0), Fill::Window);
        gaps.extend(door);
        gaps
    };
    // The front, from the west corner to the east one.
    let west_front = windows(
        [-47.8, -17.4],
        [-14.2, -17.4],
        &[-44.0, -36.5, -29.0],
        5.0,
        (2.1, 3.3),
        Fill::Window,
    );
    let mut gaps = west_front;
    gaps.extend(windows(
        [-47.8, -17.4],
        [-14.2, -17.4],
        &[-19.5, -16.5],
        1.6,
        (0.8, 2.4),
        Fill::Window,
    ));
    runs.push(outer([-47.8, -17.4], [-14.2, -17.4], false, gaps));
    runs.push(outer([-14.2, -17.4], [-14.2, -15.4], false, vec![]));
    let store = door(
        [-14.2, -15.4],
        [-3.6, -15.4],
        [-12.3, -15.4],
        1.1,
        0.0,
        outside(
            "tubman-store-street",
            "Door from Cherry Street to the museum store",
            1.0,
        ),
    );
    runs.push(outer(
        [-14.2, -15.4],
        [-3.6, -15.4],
        false,
        tall([-14.2, -15.4], [-3.6, -15.4], -14.1, -3.8, Some(store)),
    ));
    runs.push(outer([-3.6, -15.4], [-3.6, -13.3], false, vec![]));
    let front = |x: f32, id| {
        door(
            [-3.6, -13.3],
            [3.6, -13.3],
            [x, -13.3],
            1.1,
            0.0,
            outside(id, "Front door of the Tubman Museum", 1.0),
        )
    };
    let mut gaps = vec![front(-1.75, "tubman-front-west"), front(1.75, "tubman-front-east")];
    gaps.extend(windows(
        [-3.6, -13.3],
        [3.6, -13.3],
        &[0.0],
        1.6,
        (0.35, 3.0),
        Fill::Window,
    ));
    runs.push(outer([-3.6, -13.3], [3.6, -13.3], false, gaps));
    runs.push(outer([3.6, -13.3], [3.6, -15.4], false, vec![]));
    runs.push(outer(
        [3.6, -15.4],
        [14.2, -15.4],
        false,
        tall([3.6, -15.4], [14.2, -15.4], 3.8, 14.1, None),
    ));
    runs.push(outer([14.2, -15.4], [14.2, -16.8], false, vec![]));
    runs.push(outer(
        [14.2, -16.8],
        [27.8, -16.8],
        false,
        windows(
            [14.2, -16.8],
            [27.8, -16.8],
            &[16.5, 19.0, 21.5, 24.0, 26.2],
            1.4,
            (0.9, 2.7),
            Fill::Window,
        ),
    ));
    // The east end, with the door of the second stair.
    let way_out = |id, label| Leaf {
        open: false,
        ..leaf(id, label, 1.0)
    };
    let mut east = windows(
        [27.8, -16.8],
        [27.8, 16.8],
        &[-13.5, -10.5, -7.5, -4.5, 4.5, 7.5, 10.5, 13.5],
        1.8,
        (0.9, 2.7),
        Fill::Window,
    );
    east.push(door(
        [27.8, -16.8],
        [27.8, 16.8],
        [27.8, 0.0],
        1.0,
        0.0,
        way_out("tubman-exit-east", "Door from the east stair to the street"),
    ));
    runs.push(outer([27.8, -16.8], [27.8, 16.8], false, east));
    // The back, which mirrors the front.
    let mut south = windows(
        [27.8, 16.8],
        [14.2, 16.8],
        &[16.0, 17.8, 22.4, 24.6],
        1.2,
        (0.9, 2.4),
        Fill::Window,
    );
    south.push(door(
        [27.8, 16.8],
        [14.2, 16.8],
        [20.0, 16.8],
        1.0,
        0.0,
        way_out("tubman-exit-south-east", "Back door of the unfinished east wing"),
    ));
    runs.push(outer([27.8, 16.8], [14.2, 16.8], false, south));
    runs.push(outer([14.2, 16.8], [14.2, 15.4], false, vec![]));
    runs.push(outer(
        [14.2, 15.4],
        [3.6, 15.4],
        false,
        windows(
            [14.2, 15.4],
            [3.6, 15.4],
            &[4.6, 6.1, 7.6, 9.1, 10.6, 12.1, 13.4],
            1.3,
            (0.35, 3.0),
            Fill::Window,
        ),
    ));
    runs.push(outer([3.6, 15.4], [3.6, 13.3], false, vec![]));
    let back = |x: f32, id| {
        door(
            [3.6, 13.3],
            [-3.6, 13.3],
            [x, 13.3],
            1.1,
            0.0,
            outside(id, "Back door of the Tubman Museum", 1.0),
        )
    };
    let mut gaps = vec![back(1.75, "tubman-back-east"), back(-1.75, "tubman-back-west")];
    gaps.extend(windows(
        [3.6, 13.3],
        [-3.6, 13.3],
        &[0.0],
        1.6,
        (0.35, 3.0),
        Fill::Window,
    ));
    runs.push(outer([3.6, 13.3], [-3.6, 13.3], false, gaps));
    runs.push(outer([-3.6, 13.3], [-3.6, 15.4], false, vec![]));
    runs.push(outer([-3.6, 15.4], [-14.2, 15.4], false, vec![]));
    runs.push(outer([-14.2, 15.4], [-14.2, 17.2], false, vec![]));
    runs.push(outer([-14.2, 17.2], [-33.0, 17.2], false, vec![]));
    // The loading yard is cut out of the south-west corner, under the hall upstairs.
    runs.push(outer([-33.0, 17.2], [-33.0, 2.0], false, vec![]));
    // Onto the loading dock, and out of the foot of the west stair.
    let (a, b) = ([-33.0, 2.0], [-47.8, 2.0]);
    let dock = vec![
        door(
            a,
            b,
            [-33.9, 2.0],
            1.0,
            0.0,
            way_out("tubman-dock-east", "Door from receiving to the ramp"),
        ),
        door(
            a,
            b,
            [-39.3, 2.0],
            1.0,
            0.0,
            way_out("tubman-dock-west", "Door from receiving to the loading dock"),
        ),
        door(
            a,
            b,
            [-46.5, 2.0],
            1.0,
            0.0,
            way_out("tubman-exit-west", "Door from the west stair to the loading yard"),
        ),
    ];
    runs.push(outer(a, b, false, dock));
    runs.push(outer([-47.8, 2.0], [-47.8, -17.4], false, vec![]));
}

/// The front of an entrance's column, along x, for the window walls.
fn a_x(a: [f32; 2]) -> f32 {
    a[0]
}

fn upper_outside(runs: &mut Vec<Run>) {
    // Small office windows on the front, at the offices of the plan.
    let offices = windows(
        [-47.8, -17.4],
        [-10.6, -17.4],
        &[-24.3, -20.3, -16.4, -12.6],
        1.4,
        (7.1, 8.4),
        Fill::Window,
    );
    runs.push(outer([-47.8, -17.4], [-10.6, -17.4], true, offices));
    // The two-storey recess over the porch: the classroom, the curved window of the landing, and the director's office.
    runs.push(outer([-10.6, -17.4], [-10.6, -15.4], true, vec![]));
    let wall = |a: [f32; 2], b: [f32; 2], fill, count: usize| {
        let length = v(a).distance(v(b));
        let each = length / count as f32;
        let gaps = (0..count)
            .map(|i| Gap {
                at: each * (i as f32 + 0.5),
                width: each - 0.14,
                sill: UPPER + 0.5,
                head: UPPER + 3.3,
                fill,
            })
            .collect();
        outer(a, b, true, gaps)
    };
    runs.push(wall([-10.6, -15.4], [-3.6, -15.4], Fill::Window, 5));
    runs.push(outer([-3.6, -15.4], [-3.6, -12.75], true, vec![]));
    let bow = |x: f32| [x, -13.25 + 0.5 * (x / 3.6) * (x / 3.6)];
    for i in 0..5 {
        let [x0, x1] = [i, i + 1].map(|i| -3.6 + 7.2 * i as f32 / 5.0);
        runs.push(wall(bow(x0), bow(x1), Fill::Window, 1));
    }
    runs.push(outer([3.6, -12.75], [3.6, -15.4], true, vec![]));
    runs.push(wall([3.6, -15.4], [10.6, -15.4], Fill::Window, 5));
    runs.push(outer([10.6, -15.4], [10.6, -17.4], true, vec![]));
    runs.push(outer(
        [10.6, -17.4],
        [14.2, -17.4],
        true,
        windows([10.6, -17.4], [14.2, -17.4], &[12.6], 1.3, (7.1, 8.4), Fill::Window),
    ));
    runs.push(outer([14.2, -17.4], [14.2, -16.8], true, vec![]));
    runs.push(outer(
        [14.2, -16.8],
        [27.8, -16.8],
        true,
        windows(
            [14.2, -16.8],
            [27.8, -16.8],
            &[16.4, 19.9],
            1.4,
            (7.1, 8.4),
            Fill::Window,
        ),
    ));
    // No windows upstairs at the ends or the back.
    for (a, b) in [
        ([27.8, -16.8], [27.8, 16.8]),
        ([27.8, 16.8], [14.2, 16.8]),
        ([14.2, 16.8], [14.2, 15.0]),
        ([14.2, 15.0], [-14.2, 15.0]),
        ([-14.2, 15.0], [-14.2, 17.2]),
        ([-14.2, 17.2], [-47.8, 17.2]),
        ([-47.8, 17.2], [-47.8, -17.4]),
    ] {
        runs.push(outer(a, b, true, vec![]));
    }
}

/// Wall runs along the footprint of both storeys.
pub(super) fn runs() -> Vec<Run> {
    let mut runs = Vec::new();
    ground_outside(&mut runs);
    upper_outside(&mut runs);
    runs
}

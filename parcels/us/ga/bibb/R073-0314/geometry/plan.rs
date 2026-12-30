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
pub(super) const CEILING: f32 = 3.5;
pub(super) const UPPER_CEILING: f32 = UPPER + 3.6;
pub(super) const PARAPET: f32 = 12.1;
/// Where the ground floor's outside walls end and the upper ones begin, which is also the underside of the upper floor.
pub(super) const JOINT: f32 = 5.4;
/// Below the lowest ground round the building.
pub(super) const FOOT: f32 = -3.0;

/// The half-widths, east to west and north to south, of the oval wall of the rotunda, of the opening in the floor
/// above it, and of the drum under the dome.
pub(super) const OVAL: Vec2 = Vec2::new(11.8, 10.5);

pub(super) const DRUM: Vec2 = Vec2::new(10.0, 8.8);

/// A place on an oval of the rotunda's shape, `r` times as large. Degrees run from east through south.
pub(super) fn oval(degrees: f32, r: f32) -> Vec2 {
    Vec2::from_angle(degrees.to_radians()) * OVAL * r
}

/// The four columns of each porch, about 1.2 m across, and how far north and south of the middle they stand.
pub(super) const PORCH_COLUMNS: [f32; 4] = [-10.97, -3.66, 3.66, 10.97];
pub(super) const PORCH_LINE: f32 = 16.5;

/// The curving stair: the angles where it starts and ends, and how far out its two sides are.
pub(super) const STAIR: (f32, f32) = (199.6, 251.0);
pub(super) const STAIR_SIDES: (f32, f32) = (1.025, 1.17);
/// Where the space under the stair is walled off, between the lift foyer and the store.
pub(super) const UNDER_STAIR: f32 = 217.8;

/// The height of the stair at an angle.
pub(super) fn on_stair(degrees: f32) -> f32 {
    UPPER * ((degrees - STAIR.0) / (STAIR.1 - STAIR.0)).clamp(0.0, 1.0)
}

/// The ceiling of the hall's wing upstairs.
pub(super) const WEST_CEILING: f32 = UPPER + 3.96;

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

/// The control booth above the hall, and how far its floor is raised.
pub(super) const BOOTH: [f32; 4] = [-20.9, 6.7, -18.38, 13.0];
pub(super) const BOOTH_UP: f32 = 1.25;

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

const INSIDE: f32 = 0.16;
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

fn inner(a: [f32; 2], b: [f32; 2], floor: f32, mut gaps: Vec<Gap>) -> Run {
    let west = a[0].min(b[0]) < -18.0;
    let high = if floor > 0.0 {
        if west { WEST_CEILING } else { UPPER_CEILING }
    } else {
        CEILING
    };
    gaps.sort_by(|a, b| a.at.total_cmp(&b.at));
    Run {
        a: v(a),
        b: v(b),
        low: floor,
        high,
        thick: INSIDE,
        sides: [WHITE, WHITE],
        gaps,
    }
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

/// The oval wall of the rotunda from one angle to another, without openings.
fn arc(runs: &mut Vec<Run>, (from, to): (f32, f32), r: f32, low: f32, high: impl Fn(f32) -> f32) {
    let count = ((to - from) / 5.0).ceil().max(1.0) as usize;
    let step = (to - from) / count as f32;
    for i in 0..count {
        let (t0, t1) = (from + step * i as f32, from + step * (i + 1) as f32);
        let high = high((t0 + t1) / 2.0);
        if high - low > 0.05 {
            runs.push(Run {
                a: oval(t0, r),
                b: oval(t1, r),
                low,
                high,
                thick: INSIDE,
                sides: [WHITE, WHITE],
                gaps: Vec::new(),
            });
        }
    }
}

/// A flat part of the oval wall, from one angle to another, with an opening in its middle.
fn chord((from, to): (f32, f32), r: f32, low: f32, high: f32, width: f32, fill: Fill) -> Run {
    let (a, b) = (oval(from, r), oval(to, r));
    let gaps = vec![Gap {
        at: a.distance(b) / 2.0,
        width: width.min(a.distance(b) - 0.04),
        sill: low,
        head: low + 2.3,
        fill,
    }];
    Run {
        a,
        b,
        low,
        high,
        thick: INSIDE,
        sides: [WHITE, WHITE],
        gaps,
    }
}

/// The curved screen of a vestibule, with its two doors, from one angle to another.
fn screen(runs: &mut Vec<Run>, middle: f32, ids: [&'static str; 2]) {
    let pane = |from: f32, to: f32| {
        let mut run = chord((from, to), 1.0, 0.0, CEILING, 0.0, Fill::Window);
        run.gaps = vec![Gap {
            at: run.length() / 2.0,
            width: run.length() - 0.2,
            sill: 0.3,
            head: 2.9,
            fill: Fill::Window,
        }];
        run
    };
    runs.push(pane(middle - 18.0, middle - 11.5));
    for (from, id) in [(middle - 11.5, ids[0]), (middle + 5.5, ids[1])] {
        let into = if middle > 180.0 { 1.0 } else { -1.0 };
        runs.push(chord(
            (from, from + 6.0),
            1.0,
            0.0,
            CEILING,
            1.05,
            Fill::Door(Leaf {
                glazed: true,
                ..leaf(id, "Vestibule door", into)
            }),
        ));
    }
    runs.push(pane(middle - 5.5, middle + 5.5));
    runs.push(pane(middle + 11.5, middle + 18.0));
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

fn ground_inside(runs: &mut Vec<Run>) {
    screen(
        runs,
        270.0,
        ["tubman-vestibule-north-west", "tubman-vestibule-north-east"],
    );
    screen(
        runs,
        90.0,
        ["tubman-vestibule-south-east", "tubman-vestibule-south-west"],
    );
    // The sides of the vestibules. The south one has a door to each room beside it.
    runs.push(inner([-3.6, -13.3], [-3.6, -9.95], 0.0, vec![]));
    runs.push(inner([3.6, -13.3], [3.6, -9.95], 0.0, vec![]));
    for (x, id, label, into) in [
        (
            -3.6,
            "tubman-gallery-vestibule",
            "Door to the temporary exhibit gallery",
            1.0,
        ),
        (
            3.6,
            "tubman-classroom-south-vestibule",
            "Door to the south classroom",
            -1.0,
        ),
    ] {
        let (a, b) = ([x, 9.95], [x, 13.3]);
        runs.push(inner(
            a,
            b,
            0.0,
            vec![door(a, b, [x, 11.6], 1.0, 0.0, leaf(id, label, into))],
        ));
    }
    // The rotunda wall, clockwise from the east: fountains, classroom 109, the south vestibule, gallery 112,
    // the way to the gallery spine, the stair, the store, the north vestibule, and classroom 108.
    arc(runs, (9.9, 51.0), 1.0, 0.0, |_| CEILING);
    runs.push(chord(
        (51.0, 59.0),
        1.0,
        0.0,
        CEILING,
        1.1,
        Fill::Door(leaf("tubman-classroom-south", "Door to the south classroom", -1.0)),
    ));
    arc(runs, (59.0, 72.0), 1.0, 0.0, |_| CEILING);
    arc(runs, (108.0, 170.1), 1.0, 0.0, |_| CEILING);
    // Under the stair.
    let under = |t: f32| (on_stair(t) - 0.3).min(CEILING);
    arc(runs, (STAIR.0, 233.0), STAIR_SIDES.0, 0.0, under);
    runs.push(chord(
        (233.0, 241.0),
        STAIR_SIDES.0,
        0.0,
        CEILING,
        1.1,
        Fill::Door(leaf("tubman-store", "Door to the museum store", 1.0)),
    ));
    arc(runs, (241.0, 251.0), STAIR_SIDES.0, 0.0, under);
    runs.push(Run {
        a: oval(251.0, STAIR_SIDES.0),
        b: oval(252.0, 1.0),
        low: 0.0,
        high: CEILING,
        thick: INSIDE,
        sides: [WHITE, WHITE],
        gaps: Vec::new(),
    });
    arc(runs, (288.0, 301.0), 1.0, 0.0, |_| CEILING);
    runs.push(chord(
        (301.0, 309.0),
        1.0,
        0.0,
        CEILING,
        1.1,
        Fill::Door(leaf("tubman-classroom-north", "Door to the north classroom", 1.0)),
    ));
    arc(runs, (309.0, 350.1), 1.0, 0.0, |_| CEILING);
    // The outer side of the foot of the stair, and the wall across the space under it.
    arc(runs, (STAIR.0, UNDER_STAIR), STAIR_SIDES.1, 0.0, |t| {
        (on_stair(t) - 0.3).min(CEILING)
    });
    let across = |r| oval(UNDER_STAIR, r).into();
    runs.push(inner(across(STAIR_SIDES.0), across(STAIR_SIDES.1), 0.0, vec![]));
    runs.last_mut().unwrap().high = on_stair(UNDER_STAIR) - 0.3;
    // The museum store, with its door to the staff's rooms.
    let (a, b) = ([-14.2, -15.4], [-14.2, -7.5]);
    runs.push(inner(
        a,
        b,
        0.0,
        vec![door(
            a,
            b,
            [-14.2, -8.3],
            1.0,
            0.0,
            leaf("tubman-support-store", "Staff door from the museum store", -1.0),
        )],
    ));
    runs.push(inner([-14.2, -7.5], [-10.95, -7.5], 0.0, vec![]));
    // The lift foyer and the gallery spine.
    let (a, b) = ([-16.7, -7.5], [-14.2, -7.5]);
    runs.push(inner(
        a,
        b,
        0.0,
        vec![door(
            a,
            b,
            [-15.6, -7.5],
            1.0,
            0.0,
            leaf("tubman-support-foyer", "Staff door from the lift foyer", 1.0),
        )],
    ));
    let (a, b) = ([-16.7, -7.5], [-16.7, -1.85]);
    let pair = Leaf {
        pair: Some("tubman-foyer-store-south"),
        ..leaf("tubman-foyer-store-north", "Doors of the store by the lift", 1.0)
    };
    runs.push(inner(a, b, 0.0, vec![door(a, b, [-16.7, -5.4], 1.5, 0.0, pair)]));
    runs.push(inner([-18.0, -1.85], [-16.7, -1.85], 0.0, vec![]));
    runs.push(inner([-18.0, -1.85], [-18.0, 1.85], 0.0, vec![]));
    let (a, b) = ([-22.0, 1.85], [-11.6, 1.85]);
    let pair = Leaf {
        pair: Some("tubman-gallery-east-leaf"),
        ..leaf(
            "tubman-gallery-west-leaf",
            "Double door to the temporary exhibit gallery",
            1.0,
        )
    };
    let back = Leaf {
        pair: Some("tubman-gallery-rear-east"),
        ..leaf(
            "tubman-gallery-rear-west",
            "Double door to the gallery from the unfinished wing",
            1.0,
        )
    };
    runs.push(inner(
        a,
        b,
        0.0,
        vec![
            door(a, b, [-14.9, 1.85], 1.8, 0.0, pair),
            door(a, b, [-20.1, 1.85], 1.8, 0.0, back),
        ],
    ));
    // Gallery 112.
    runs.push(inner([-22.0, 1.85], [-22.0, 15.4], 0.0, vec![]));
    runs.push(inner([-22.0, 15.4], [-14.2, 15.4], 0.0, vec![]));
    // The north classroom, 108, and the south one, 109. Stores are walled off in their corners.
    let store = |a: [f32; 2], b: [f32; 2], at, id, label| {
        inner(a, b, 0.0, vec![door(a, b, at, 1.0, 0.0, leaf(id, label, -1.0))])
    };
    runs.push(inner([14.2, -15.4], [14.2, -13.2], 0.0, vec![]));
    runs.push(store(
        [14.2, -13.2],
        [9.0, -7.95],
        [10.0, -8.96],
        "tubman-store-108a",
        "Door to the north classroom's store",
    ));
    runs.push(inner([9.0, -7.95], oval(318.0, 1.0).into(), 0.0, vec![]));
    runs.push(inner([10.9, -9.87], [12.4, -5.9], 0.0, vec![]));
    for pair in [[14.8, 15.4], [14.8, 10.7], [11.4, 10.7], [10.2, 8.9]].windows(2) {
        runs.push(inner(pair[0], pair[1], 0.0, vec![]));
    }
    runs.push(store(
        [10.2, 8.9],
        oval(40.0, 1.0).into(),
        [9.62, 7.82],
        "tubman-store-109a",
        "Door to the south classroom's store",
    ));
    runs.push(inner([10.2, 8.9], [12.4, 6.0], 0.0, vec![]));
    // The fountains, open to the rotunda, with the restrooms on each side.
    for (z, id, label, into) in [
        (-1.8, "tubman-men", "Door to the men's room", 1.0),
        (1.8, "tubman-women", "Door to the women's room", -1.0),
    ] {
        let (a, b) = ([11.6, z], [16.8, z]);
        runs.push(inner(
            a,
            b,
            0.0,
            vec![door(a, b, [13.6, z], 1.0, 0.0, leaf(id, label, -into))],
        ));
    }
    runs.push(inner([16.8, -1.8], [16.8, 1.8], 0.0, vec![]));
    for (z, x) in [(-5.9_f32, 17.0), (6.0, 18.2)] {
        let end = OVAL.x * (1.0 - (z / OVAL.y).powi(2)).sqrt();
        runs.push(inner([end, z], [x, z], 0.0, vec![]));
        runs.push(inner([x, z], [x, 1.8_f32.copysign(z)], 0.0, vec![]));
    }
    runs.push(inner([16.8, 1.8], [18.2, 1.8], 0.0, vec![]));
}

fn upper_inside(runs: &mut Vec<Run>) {
    let ceiling = |_| UPPER_CEILING;
    // The oval wall round the balcony.
    arc(runs, (288.0, 350.1), 1.0, UPPER, ceiling);
    arc(runs, (9.9, 83.0), 1.0, UPPER, ceiling);
    let glass = Leaf {
        pair: Some("tubman-mural-west-leaf"),
        glazed: true,
        ..leaf("tubman-mural-east-leaf", "Glass doors to the mural room", -1.0)
    };
    runs.push(chord((83.0, 97.0), 1.0, UPPER, UPPER_CEILING, 2.2, Fill::Door(glass)));
    arc(runs, (97.0, 172.0), 1.0, UPPER, ceiling);
    // The landing at the head of the stair.
    runs.push(inner(
        oval(STAIR.1, STAIR_SIDES.1).into(),
        [-3.6, -12.75],
        UPPER,
        vec![],
    ));
    let (a, b) = ([3.6, -12.75], oval(288.0, 1.0).into());
    runs.push(inner(
        a,
        b,
        UPPER,
        vec![door(
            a,
            b,
            [3.62, -11.2],
            1.0,
            UPPER,
            leaf("tubman-offices-east", "Staff door to the director's corridor", -1.0),
        )],
    ));
    // Behind the stair, the wall of the classroom.
    arc(runs, (224.5, STAIR.1), STAIR_SIDES.1, UPPER, ceiling);
    // The lift foyer, the west spine, and the doors to gallery 209.
    let (a, b) = ([-16.7, -8.6], oval(224.5, STAIR_SIDES.1).into());
    runs.push(inner(
        a,
        b,
        UPPER,
        vec![door(
            a,
            b,
            [-11.3, -8.6],
            1.0,
            UPPER,
            leaf("tubman-offices-foyer", "Staff door to the offices", 1.0),
        )],
    ));
    let (a, b) = ([-16.7, -8.6], [-16.7, -1.85]);
    let pair = Leaf {
        pair: Some("tubman-open-office-south"),
        ..leaf("tubman-open-office-north", "Doors to the open office", 1.0)
    };
    runs.push(inner(a, b, UPPER, vec![door(a, b, [-16.7, -7.3], 1.6, UPPER, pair)]));
    runs.push(inner([-19.8, -1.85], [-16.7, -1.85], UPPER, vec![]));
    let (a, b) = ([-18.3, 1.85], [-11.6, 1.85]);
    let pair = Leaf {
        pair: Some("tubman-collection-west-east-leaf"),
        ..leaf(
            "tubman-collection-west-leaf",
            "Double door to the collection gallery",
            1.0,
        )
    };
    runs.push(inner(a, b, UPPER, vec![door(a, b, [-15.0, 1.85], 1.8, UPPER, pair)]));
    runs.push(inner([-18.3, 1.85], [-18.3, 17.2], UPPER, vec![]));
    // The east spine, its restrooms, the doors to the south-east gallery and the collection stores, and the stair.
    let stair = |id, into| Leaf {
        pair: None,
        ..leaf(id, "Door to the east stair", into)
    };
    let (a, b) = ([11.6, -1.8], [27.8, -1.8]);
    let stored = Leaf {
        pair: Some("tubman-storage-spine-east"),
        ..leaf("tubman-storage-spine-west", "Double door to the collection stores", 1.0)
    };
    let men = door(
        a,
        b,
        [13.0, -1.8],
        1.0,
        UPPER,
        leaf("tubman-men-upstairs", "Door to the men's room", -1.0),
    );
    runs.push(inner(
        a,
        b,
        UPPER,
        vec![
            men,
            door(a, b, [19.4, -1.8], 1.7, UPPER, stored),
            door(a, b, [27.1, -1.8], 0.9, UPPER, stair("tubman-stair-east-north", 1.0)),
        ],
    ));
    let (a, b) = ([11.6, 1.8], [27.8, 1.8]);
    let women = door(
        a,
        b,
        [13.0, 1.8],
        1.0,
        UPPER,
        leaf("tubman-women-upstairs", "Door to the women's room", 1.0),
    );
    let glass = Leaf {
        pair: Some("tubman-music-east-leaf"),
        glazed: true,
        ..leaf(
            "tubman-music-west-leaf",
            "Glass doors to the gallery of Macon's music",
            1.0,
        )
    };
    let south = door(a, b, [27.1, 1.8], 0.9, UPPER, stair("tubman-stair-east-south", -1.0));
    runs.push(inner(
        a,
        b,
        UPPER,
        vec![women, door(a, b, [19.4, 1.8], 1.7, UPPER, glass), south],
    ));
    runs.push(inner([21.8, -1.8], [21.8, 1.8], UPPER, vec![]));
    for (z, x) in [(-6.3_f32, 18.0), (6.0, 18.2)] {
        let end = OVAL.x * (1.0 - (z / OVAL.y).powi(2)).sqrt();
        runs.push(inner([end, z], [x, z], UPPER, vec![]));
        runs.push(inner([x, z], [x, 1.8_f32.copysign(z)], UPPER, vec![]));
    }
}

/// A wall with doors in it: the middle of each, its width, name, label and the side it swings to.
type Way = ([f32; 2], f32, &'static str, &'static str, f32);

fn partition(runs: &mut Vec<Run>, a: [f32; 2], b: [f32; 2], floor: f32, ways: &[Way]) {
    let gaps = ways
        .iter()
        .map(|&(at, width, id, label, into)| door(a, b, at, width, floor, leaf(id, label, into)))
        .collect();
    runs.push(inner(a, b, floor, gaps));
}

/// The same, with a pair of leaves.
fn pair(
    runs: &mut Vec<Run>,
    a: [f32; 2],
    b: [f32; 2],
    floor: f32,
    (at, width): ([f32; 2], f32),
    (id, second): (&'static str, &'static str),
    label: &'static str,
) {
    let leaf = Leaf {
        pair: Some(second),
        ..leaf(id, label, 1.0)
    };
    runs.push(inner(a, b, floor, vec![door(a, b, at, width, floor, leaf)]));
}

fn walls_along(runs: &mut Vec<Run>, floor: f32, walls: &[([f32; 2], [f32; 2])]) {
    runs.extend(walls.iter().map(|&(a, b)| inner(a, b, floor, vec![])));
}

/// The staff's side of the ground floor: plant rooms, receiving, the egress stairs, and the rooms behind the lift.
fn ground_staff(runs: &mut Vec<Run>) {
    // Receiving's west wall, with the plant rooms, the stair and the security office behind it.
    let (a, b) = ([-40.1, -17.2], [-40.1, 1.85]);
    let mechanical = Leaf {
        pair: Some("tubman-mechanical-south"),
        ..leaf("tubman-mechanical-north", "Doors to the mechanical room", 1.0)
    };
    let mut gaps = vec![
        door(a, b, [-40.1, -11.3], 1.8, 0.0, mechanical),
        door(
            a,
            b,
            [-40.1, -6.3],
            1.0,
            0.0,
            leaf("tubman-west-store", "Door to a store", 1.0),
        ),
        door(
            a,
            b,
            [-40.1, -4.2],
            1.0,
            0.0,
            leaf("tubman-stair-west-lobby", "Door to the west stair", 1.0),
        ),
        door(
            a,
            b,
            [-40.1, -2.3],
            1.0,
            0.0,
            leaf("tubman-security", "Door to the building manager and security", 1.0),
        ),
        gap(
            [-40.1, -17.2],
            [-40.1, 1.85],
            [-40.1, 0.3],
            1.2,
            (1.0, 2.2),
            Fill::Window,
        ),
    ];
    gaps.sort_by(|a, b| a.at.total_cmp(&b.at));
    runs.push(inner(a, b, 0.0, gaps));
    walls_along(
        runs,
        0.0,
        &[
            ([-47.7, -9.1], [-40.1, -9.1]),
            ([-47.7, -12.3], [-43.2, -12.3]),
            ([-43.85, -5.15], [-40.1, -5.15]),
            ([-43.85, -3.2], [-40.1, -3.2]),
        ],
    );
    partition(
        runs,
        [-43.2, -12.3],
        [-43.2, -9.1],
        0.0,
        &[(
            [-43.2, -10.8],
            0.9,
            "tubman-electric",
            "Door to the electrical room",
            1.0,
        )],
    );
    partition(
        runs,
        [-43.2, -10.15],
        [-41.6, -10.15],
        0.0,
        &[([-42.4, -10.15], 0.9, "tubman-plant-cupboard", "Door to a cupboard", 1.0)],
    );
    walls_along(runs, 0.0, &[([-41.6, -10.15], [-41.6, -9.1])]);

    // Behind the lift: managers, a toilet, the janitor, stock and the lift's machinery.
    pair(
        runs,
        [-25.45, -12.3],
        [-25.45, -1.8],
        0.0,
        ([-25.45, -7.7], 1.8),
        ("tubman-support-north", "tubman-support-south"),
        "Double door to the support rooms",
    );
    walls_along(
        runs,
        0.0,
        &[
            ([-25.45, -12.3], [-14.2, -12.3]),
            ([-25.45, -1.8], [-18.0, -1.8]),
            ([-24.2, -12.3], [-24.2, -10.6]),
            ([-25.45, -10.6], [-23.5, -10.6]),
            ([-23.5, -10.6], [-23.5, -9.0]),
        ],
    );
    partition(
        runs,
        [-25.45, -9.0],
        [-21.5, -9.0],
        0.0,
        &[([-24.5, -9.0], 0.9, "tubman-janitor", "Door to the janitor's room", -1.0)],
    );
    partition(
        runs,
        [-21.5, -12.3],
        [-21.5, -9.0],
        0.0,
        &[(
            [-21.5, -9.8],
            0.9,
            "tubman-staff-toilet",
            "Door to the staff toilet",
            1.0,
        )],
    );
    walls_along(
        runs,
        0.0,
        &[([-20.2, -12.3], [-20.2, -9.0]), ([-17.2, -12.3], [-17.2, -9.0])],
    );
    partition(
        runs,
        [-20.2, -9.0],
        [-14.2, -9.0],
        0.0,
        &[
            (
                [-19.3, -9.0],
                0.9,
                "tubman-it-manager",
                "Door to the IT manager's office",
                1.0,
            ),
            (
                [-16.2, -9.0],
                0.9,
                "tubman-store-manager",
                "Door to the store manager's office",
                1.0,
            ),
        ],
    );
    pair(
        runs,
        [-25.45, -4.85],
        [-21.7, -4.85],
        0.0,
        ([-23.4, -4.85], 1.5),
        ("tubman-inventory-west", "tubman-inventory-east"),
        "Doors to the store's stock room",
    );
    partition(
        runs,
        [-21.7, -6.45],
        [-21.7, -1.8],
        0.0,
        &[(
            [-21.7, -4.0],
            0.9,
            "tubman-inventory-machinery",
            "Door between the stock room and the lift machinery",
            1.0,
        )],
    );
    partition(
        runs,
        [-21.7, -6.45],
        [-16.7, -6.45],
        0.0,
        &[(
            [-20.8, -6.45],
            0.9,
            "tubman-lift-machinery",
            "Door to the lift machinery",
            1.0,
        )],
    );
    walls_along(
        runs,
        0.0,
        &[
            ([-19.9, -6.45], [-19.9, -1.8]),
            ([-19.9, -4.4], [-16.7, -4.4]),
            ([-19.9, -1.85], [-18.0, -1.85]),
        ],
    );
}

/// The two egress stairs: their walls through both storeys, and the walls between their flights.
fn egress(runs: &mut Vec<Run>) {
    let tall = |a, b, gaps| Run {
        high: UPPER,
        ..inner(a, b, 0.0, gaps)
    };
    let (a, b) = ([-43.85, -5.15], [-43.85, 1.85]);
    let foot = door(
        a,
        b,
        [-43.85, -4.4],
        1.0,
        0.0,
        leaf("tubman-stair-west-foot", "Door to the west stair", 1.0),
    );
    runs.push(tall(a, b, vec![foot]));
    let head = door(
        a,
        b,
        [-43.85, -4.4],
        1.0,
        UPPER,
        leaf("tubman-stair-west-head", "Door to the west stair", 1.0),
    );
    runs.push(inner(a, b, UPPER, vec![head]));
    runs.push(tall([-47.7, -5.15], [-43.85, -5.15], vec![]));
    walls_along(runs, UPPER, &[([-47.7, 1.85], [-43.85, 1.85])]);
    runs.push(tall([21.8, -1.8], [21.8, 1.8], vec![]));
    for (z, id, into) in [
        (-1.8, "tubman-stair-east-foot-north", -1.0),
        (1.8, "tubman-stair-east-foot-south", 1.0),
    ] {
        let (a, b) = ([21.8, z], [27.8, z]);
        runs.push(tall(
            a,
            b,
            vec![door(
                a,
                b,
                [22.35, z],
                0.9,
                0.0,
                leaf(id, "Door to the east stair", into),
            )],
        ));
    }
    // Between the flights, to the height of a rail above the upper floor.
    for (a, b) in [([-45.7, -3.6], [-45.7, 0.4]), ([22.9, 0.0], [26.55, 0.0])] {
        runs.push(Run {
            high: UPPER + 1.05,
            thick: 0.12,
            ..inner(a, b, 0.0, vec![])
        });
    }
}

/// The west wing upstairs, as built out for the hall: corridors, dressing rooms, toilets, stores, the booth, and
/// behind them the plant and the offices.
fn upper_west(runs: &mut Vec<Run>) {
    // The plant at the far west and in the middle, north of the egress corridor.
    pair(
        runs,
        [-47.7, -5.15],
        [-40.25, -5.15],
        UPPER,
        ([-42.1, -5.15], 1.8),
        ("tubman-plant-west", "tubman-plant-east"),
        "Double door to the west plant room",
    );
    walls_along(runs, UPPER, &[([-40.25, -17.2], [-40.25, -5.15])]);
    pair(
        runs,
        [-40.25, -6.75],
        [-25.5, -6.75],
        UPPER,
        ([-31.5, -6.75], 1.8),
        ("tubman-mechanical-up-west", "tubman-mechanical-up-east"),
        "Double door to the mechanical room",
    );
    // The corridor's south side, and the door of the lobby by the lift.
    walls_along(
        runs,
        UPPER,
        &[
            ([-43.85, -3.1], [-39.0, -3.1]),
            ([-39.0, -3.1], [-37.3, -4.85]),
            ([-28.6, -4.85], [-26.8, -3.1]),
        ],
    );
    partition(
        runs,
        [-37.3, -4.85],
        [-28.6, -4.85],
        UPPER,
        &[(
            [-31.5, -4.85],
            1.2,
            "tubman-corridor-246",
            "Door to the egress corridor",
            -1.0,
        )],
    );
    partition(
        runs,
        [-26.8, -3.1],
        [-19.8, -3.1],
        UPPER,
        &[(
            [-21.0, -3.1],
            1.0,
            "tubman-corridor-lobby",
            "Door to the egress corridor",
            -1.0,
        )],
    );
    walls_along(runs, UPPER, &[([-19.8, -4.85], [-19.8, -1.85])]);
    // Dressing rooms, their toilets, the corridor to the hall, the store and the preparation room.
    let (a, b) = ([-40.25, -3.1], [-40.25, 2.6]);
    let men = door(
        a,
        b,
        [-40.25, -2.2],
        0.9,
        UPPER,
        leaf("tubman-dressing-men", "Door to the men's dressing room", 1.0),
    );
    runs.push(inner(
        a,
        b,
        UPPER,
        vec![
            men,
            door(
                a,
                b,
                [-40.25, -0.3],
                0.9,
                UPPER,
                leaf("tubman-dressing-women", "Door to the women's dressing room", 1.0),
            ),
        ],
    ));
    walls_along(
        runs,
        UPPER,
        &[([-40.25, -1.1], [-34.4, -1.1]), ([-34.4, -1.1], [-32.6, -1.1])],
    );
    let (a, b) = ([-34.4, -4.85], [-34.4, 2.6]);
    let men = door(
        a,
        b,
        [-34.4, -2.6],
        0.9,
        UPPER,
        leaf("tubman-dressing-toilet-men", "Door to the performers' toilet", -1.0),
    );
    runs.push(inner(
        a,
        b,
        UPPER,
        vec![
            men,
            door(
                a,
                b,
                [-34.4, 1.0],
                0.9,
                UPPER,
                leaf("tubman-dressing-toilet-women", "Door to the performers' toilet", -1.0),
            ),
        ],
    ));
    walls_along(runs, UPPER, &[([-32.6, -4.85], [-32.6, 2.6])]);
    pair(
        runs,
        [-30.4, -4.85],
        [-30.4, 2.6],
        UPPER,
        ([-30.4, -1.1], 1.6),
        ("tubman-hall-store-north", "tubman-hall-store-south"),
        "Double door to the hall's store",
    );
    walls_along(runs, UPPER, &[([-25.6, -3.1], [-25.6, 2.6])]);
    partition(
        runs,
        [-22.0, -3.1],
        [-22.0, 2.6],
        UPPER,
        &[(
            [-22.0, -0.9],
            1.0,
            "tubman-prep-lobby",
            "Door to the preparation room",
            -1.0,
        )],
    );
    let (a, b) = ([-40.25, 2.6], [-22.0, 2.6]);
    let to_hall = Leaf {
        pair: Some("tubman-hall-corridor-east"),
        ..leaf("tubman-hall-corridor-west", "Double door to the hall", 1.0)
    };
    let prep = door(
        a,
        b,
        [-24.0, 2.6],
        1.0,
        UPPER,
        leaf("tubman-prep-hall", "Door to the preparation room", -1.0),
    );
    runs.push(inner(
        a,
        b,
        UPPER,
        vec![door(a, b, [-31.5, 2.6], 1.6, UPPER, to_hall), prep],
    ));
    pair(
        runs,
        [-22.0, 1.75],
        [-18.3, 1.75],
        UPPER,
        ([-20.3, 1.75], 1.8),
        ("tubman-hall-west-leaf", "tubman-hall-east-leaf"),
        "Double door to the hall",
    );
    // The vestibule of the west stair and the room behind the stage.
    partition(runs, [-43.85, -3.1], [-40.25, -3.1], UPPER, &[]);
    partition(
        runs,
        [-42.2, 2.6],
        [-40.25, 2.6],
        UPPER,
        &[(
            [-41.2, 2.6],
            1.0,
            "tubman-hall-vestibule",
            "Door from the hall to the west stair",
            -1.0,
        )],
    );
    walls_along(runs, UPPER, &[([-42.2, 2.6], [-42.2, 4.4])]);
    let (a, b) = ([-47.7, 4.4], [-42.2, 4.4]);
    let onto = door(
        a,
        b,
        [-46.5, 4.4],
        1.1,
        UPPER + 0.4,
        leaf("tubman-stage", "Door onto the stage", -1.0),
    );
    runs.push(inner(a, b, UPPER, vec![onto]));
    // The control booth, raised, with its window over the hall.
    let glass = |a, b, gaps| Run {
        high: WEST_CEILING,
        ..inner(a, b, UPPER, gaps)
    };
    let (a, b) = ([BOOTH[0], BOOTH[1]], [BOOTH[0], BOOTH[3]]);
    runs.push(glass(
        a,
        b,
        vec![gap(
            a,
            b,
            [BOOTH[0], 9.85],
            5.6,
            (UPPER + BOOTH_UP + 0.9, UPPER + BOOTH_UP + 2.1),
            Fill::Window,
        )],
    ));
    walls_along(runs, UPPER, &[([BOOTH[0], BOOTH[1]], [-18.3, BOOTH[1]])]);
    let (a, b) = ([BOOTH[0], BOOTH[3]], [-18.3, BOOTH[3]]);
    runs.push(glass(
        a,
        b,
        vec![door(
            a,
            b,
            [-19.15, BOOTH[3]],
            0.9,
            UPPER + BOOTH_UP,
            leaf("tubman-booth", "Door to the control booth", -1.0),
        )],
    ));
    // The stores and the electrical cupboard by the lift.
    partition(
        runs,
        [-23.6, -6.35],
        [-23.6, -4.85],
        UPPER,
        &[([-23.6, -5.6], 0.8, "tubman-store-232a", "Door to a store", 1.0)],
    );
    walls_along(
        runs,
        UPPER,
        &[
            ([-23.6, -6.35], [-19.9, -6.35]),
            ([-23.6, -4.85], [-19.9, -4.85]),
            ([-19.9, -6.35], [-19.9, -4.85]),
            ([-19.9, -4.35], [-19.9, -4.85]),
            ([-18.1, -6.35], [-18.1, -4.35]),
            ([-19.8, -4.35], [-16.7, -4.35]),
        ],
    );
    partition(
        runs,
        [-19.9, -6.35],
        [-18.1, -6.35],
        UPPER,
        &[(
            [-19.0, -6.35],
            0.9,
            "tubman-electric-up",
            "Door to the electrical cupboard",
            1.0,
        )],
    );
    walls_along(runs, UPPER, &[([-25.5, -6.75], [-25.5, -6.6])]);
    partition(
        runs,
        [-25.5, -6.75],
        [-25.5, -3.1],
        UPPER,
        &[(
            [-25.5, -5.6],
            1.0,
            "tubman-open-office-corridor",
            "Door to the open office",
            -1.0,
        )],
    );
    // The row of offices on the front, their corridor, the open office and the break room.
    walls_along(runs, UPPER, &[([-25.5, -17.2], [-25.5, -6.75])]);
    for x in [-22.2, -18.35, -15.25, -11.9] {
        walls_along(runs, UPPER, &[([x, -17.2], [x, -13.4])]);
    }
    let office = "Door to an office";
    partition(
        runs,
        [-25.5, -13.4],
        [-11.9, -13.4],
        UPPER,
        &[
            ([-22.85, -13.4], 1.0, "tubman-office-230", office, -1.0),
            ([-20.9, -13.4], 1.0, "tubman-office-229", office, -1.0),
            ([-17.4, -13.4], 1.0, "tubman-office-228", office, -1.0),
            ([-14.4, -13.4], 1.0, "tubman-office-227", office, -1.0),
        ],
    );
    walls_along(
        runs,
        UPPER,
        &[
            ([-11.9, -13.4], [-11.9, -11.9]),
            ([-11.9, -11.9], [-10.6, -11.9]),
            ([-18.35, -11.75], [-16.9, -11.75]),
            ([-16.9, -11.75], [-16.9, -10.6]),
            ([-16.9, -10.6], [-18.35, -10.6]),
            ([-18.35, -11.75], [-18.35, -10.6]),
        ],
    );
    walls_along(
        runs,
        UPPER,
        &[([-16.7, -11.5], [-16.7, -8.6]), ([-12.6, -11.5], [-12.6, -8.6])],
    );
    partition(
        runs,
        [-16.7, -11.5],
        [-12.6, -11.5],
        UPPER,
        &[([-14.2, -11.5], 0.9, "tubman-break-room", "Door to the break room", 1.0)],
    );
    partition(
        runs,
        [-10.6, -15.4],
        [-10.6, -8.6],
        UPPER,
        &[
            ([-10.6, -14.4], 0.8, "tubman-store-225", "Door to a store", 1.0),
            (
                [-10.6, -10.6],
                0.9,
                "tubman-classroom-up",
                "Door to the upstairs classroom",
                1.0,
            ),
        ],
    );
    walls_along(
        runs,
        UPPER,
        &[
            ([-10.6, -17.2], [-10.6, -15.4]),
            ([-11.9, -17.2], [-11.9, -13.4]),
            ([-11.9, -13.4], [-10.6, -13.4]),
        ],
    );
    walls_along(runs, UPPER, &[([-10.6, -8.6], [-9.85, -8.6])]);
}

/// The east wing upstairs: the director, three offices, their corridor and the collection stores.
fn upper_east(runs: &mut Vec<Run>) {
    partition(
        runs,
        [3.6, -12.2],
        [11.1, -12.2],
        UPPER,
        &[(
            [10.2, -12.2],
            0.9,
            "tubman-director",
            "Door to the director's office",
            -1.0,
        )],
    );
    for x in [11.1, 14.7, 18.1, 21.6] {
        walls_along(runs, UPPER, &[([x, -16.8], [x, -13.5])]);
    }
    walls_along(runs, UPPER, &[([11.1, -13.5], [11.1, -12.2])]);
    let office = "Door to an office";
    partition(
        runs,
        [11.1, -13.5],
        [21.6, -13.5],
        UPPER,
        &[
            ([12.4, -13.5], 1.0, "tubman-office-216", office, -1.0),
            ([15.4, -13.5], 1.0, "tubman-office-217", office, -1.0),
            ([18.8, -13.5], 1.0, "tubman-office-218", office, -1.0),
        ],
    );
    // Stores for the collection, on both sides of their corridor.
    walls_along(
        runs,
        UPPER,
        &[([4.0, -10.4], [11.2, -10.4]), ([11.2, -11.1], [18.5, -11.1])],
    );
    partition(
        runs,
        [11.2, -11.1],
        [11.2, -6.3],
        UPPER,
        &[([11.2, -9.0], 0.9, "tubman-storage-221", "Door to a store", 1.0)],
    );
    pair(
        runs,
        [18.5, -11.1],
        [18.5, -6.3],
        UPPER,
        ([18.5, -8.8], 1.6),
        ("tubman-storage-222-north", "tubman-storage-222-south"),
        "Double door to the collection store",
    );
    walls_along(runs, UPPER, &[([18.0, -6.3], [18.5, -6.3])]);
    partition(
        runs,
        [20.4, -13.5],
        [20.4, -5.9],
        UPPER,
        &[(
            [20.4, -11.2],
            1.0,
            "tubman-storage-223-corridor",
            "Door to the picture store",
            1.0,
        )],
    );
    pair(
        runs,
        [20.4, -5.9],
        [27.8, -5.9],
        UPPER,
        ([22.3, -5.9], 1.8),
        ("tubman-storage-223-west", "tubman-storage-223-east"),
        "Double door to the picture store",
    );
    // The closets of the south gallery, between the oval and the wings.
    for (x, id) in [(-1.0, "tubman-closet-213"), (1.0, "tubman-closet-213a")] {
        walls_along(runs, UPPER, &[([11.0 * x, 3.85], [11.0 * x, 9.1])]);
        partition(
            runs,
            [11.0 * x, 9.1],
            [5.9 * x, 9.1],
            UPPER,
            &[([9.8 * x, 9.1], 0.9, id, "Door to a closet of the gallery", 1.0)],
        );
    }
}

/// Every wall.
pub(super) fn runs() -> Vec<Run> {
    let mut runs = Vec::new();
    ground_outside(&mut runs);
    upper_outside(&mut runs);
    ground_inside(&mut runs);
    upper_inside(&mut runs);
    ground_staff(&mut runs);
    egress(&mut runs);
    upper_west(&mut runs);
    upper_east(&mut runs);
    runs
}

/// What stands on a floor.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Thing {
    Bench,
    Desk,
    Counter,
    Shelves,
    Table,
    Chair,
    /// A painting on an easel.
    Easel,
    /// A work of art on a white plinth.
    Plinth,
    /// A glass case on a white stand.
    Case,
    /// A low reading rail.
    Rail,
    /// A free-standing white panel with a picture on each side.
    Panel,
    Piano,
    Harriet,
    Lions,
    Ironwork,
    Stage,
    /// The desk of the control booth.
    Console,
    Stall,
    Basins,
    /// A toilet, with its tank to the south (1) or to the north (-1).
    Toilet(i8),
    Urinal,
    Fountain,
    Vending,
    /// A boiler, air handler or other machine.
    Machine,
    /// An electrical cabinet.
    Cabinet,
    /// Crates and boxes.
    Boxes,
    /// A rack of clothes in the store.
    Clothes,
    /// A dressing table with its mirror.
    Vanity,
    /// A steel column of the shell.
    Post,
    /// The V of the glass case by the lift upstairs.
    Vitrine,
    /// A big flat screen on a stand.
    Screen,
}

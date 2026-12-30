//! The inside of the Hall of Fame: its walls, floors, stairs and doors. One list of walls with their openings
//! gives what is drawn and what is solid.
//!
//! Places are in the block coordinates of the map, x running east and z south, and heights are above `GROUND`.

use super::*;

/// The theatre, whose floor falls from the door to a pit in front of the stage.
pub(super) const THEATRE: [f32; 4] = [517.0, 83.0, 531.0, 97.0];
pub(super) const PIT: f32 = -2.7;

/// The doors of the toilets, from and to along x, and of the research centre.
pub(super) const TOILET_DOORS: [(f32, f32); 2] = [(469.4, 470.6), (473.4, 474.6)];
pub(super) const RESEARCH_DOOR: (f32, f32) = (514.8, 516.2);

/// The height of a height inside, above the lab's floor.
pub(super) fn y(height: f32) -> f32 {
    GROUND + height
}

/// Something solid, and drawn unless it has no paint: a box `size` along `along`, up, and across.
pub(super) struct Piece {
    pub at: Vec2,
    pub along: Vec2,
    pub size: Vec2,
    pub low: f32,
    pub high: f32,
    pub mat: Option<Mat>,
}

/// An opening in a wall: from and to along it, and from and to in height.
type Gap = (f32, f32, f32, f32);

/// The front windows, which are glazed and not to be walked through: from and to along x, the sill and the head.
pub(super) const FRONT_WINDOWS: [Gap; 3] = [
    (498.9, 500.1, 5.0, 8.2),
    (502.8, 508.2, 5.0, 9.7),
    (510.9, 512.1, 5.0, 8.2),
];
/// The window wall behind the stair, with the arched one above it.
pub(super) const STAIR_WINDOW: Gap = (500.0, 511.0, 2.6, 9.6);

/// The two pairs of front doors, from and to along x.
pub(super) const FRONT_DOORS: [(f32, f32); 2] = [(502.6, 504.8), (506.2, 508.4)];
pub(super) const DOOR_HEAD: f32 = 2.8;

/// The floor under the arcade: along the front, and round the west end.
pub(super) const ARCADE_FLOORS: [[f32; 4]; 2] = [[451.3, 108.0, 533.3, 111.0], [451.3, 80.8, 454.3, 108.0]];

pub(super) fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(outline(THEATRE), y(PIT))]
}

/// The doors, each pair by the two ends of its opening.
pub(super) struct Pair {
    ids: [&'static str; 2],
    label: &'static str,
    from: Vec2,
    to: Vec2,
    into: Vec2,
    floor: f32,
    mat: Mat,
    panes: usize,
}

pub(super) fn pairs() -> [Pair; 9] {
    let v = Vec2::new;
    let pair = |ids, label, from, to, into, mat, panes| Pair {
        ids,
        label,
        from,
        to,
        into,
        floor: 0.0,
        mat,
        panes,
    };
    let [(a, b), (c, d)] = FRONT_DOORS;
    [
        pair(
            ["gshf-front-west", "gshf-front-west-2"],
            "Front doors of the Hall of Fame",
            v(a, 107.8),
            v(b, 107.8),
            Vec2::NEG_Y,
            Mat::Metal,
            2,
        ),
        pair(
            ["gshf-front-east", "gshf-front-east-2"],
            "Front doors of the Hall of Fame",
            v(c, 107.8),
            v(d, 107.8),
            Vec2::NEG_Y,
            Mat::Metal,
            2,
        ),
        pair(
            ["gshf-shop", "gshf-shop-2"],
            "Doors of the Locker Room shop",
            v(497.0, 104.9),
            v(497.0, 106.7),
            Vec2::NEG_X,
            Mat::Ivy,
            2,
        ),
        pair(
            ["gshf-office", "gshf-office-2"],
            "Office doors",
            v(514.0, 104.6),
            v(514.0, 106.4),
            Vec2::X,
            Mat::Charcoal,
            2,
        ),
        pair(
            ["gshf-theatre", "gshf-theatre-2"],
            "Theatre doors",
            v(517.8, 97.0),
            v(519.6, 97.0),
            Vec2::NEG_Y,
            Mat::Ivy,
            0,
        ),
        pair(
            ["gshf-georgia-room", "gshf-georgia-room-2"],
            "Doors of the Georgia Room",
            v(482.0, 91.0),
            v(484.0, 91.0),
            Vec2::NEG_Y,
            Mat::Charcoal,
            0,
        ),
        pair(
            ["gshf-play-exit", "gshf-play-exit-2"],
            "Exit doors of the play area",
            v(454.5, 94.0),
            v(454.5, 96.0),
            Vec2::X,
            Mat::Metal,
            2,
        ),
        pair(
            ["gshf-club", "gshf-club-2"],
            "Doors of the Club Room",
            v(526.5, 101.0),
            v(528.3, 101.0),
            Vec2::Y,
            Mat::Charcoal,
            2,
        ),
        Pair {
            floor: UPSTAIRS,
            ..pair(
                ["gshf-conference", "gshf-conference-2"],
                "Doors of the conference room",
                v(514.0, 104.9),
                v(514.0, 106.7),
                Vec2::X,
                Mat::Charcoal,
                0,
            )
        },
    ]
}

/// The doors of one leaf: its id and label, its hinge, the other end of its opening, and the side it opens to.
fn singles() -> [(&'static str, &'static str, Vec2, Vec2, Vec2, Mat); 4] {
    let v = Vec2::new;
    let [men, women] = TOILET_DOORS;
    [
        (
            "gshf-men",
            "Men's room door",
            v(men.0, 91.0),
            v(men.1, 91.0),
            Vec2::NEG_Y,
            Mat::Charcoal,
        ),
        (
            "gshf-women",
            "Women's room door",
            v(women.0, 91.0),
            v(women.1, 91.0),
            Vec2::NEG_Y,
            Mat::Charcoal,
        ),
        (
            "gshf-research",
            "Research centre door",
            v(RESEARCH_DOOR.0, 97.0),
            v(RESEARCH_DOOR.1, 97.0),
            Vec2::NEG_Y,
            Mat::Ivy,
        ),
        (
            "gshf-kitchen",
            "Kitchen door",
            v(492.0, 87.7),
            v(492.0, 86.5),
            Vec2::X,
            Mat::Steel,
        ),
    ]
}

pub(super) fn doors() -> Vec<Door> {
    let leaf = |id, label, hinge: Vec2, along: Vec2, into, floor: f32, width, height, mat, panes| Door {
        id,
        label,
        hinge: Vec3::new(hinge.x, y(floor + 0.01), hinge.y),
        along,
        into,
        width,
        height,
        mat,
        panes,
        open: false,
    };
    let mut doors: Vec<_> = pairs()
        .into_iter()
        .flat_map(|pair| {
            let along = (pair.to - pair.from).normalize();
            let width = pair.from.distance(pair.to) / 2.0;
            let height = if pair.mat == Mat::Metal { DOOR_HEAD - 0.03 } else { 2.65 };
            [(pair.ids[0], pair.from, along), (pair.ids[1], pair.to, -along)].map(|(id, hinge, along)| {
                leaf(
                    id, pair.label, hinge, along, pair.into, pair.floor, width, height, pair.mat, pair.panes,
                )
            })
        })
        .collect();
    doors.extend(singles().map(|(id, label, hinge, end, into, mat)| {
        leaf(
            id,
            label,
            hinge,
            (end - hinge).normalize(),
            into,
            0.0,
            hinge.distance(end),
            2.65,
            mat,
            0,
        )
    }));
    doors
}

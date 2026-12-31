//! Biscuit & Banjo Restaurant, 807 Forsyth Street, with the mural on its parking lot side and the dining room inside, and
//! the two-storey buildings that it shares a roof line with.
//!
//! Places in the restaurant are given as `d`, metres back from the front wall along the mural, and `s`, metres
//! in from the mural wall. Heights are above the dining room's floor.

mod mural;
mod outside;

use crate::city::{
    world::parcel::{Detail, Door, Evidence, Known, Parcel},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0545", "Q074-0544"],
    address: "807 Forsyth St",
    evidence: &[
        Evidence {
            what: "Outline of the building",
            known: Known::Seen,
            from: "OpenStreetMap ways 985512491 and 170562393",
        },
        Evidence {
            what: "Heights of the roofs",
            known: Known::Measured,
            from: "USGS lidar survey, 2018 (roofs at 7 and 8.5 m)",
        },
        Evidence {
            what: "Position and size of the painted wall. The public mural is original artwork.",
            known: Known::Seen,
            from: "Photos of the mural by Steven Teller Arts, goroundmedia.com, 2022",
        },
        Evidence {
            what: "Dining room: brick and yellow walls, post, tables, chairs, framed pictures, red disc, chalkboard and counter",
            known: Known::Seen,
            from: "Four photos on familydestinationsguide.com and one on Wikimedia Commons",
        },
        Evidence {
            what: "Where each thing stands in the dining room, its width and length, and the height of the ceiling",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Green awning, hanging sign and plaque on the front",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons and goroundmedia.com",
        },
        Evidence {
            what: "The dining room's floor level with the sidewalk at the front, though the land climbs behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Places of the front door and windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Lamps that light the mural",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Window air conditioners and planter at 807, four pairs of upper windows and cream bands at 811",
            known: Known::Seen,
            from: "Street photograph of March 2022, notes/forsyth-and-high.md in the research cache",
        },
        Evidence {
            what: "Roof equipment, skylights and hatches on the adjoining buildings",
            known: Known::Measured,
            from: "County aerial photo of 2025, within a meter",
        },
        Evidence {
            what: "Heights of the roof equipment, exact window spacing and sides that face no street",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-368.5, 535.7),
    open_ground: false,

    doors,

    cellars,
    tops,

    contents: Scene::hh_restaurant,
    ground: |_, _| {},
};

/// The front corner on the mural's side, and the far corner of the mural.
const CORNER: Vec2 = Vec2::new(-361.0, 538.7);
const FAR: Vec2 = Vec2::new(-374.4, 522.9);
/// The front corner on the other side of the restaurant.
const INNER: Vec2 = Vec2::new(-367.1, 543.7);

const LENGTH: f32 = 20.72;
const WIDTH: f32 = 7.9;
/// The back wall of the dining room.
const BACK: f32 = 13.9;
const WALL: f32 = 0.25;
/// Where the front door is along the front wall.
const DOOR: [f32; 2] = [1.5, 2.6];
const ROOF: f32 = 7.2;

fn back() -> Vec2 {
    (FAR - CORNER).normalize()
}

/// Square to `back`, towards the other side. Boxes and pictures must agree on it, or one cuts into the other.
fn across() -> Vec2 {
    let square = back().perp();
    square * square.dot(INNER - CORNER).signum()
}

fn place(d: f32, s: f32) -> Vec2 {
    CORNER + back() * d + across() * s
}

/// The height of the dining room's floor: the sidewalk at its front door. The land climbs behind, so the
/// ground is cut away under the room.
fn floor() -> f32 {
    map::ground(place(-0.1, (DOOR[0] + DOOR[1]) / 2.0)) + 0.02
}

/// How far the land climbs for each metre back along the mural.
fn rise() -> f32 {
    (map::ground(place(12.0, 0.0)) - map::ground(place(0.0, 0.0))) / 12.0
}

/// The dining room's floor, cut into the slope.
fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(plan([0.0, BACK, 0.0, WIDTH]), floor())]
}

fn spot(d: f32, s: f32, height: f32) -> Vec3 {
    let p = place(d, s);
    Vec3::new(p.x, floor() + height, p.y)
}

fn flat(way: Vec2) -> Vec3 {
    Vec3::new(way.x, 0.0, way.y)
}

/// An outline with a positive area, as walls and roofs need it.
fn wound(mut points: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    let area: f32 = (0..points.len())
        .map(|i| Vec2::from(points[i]).perp_dot(Vec2::from(points[(i + 1) % points.len()])))
        .sum();
    if area < 0.0 {
        points.reverse();
    }
    points
}

/// The plan of a box in the restaurant.
fn plan([d0, d1, s0, s1]: [f32; 4]) -> Vec<[f32; 2]> {
    wound(
        [(d0, s0), (d1, s0), (d1, s1), (d0, s1)]
            .map(|(d, s)| place(d, s).into())
            .to_vec(),
    )
}

/// The kitchen and back rooms behind the restaurant.
fn rear() -> Vec<[f32; 2]> {
    wound(vec![
        place(BACK, 0.0).into(),
        FAR.into(),
        [-380.5, 522.8],
        [-380.6, 526.5],
        [-377.3, 530.7],
        place(BACK, WIDTH).into(),
    ])
}

/// The buildings on the far side of the restaurant.
fn neighbour() -> Vec<[f32; 2]> {
    wound(vec![
        INNER.into(),
        [-379.3, 553.2],
        [-389.4, 540.2],
        [-377.3, 530.7],
        place(BACK, WIDTH).into(),
    ])
}

fn doors() -> Vec<Door> {
    vec![Door {
        id: "hh_front",
        label: "Biscuit & Banjo front door",
        hinge: spot(WALL / 2.0, DOOR[0], 0.0),
        along: across(),
        into: back(),
        width: DOOR[1] - DOOR[0],
        height: 2.25,
        mat: Mat::Ivy,
        panes: 1,
        open: false,
    }]
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (plan([0.0, BACK, 0.0, WIDTH]), floor() + ROOF + 0.3),
        (rear(), floor() + ROOF + 0.3),
        (neighbour(), floor() + outside::NEIGHBOUR),
    ]
}

impl Scene {
    fn hh_restaurant(&mut self) {
        self.go_to(CORNER.into());
        self.hh_restaurant_outside(2.5);
    }

    /// A box in the restaurant.
    fn hh_room_box(&mut self, mat: Mat, [d0, d1, s0, s1]: [f32; 4], y0: f32, y1: f32) {
        let middle = spot((d0 + d1) / 2.0, (s0 + s1) / 2.0, (y0 + y1) / 2.0);
        self.mat(mat)
            .block(middle, flat(back()), Vec3::new(d1 - d0, y1 - y0, s1 - s0));
    }
}

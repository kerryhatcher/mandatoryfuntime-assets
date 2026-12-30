//! 301 Cherry Street: the Georgia Sports Hall of Fame of 1999, built to look like an old ballpark. Red
//! brick under a green metal roof, a steel truss over the arched entrance, and a glass lantern on a tower.
//!
//! The plan is from OpenStreetMap and the county's aerial photo, the heights are from the USGS lidar
//! survey, and the front is from street photos. Places are in the block coordinates of the map. Heights are
//! above the ground at the front door, but inside they are above the ground floor, `GROUND`.
//!
//! Inside, the rooms follow a visitor's walkthrough video and photos, but there is no plan: see
//! `docs/research/sports-hall-of-fame.md`, and `evidence` below for what is guessed.

mod building;
mod inside;

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0309"],
    address: "301 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan of the walls and roof, the tower's place and the garden walls",
            known: Known::Measured,
            from: "OpenStreetMap and the Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Heights of the eaves, ridge, tower, lantern and canopy",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Front: truss gable, arched window, piers, canopy and its words, doors and arches",
            known: Known::Seen,
            from: "Google Street View of 2024, from the owner",
        },
        Evidence {
            what: "Built to look like a ballpark of about 1900, red brick and green roof, opened 1999",
            known: Known::Seen,
            from: "georgiasportshalloffame.com",
        },
        Evidence {
            what: "Front: the arches are a one-storey arcade forward of a set-back upper wall, open at the west end",
            known: Known::Seen,
            from: "Aerial photo on georgiasportshalloffame.com, and a drone video by Drone13",
        },
        Evidence {
            what: "Depth and height of the arcade, the number of its arches, and how far it runs round the west end",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Entrance with a ballpark mural facing the doors, two-storey rotunda with brick piers and a floor seal, stair against a window wall, gift shop to the left and office to the right",
            known: Known::Seen,
            from: "Walkthrough video by TravelTimeMemos, and site photos",
        },
        Evidence {
            what: "Theatre with a corridor beside the office, steep seats entered from the top; Hall of Fame corridor with a truss roof; stock car, court and football pen",
            known: Known::Seen,
            from: "The same video, and The Macon Newsroom's photos of 2021",
        },
        Evidence {
            what: "Upstairs: rotunda balcony, arched window with a gold statue, collegiate, high school and Olympic galleries, media desk",
            known: Known::Seen,
            from: "The same video and photos",
        },
        Evidence {
            what: "Which way the rooms lie from each other (north is the side away from the doors), and every size, height and door inside",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Number of piers and theatre rows, the floor-to-floor height, and the room for receptions (the Georgia Room) and where it is",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "That there are a lift, a Club Room 30 ft square, a catering kitchen, a conference room for 15 and a research centre",
            known: Known::Seen,
            from: "Small Market Meetings, 2020, and Wikipedia: see the research notes",
        },
        Evidence {
            what: "Where the lift, toilets, Club Room, kitchen, conference room and research centre are, their sizes, doors and furnishings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Georgia Room: tan panels, cream pilasters, chandeliers, black doors, a screen and tables in rows",
            known: Known::Seen,
            from: "Site photos of a meeting and a party",
        },
        Evidence {
            what: "Ticket windows beside the front doors and the admissions desk in the lobby: the building is said to have old-style ticket booths, but no picture shows them",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Curved cream walls round the rotunda, the television over the blue case, and the beams and lamps under the canopy",
            known: Known::Seen,
            from: "The walkthrough video and site photos",
        },
        Evidence {
            what: "Three flagpoles, a planted bed, benches, lamp posts and grass on the west lawn",
            known: Known::Seen,
            from: "Site photo from above on georgiasportshalloffame.com",
        },
        Evidence {
            what: "Exact places of the things on the lawn",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Exhibits, murals, signs and statues: simple shapes of our own, and not copies",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Number and spacing of the bays and windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows of the back and the two ends",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Height of the garden walls, and the stone posts on the lawn",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    open_ground: false,

    at: Vec2::new(480.0, 96.0),

    cellars: inside::cellars,
    doors: inside::doors,

    tops,

    contents: Scene::sports_hall,
    ground: Scene::sports_hall_walk,
};

/// The outline on the map, which the arcade fills out to, and the walls of the building within it: the arcade
/// runs along the front and round the west end.
const PLOT: [f32; 4] = [451.3, 80.8, 533.3, 111.0];
const WALLS: [f32; 4] = [454.3, 80.8, 533.3, 108.0];
/// The middle of the entrance, along x.
const MIDDLE: f32 = 505.5;
/// The tower, and the glass lantern on it.
const TOWER: [f32; 4] = [496.2, 86.5, 514.2, 104.5];
const LANTERN: [f32; 4] = [500.2, 90.5, 510.2, 100.5];
/// The brick piers of the entrance, as distances from its middle.
const PIERS: [f32; 4] = [-8.0, -3.9, 3.9, 8.0];
/// The ground floor, and the floor above it, above the lab's floor. Heights inside are above `GROUND`.
const GROUND: f32 = -3.05;
const UPSTAIRS: f32 = 4.5;
/// The brick walls that reach out from the building into the gardens.
const GARDEN_WALLS: [[f32; 4]; 2] = [[444.0, 109.0, 451.3, 109.7], [533.3, 108.6, 538.0, 109.3]];
/// The stone posts at the corners of the lawn.
const POSTS: [[f32; 2]; 2] = [[532.0, 134.0], [532.0, 165.0]];

/// The west lawn: the three flagpoles, the planted bed they stand in, the benches and the lamp posts.
const FLAGPOLES: [[f32; 2]; 3] = [[462.0, 119.0], [464.8, 119.0], [467.6, 119.0]];
const BED: [f32; 4] = [452.5, 113.0, 470.0, 125.0];
const BENCHES: [[f32; 2]; 3] = [[476.0, 124.0], [484.0, 124.0], [492.0, 124.0]];
const LAMP_POSTS: [[f32; 2]; 3] = [[472.0, 128.0], [488.0, 128.0], [521.0, 128.0]];
/// The grass on each side of the walk to the door.
const LAWNS: [[f32; 4]; 2] = [[451.5, 111.2, 497.4, 133.0], [513.6, 111.2, 532.5, 133.0]];

/// The height of the ground at the front door.
fn floor() -> f32 {
    map::ground(Vec2::new(MIDDLE, 117.0))
}

fn outline([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (outline(PLOT), floor() + 15.8),
        (outline(TOWER), floor() + 19.4),
        (outline(LANTERN), floor() + 24.4),
    ]
}

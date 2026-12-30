//! Terminal Station, 200 Cherry Street, on 5th Street at the end of Cherry Street: Alfred Fellheimer's
//! railroad station of 1916. A limestone block of three storeys with red tile roofs, the entrance with its
//! four columns and four eagles in the middle, low wings and the concourse behind, and the old chimney.
//!
//! The plan is from OpenStreetMap and the county's aerial photo, the heights are from the USGS lidar survey,
//! and the front is from street photos. Places are in the block coordinates of the map. Heights are above
//! the ground at the front door.

mod building;
mod colored;
mod concourse;
mod interior;
mod mezzanine;
mod north;
mod plan;
mod platform;
pub mod yard;

use crate::city::{
    world::{masonry::Face, parcel::*},
    *,
};

/// The ground of the yard, which is level fill.
pub fn level(p: Vec2, natural: f32) -> f32 {
    yard::level(p, natural)
}

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0399"],
    address: "200 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan of the walls, the roofs' outlines, the skylights and where the chimney stands",
            known: Known::Measured,
            from: "OpenStreetMap and the Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Heights of the parapets, roofs, wings and chimney",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Front: columns, eagles, arch, gable, windows, medallions, canopy, flags and lamp posts",
            known: Known::Seen,
            from: "Google Street View of June 2023, from the owner",
        },
        Evidence {
            what: "Limestone walls, Beaux-Arts, by Alfred Fellheimer, opened 1916",
            known: Known::Seen,
            from: "Wikipedia and railga.com",
        },
        Evidence {
            what: "Number of bays and windows on each side of the entrance",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows of the back and the ends, and of the wings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Planters before the door",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The words TERMINAL STATION over the arch",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Inside: a tall vaulted hall behind the doors, with the great window over them, a railed gallery and a gilt frieze",
            known: Known::Seen,
            from: "Photos by Robert M. Craig (SAH Archipedia); see docs/research/terminal-station.md",
        },
        Evidence {
            what: "A tall nave between square marble piers, ending at a clock over an arched doorway, with a low part each side",
            known: Known::Seen,
            from: "SAH Archipedia, Afterglobe 2015 and the Railroads blog 2010",
        },
        Evidence {
            what: "Gilt coffered ceilings with rosettes, tiled vaults, marble floor in running bond, long oak benches, white bowl pendants, the amber lantern",
            known: Known::Seen,
            from: "The same photos, and Flickr (whaun, OhBrides, drivebybiscuits1); all drawn much more simply",
        },
        Evidence {
            what: "The plan of the main floor as opened in 1916: lobby, counters, main waiting room with its benches, women's and men's rooms, passage, dining room, kitchen, stores, and the Colored waiting room with its benches, ticket windows, lunch room, restrooms and doors",
            known: Known::Measured,
            from: "Railway Age Gazette, 30 March 1917, p. 695; see docs/research/terminal-station-1917.md",
        },
        Evidence {
            what: "That the covered way behind the pavilion led to the Colored waiting room, and that the two sides were kept apart by race",
            known: Known::Seen,
            from: "Railway Age Gazette, 30 March 1917, p. 695; see docs/research/terminal-station-1917.md",
        },
        Evidence {
            what: "How high the rooms are, what those north of the lobby were made of, and all that stands in the kitchen, the stores and the restrooms",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "How the stair to the gallery turns, for which the drug store is shorter than on the plan, and where one can walk up there",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "How the floor of the covered way slopes, and its height, which the lidar's 3.9 m for this part does not agree with",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "That there are ticket windows, a brick stair hall with a balustrade of linked circles, and a restroom door with a transom",
            known: Known::Seen,
            from: "SAH Archipedia and Afterglobe; their places are not known",
        },
        Evidence {
            what: "A pavilion with the words COLORED WAITING ROOM over a round arch, green doors, two lanterns and a bronze plaque with these words",
            known: Known::Seen,
            from: "Photos at Afterglobe 2015, SAH Archipedia and the Railroads blog; flickr 2008 and postcards show the arch at this end",
        },
        Evidence {
            what: "Arches of the upper gallery, their rails, the offices behind them and a balcony under the half-round window",
            known: Known::Seen,
            from: "SAH Archipedia and Flickr (whaun)",
        },
        Evidence {
            what: "The concourse, the passage under the tracks with its six stairs, the ramps at both ends, the trucking platform, and the places of the platforms and of tracks 1 to 6",
            known: Known::Measured,
            from: "Station and track plans in the Railway Age Gazette, 30 March 1917, pp. 693-697, to about 1 m; the openings in the deck over Poplar Street on the county's aerial photo of 2026 agree",
        },
        Evidence {
            what: "Tracks 7 and 8",
            known: Known::Seen,
            from: "Captions of photos of 1951 and 1958 in Steinberg, Macon Terminal Station, 2019; where they lay is from the plan of 1917",
        },
        Evidence {
            what: "Steel trusses on lattice posts and stone piers under a pale vault, brick and a strip of glass on the side of the tracks, benches in stone bays, the words TO TRAINS",
            known: Known::Seen,
            from: "Photos of 1916 and 1917: Railway Age Gazette, and Steinberg 2019",
        },
        Evidence {
            what: "The passage's marble walls, beams and piers, and the glazed steel screens with the numbers of the gates",
            known: Known::Seen,
            from: "The same",
        },
        Evidence {
            what: "The butterfly sheds with one row of posts and curved brackets, the low platforms of concrete, and the lean-to with its round arches beside track 1",
            known: Known::Seen,
            from: "Photos of 1947 to 1966 in Steinberg 2019 and at HawkinsRails",
        },
        Evidence {
            what: "How long and how wide the three sheds are, that they end just north of Poplar Street, and that there was no fourth",
            known: Known::Measured,
            from: "Measured from a map, not from the ground, to about 1 m: Sanborn Map Company, Insurance Maps of Macon, Georgia, 1924, volume 1, sheets 63 and 65, Digital Library of Georgia",
        },
        Evidence {
            what: "The height of the ground at the tracks",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, made level",
        },
        Evidence {
            what: "How high the concourse and the passage are, how far the sheds' posts stand apart, the lamps, the benches and the doors to the trucking platform",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The trains on the board",
            known: Known::Seen,
            from: "The timetable of 16 December 1949 that hangs in the station",
        },
        Evidence {
            what: "A space with a window behind the half-round window over the lobby",
            known: Known::Seen,
            from: "Photo by Robert M. Craig (SAH Archipedia)",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    open_ground: false,

    at: Vec2::new(590.0, 149.0),

    cellars: plan::cellars,
    doors: plan::doors,

    tops,

    contents: Scene::terminal_station,
    ground: |_, _| {},
};

/// The west and east faces of the main block, and its north and south ends.
const BLOCK: [f32; 4] = [572.0, 112.0, 597.5, 185.5];
/// The middle of the front, along z.
const MIDDLE: f32 = 149.25;
/// The entrance stands forward of the rest, and reaches this far each side of the middle.
const PAVILION: f32 = 8.75;
/// The columns, as distances from the middle of the front.
const COLUMNS: [f32; 4] = [-7.3, -4.7, 4.7, 7.3];
/// The wings and the concourse, with their heights.
const WINGS: [(&[[f32; 2]], f32); 7] = [
    (
        &[
            [596.5, 58.1],
            [608.0, 58.1],
            [612.7, 66.0],
            [612.7, 112.0],
            [596.5, 112.0],
        ],
        7.2,
    ),
    (&[[581.0, 58.1], [596.5, 58.1], [596.5, 104.7], [581.0, 104.7]], 9.0),
    (&[[573.0, 104.7], [596.5, 104.7], [596.5, 112.0], [573.0, 112.0]], 3.9),
    // It starts at the main block's back wall.
    (&[[597.5, 112.0], [612.7, 112.0], [612.7, 186.0], [597.5, 186.0]], 7.2),
    (
        &[
            [596.5, 186.0],
            [612.2, 186.0],
            [612.0, 228.0],
            [608.0, 234.0],
            [596.5, 234.0],
        ],
        7.2,
    ),
    (&[[581.0, 186.0], [596.5, 186.0], [596.5, 232.0], [581.0, 232.0]], 8.6),
    (&[[573.0, 185.5], [581.0, 185.5], [581.0, 192.4], [573.0, 192.4]], 3.9),
];
/// The pyramid skylights on the flat roofs.
const SKYLIGHTS: [[f32; 2]; 5] = [
    [601.5, 77.5],
    [601.5, 97.5],
    [604.0, 111.0],
    [604.0, 188.5],
    [601.5, 210.0],
];
/// The old boiler chimney, and its height.
const CHIMNEY: (Vec2, f32) = (Vec2::new(589.0, 228.0), 31.2);
/// The planters before the door, and the flagpoles.
const PLANTERS: [[f32; 4]; 4] = [
    [560.3, 137.0, 562.3, 143.0],
    [560.3, 156.5, 562.3, 162.0],
    [568.0, 143.0, 569.6, 144.6],
    [568.0, 154.4, 569.6, 156.0],
];
const FLAGS: [f32; 2] = [146.2, 152.6];

/// The height of the ground at the front door.
fn floor() -> f32 {
    map::ground(Vec2::new(567.0, MIDDLE))
}

fn outline([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// The front of the main block.
fn front() -> Face {
    Face::west(BLOCK[0], MIDDLE, floor())
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut tops = vec![
        (outline(BLOCK), floor() + 18.3),
        (
            outline([571.2, MIDDLE - PAVILION, 598.0, MIDDLE + PAVILION]),
            floor() + 21.0,
        ),
    ];
    tops.extend(WINGS.iter().map(|&(plan, height)| (plan.to_vec(), floor() + height)));
    tops.push((
        outline([colored::X, 104.7, colored::EAST, 112.0]),
        colored::base() + colored::TOP,
    ));
    tops.push((outline([597.5, 139.15, 600.72, 159.35]), floor() + 12.1));
    tops.push((outline([587.5, 226.5, 590.5, 229.5]), floor() + CHIMNEY.1));
    tops
}

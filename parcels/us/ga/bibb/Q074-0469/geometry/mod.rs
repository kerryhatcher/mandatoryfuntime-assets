//! Macon City Hall, 700 Poplar Street: the Doric colonnade and pediment, the raised porch with its two stairs,
//! and behind it the old fire station, now 545 First Street, that fills the south end of the block.
//!
//! Positions are from the county's scaled floor plans, its aerial photo and lidar. Heights and trim are
//! scaled from photos. Places are block x and z, and heights are above the paving at the foot of the portico.

mod annex;
mod grounds;
mod hall;
mod inside;
mod lane;
mod offices;
mod plan;
mod shapes;
mod stairs;
mod upstairs;
mod yard;

use crate::city::{
    world::{
        art::{Place, Shape},
        outdoors,
        parcel::{Detail, Evidence, Known, Parcel},
    },
    *,
};
use shapes::rectangle;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0469"],
    address: "700 Poplar St",
    evidence: &[
        Evidence {
            what: "Walls, columns, porch and stairs in plan; the station, its wings and yard",
            known: Known::Measured,
            from: "Macon-Bibb County scaled floor plans (26-020-LH and 21-042-FL) and aerial photo, within about 0.5 m",
        },
        Evidence {
            what: "Heights of the roofs",
            known: Known::Measured,
            from: "County lidar survey",
        },
        Evidence {
            what: "Columns, entablature, pediment, lettering, wreaths, palmettes, front doors, windows, tablets, lanterns, railings, lamp posts, memorial and forecourt, with their heights",
            known: Known::Seen,
            from: "County photos of the front and hmdb.org photos",
        },
        Evidence {
            what: "First Street side: pilasters and rows of windows",
            known: Known::Seen,
            from: "County floor plans, a 2008 photo from the northwest and WPA photos of 1935",
        },
        Evidence {
            what: "Walton Way side and the back of the west wing: windows, pilasters, wreaths, ledges, the fan, the two beds with their retaining walls and the steps between them, bench, pot and bins",
            known: Known::Seen,
            from: "Two Street View pictures of June 2023 and two views from above, marked by the owner; placed by a fit to the walls, within about 0.4 m",
        },
        Evidence {
            what: "Which doors there are the side door, the old jail's booking entrance and the old jail's door",
            known: Known::Seen,
            from: "The owner, December 2026. The county's first-floor plan has all three in the same places",
        },
        Evidence {
            what: "Back of the station with its pediment, the covered bridge, the wing's roofs, hooded door and metal stair, and the retaining wall",
            known: Known::Seen,
            from: "A third Street View picture of 2023 from the owner; roof heights from the USGS lidar survey of 2018",
        },
        Evidence {
            what: "Poles of Poplar Street Lane from the station's back corner to the east side of 1st Street, the transformers, the street light, the signs, and the power and fiber lines",
            known: Known::Seen,
            from: "The same picture. The lidar survey of 2018 has the two poles at 1st Street and the light within 0.5 m of where the picture puts them",
        },
        Evidence {
            what: "The chimney",
            known: Known::Measured,
            from: "The lidar survey of 2018, and the same picture",
        },
        Evidence {
            what: "Where the lines end to the west: a pole on the lane, near wires in the lidar survey, and one on D. T. Walton Sr. Way, where the lidar has something 8.7 m tall",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Front of the station: pilasters, ledges, glazed door, lanterns, pediment and garden",
            known: Known::Seen,
            from: "Google Street View picture in the county's drawings 26-020-LH",
        },
        Evidence {
            what: "Memorial's words",
            known: Known::Seen,
            from: "hmdb.org photo of the plaque",
        },
        Evidence {
            what: "Split of the steps between the two flights of each stair, and the balustrades' panels",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Wheelchair ramp: its roof is in the aerial photo, but its deck, slope, rails and posts are made up",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Back of the east wing and walls round the court: windows, fire stair and metal stairs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "South and north faces of the station, and the other doors of its rear wing",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Shape of the eight-sided lantern on the station's roof (its place and size are measured)",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Arched openings at the north end of the Walton Way side, which a hedge hides in the pictures",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Basement windows of the wings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Penthouse, hatch and air conditioners on the roof; the white patch may be temporary",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Rack for bicycles at the corner of First Street, a black hoop with the city's name cut out of a band",
            known: Known::Seen,
            from: "The owner's photo IMG_0243 of 28 December 2026, and its place on the Macon-Bibb County aerial photo of 2025",
        },
        Evidence {
            what: "Places of the flagpoles, floodlight poles, marker, wayside panel, street signs, bin, parking signs, shrubs and trees",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Words on the marker (summarised) and the wayside panel's design",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Inside of City Hall: the rooms, walls and doorways of the first and second floors, the link and the stair tower",
            known: Known::Measured,
            from: "Macon-Bibb County first-floor plan of 2013 (21-042-FL), and the scaled second-floor plan with 26-020-LH, within about 0.2 m. A few closets and washrooms are left out",
        },
        Evidence {
            what: "Council chamber: five steps down from the passage with its display cases and flags, floor that slopes up to the west door, booth, curved oak dais in two tiers, seats, blue carpet, pilasters, pedimented doors, medallions, swags, bowl lamps, beams, flags",
            known: Known::Seen,
            from: "The owner's photos of 28 December 2026, and county photos of 2013 and July 2024",
        },
        Evidence {
            what: "Lobby: cream walls, fluted piers, patterned stone floor with a star, bowl lamps, oak doors",
            known: Known::Seen,
            from: "WPA photos of 1935 and county photos of 2013",
        },
        Evidence {
            what: "First-floor halls: brick floor with rings, globe lamps, grey rails, two machines, conference hall; the old jail's pale blue walls, steel bench and lockers; the lobby's sofa and armchair",
            known: Known::Seen,
            from: "The owner's photos of 28 December 2026",
        },
        Evidence {
            what: "Old jail cell with pale blue bars, now a store for storm buckets",
            known: Known::Seen,
            from: "Photo of the open house of May 2026 on mymcr.net; the owner says it is in City Hall",
        },
        Evidence {
            what: "Where the old jail is in the west wing, its middle room, five cells, pillars and way in",
            known: Known::Measured,
            from: "The county's first-floor plan of City Hall, on which the owner marked the jail and the end with the buckets in December 2026",
        },
        Evidence {
            what: "Which cell of that end holds the buckets, what is in the other cells, and the height of the jail's floor",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the first floor and of all ceilings, the slopes of its short steps, and the colours of the halls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Basement under the old jail: its middle room, side rooms, washroom and stair by the booking entrance",
            known: Known::Measured,
            from: "The county's basement plan of 2013 (21-041-FL)",
        },
        Evidence {
            what: "The two short stairs by the jail go up to it, and only the one by the booking entrance goes down to the basement",
            known: Known::Seen,
            from: "The owner's marked copy of the first-floor plan, December 2026, which has one of them as UP. The basement's sheet has DN at the other",
        },
        Evidence {
            what: "How deep the basement is",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Old fire station: the rooms and doorways of its first floor, and of its second floor as it was to be rebuilt",
            known: Known::Measured,
            from: "The county's first-floor plan of 2013, and the drawings of 2025 for the offices upstairs (26-020-LH)",
        },
        Evidence {
            what: "Whether the station's second floor was built as drawn in 2025",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights inside the station, but for its second floor, which is level with the bridge",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Furniture, colours and lamps of all rooms but the lobby and the council chamber",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The two stairs from the lobby to the third floor: number of steps, landings with wood panels and eight-sided windows, railings; the long hall upstairs with its lift, bench, mirror and doors at the east end",
            known: Known::Seen,
            from: "The owner's photos and words of 28 December 2026",
        },
        Evidence {
            what: "Third floor: procurement in the big space in the middle, finance at the south end and legal at the north end, each as offices along a hallway",
            known: Known::Seen,
            from: "The owner, 28 December 2026",
        },
        Evidence {
            what: "Number and size of the third floor's offices, what is in them, and the heights of its floor and ceiling",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-185.75, 366.0),
    open_ground: false,

    doors: inside::doors,

    cellars: || inside::cellars().into_iter().chain(offices::cellars()).collect(),
    tops,

    contents: Scene::ch_city_hall,
    ground: |_, _| {},
};

/// The height of the paving at the foot of the portico, from which the rest are counted.
fn base() -> f32 {
    map::ground(Vec2::new(-185.75, 349.0))
}

fn at(x: f32, z: f32, height: f32) -> Vec3 {
    Vec3::new(x, base() + height, z)
}

/// The height of the ground at a place, counted the same way.
fn ground_at(x: f32, z: f32) -> f32 {
    map::ground(Vec2::new(x, z)) - base()
}

/// Below the lowest ground round the block, for the feet of walls.
fn foot() -> f32 {
    let corners = [
        (-214.0, 355.0),
        (-214.0, 420.0),
        (-164.0, 355.0),
        (-164.0, 420.0),
        (-185.0, 420.0),
        (-185.0, 350.0),
    ];
    corners.iter().map(|&(x, z)| ground_at(x, z)).fold(0.0, f32::min) - 1.0
}

/// The plans of everything that stands on the ground with walls.
fn masses() -> Vec<([f32; 4], f32)> {
    let ground = annex::ground();
    let mut masses = hall::MASSES.to_vec();
    masses.push((
        [annex::BACK_X, annex::NORTH, annex::FRONT_X, annex::SOUTH],
        ground + 10.0,
    ));
    masses.extend(annex::WINGS.map(|(plan, tall)| (plan, tall)));
    masses
}

/// The rack for bicycles on the pavement at the corner of First Street. Its name reads from the street.
const BIKES: Vec2 = Vec2::new(-162.4, 349.9);
const BIKES_ALONG: Vec2 = Vec2::new(0.0, -1.0);

/// The plan and the highest point of each part, above the lab's floor.
fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let base = base();
    let mut tops: Vec<_> = masses()
        .into_iter()
        .map(|(plan, top)| (rectangle(plan), base + top + 0.4))
        .collect();
    tops.extend(hall::podium().map(|plan| (rectangle(plan), base + 13.3)));
    tops.push((rectangle([-195.95, 351.25, -175.55, 359.0]), base + 15.3));
    tops
}

impl Scene {
    fn ch_city_hall(&mut self) {
        self.go_to([-185.75, 375.0]);
        self.ch_hall_shell(24);
        self.ch_hall_details();
        self.ch_stairs();
        self.ch_station_shell();
        self.ch_station_details();
        self.ch_grounds();
        self.ch_yard();
        self.ch_lane();
        outdoors::bike_rack_named(self, BIKES, BIKES_ALONG);
        plan::dark(self);
    }
}

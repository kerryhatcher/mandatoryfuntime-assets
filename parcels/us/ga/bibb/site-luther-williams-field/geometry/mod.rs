//! Luther Williams Field, Macon: the ballpark of 1929 in Central City Park, home of the Macon Bacon. The grandstand can be
//! walked through, from the ticket office through the tunnels to the seats and the walkway behind them.
//!
//! Places are on the map, whose axes the county's aerial and lidar share. OpenStreetMap has the grandstand about 3 m
//! off, so the outlines here are fitted to the lidar. What it was measured from is in
//! `docs/research/luther-williams-field.md`.

mod gate;
mod grounds;
mod shapes;
mod stand;

use std::sync::LazyLock;

use glam::{IVec2, Vec2};

use crate::city::{world::parcel::*, *};
use shapes::{GROUND, Site};

pub static PARCEL: Parcel = Parcel {
    address: "225 Willie Smokie Glover Dr",
    evidence: &[
        Evidence {
            what: "Outline of the grandstand, the slopes of its roof and its heights: 8.6 m at the back, 11.6 m at the ridge",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, lines fitted to about 0.1 m; the aerial agrees",
        },
        Evidence {
            what: "The two light towers on the roof: place, width, rake and height",
            known: Known::Measured,
            from: "The same lidar",
        },
        Evidence {
            what: "Outlines, roofs and heights of the pavilions on the first and third base sides, the canopies and the dugouts",
            known: Known::Measured,
            from: "The same lidar, and the Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "The diamond, the outfield fence, the six light masts and their heights",
            known: Known::Measured,
            from: "The aerial and the lidar. The fence comes to 335 ft and 400 ft from the plate, as the National Register nomination says",
        },
        Evidence {
            what: "Place of the ticket office, and the height of its middle part",
            known: Known::Measured,
            from: "The aerial and the lidar",
        },
        Evidence {
            what: "Ticket office: three bays, arches, tiles, ticket windows and the iron arch with the park's name",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons by Macondude and JJonahJackalope, and photo 7 of the National Register set",
        },
        Evidence {
            what: "Front of the grandstand: three brick arches under MACON BASE BALL PARK, the walkway over the wall, its rail and its red and white edge",
            known: Known::Seen,
            from: "Front view on Wikimedia Commons, scaled by the measured roof; photos 5, 6, 20 and 23 of the National Register set",
        },
        Evidence {
            what: "Three tunnels, the side tunnels' tall red fronts, the ends of the stand and the way down there",
            known: Known::Seen,
            from: "The same photos, and the sketch plans in the nomination, which are not to scale",
        },
        Evidence {
            what: "Seats, trusses, columns, press box and the field's low walls",
            known: Known::Seen,
            from: "Photos 11, 14, 15, 18 and 19 of the National Register set, and two on Wikimedia Commons",
        },
        Evidence {
            what: "Pavilion on the first base side: open sides, deck, counters and white stalls",
            known: Known::Seen,
            from: "Photos at ballparkbrothers.com, and the aerial",
        },
        Evidence {
            what: "Place of the green-roofed shed in the right field yard, and that the second shed there is gone",
            known: Known::Measured,
            from: "The aerial of 2025",
        },
        Evidence {
            what: "Height of that shed",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Numbers of rows and aisles, the exact places of columns, and the depth of the dugouts",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Doors, windows and awning in the back wall, to better than about 1 m, and what is behind them",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Walls of the small buildings at the ends of the canopies, and the hall's counters",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Details of the third base block, the scoreboard, and which stretch of the fence has the words on its back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    // The pavilions on the first and third base sides, and two sheds in the right field yard. One of those was rebuilt,
    // and the other is gone.
    also: &[
        vec2(1597.0, 30.0),
        vec2(1645.0, -55.0),
        vec2(1610.8, 55.0),
        vec2(1622.5, 61.5),
    ],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1585.0, -30.0),
    open_ground: false,

    cellars: stand::pits,
    doors: Vec::new,

    tops,

    contents,
    ground,
};

static SITE: LazyLock<Site> = LazyLock::new(|| {
    let mut site = Site::default();
    stand::build(&mut site);
    gate::build(&mut site);
    grounds::build(&mut site);
    site
});

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let bay = stand::middle();
    let canopies = gate::CANOPIES.map(|[s0, s1]| (bay.rect([s0, -17.0, s1, -11.3]), 3.8));
    let ends = gate::ENDS.map(|plan| (bay.rect(plan), 3.85));
    let all = [(stand::outline(), stand::TOP), (gate::ticket_plan(), 5.5)]
        .into_iter()
        .chain(grounds::pavilions())
        .chain(canopies)
        .chain(ends);
    all.map(|(plan, top)| (plan, GROUND + top)).collect()
}

fn contents(s: &mut Scene) {
    SITE.draw(s);
}

fn ground(s: &mut Scene, tile: IVec2) {
    grounds::paint(s, tile);
}

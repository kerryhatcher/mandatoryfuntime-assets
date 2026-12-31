//! Rosa Parks Square, between the City Auditorium and City Hall, as it was rebuilt and reopened in November 2025:
//! a level oval lawn with a walk round it, curving brick walls, a brick terrace, sail shades and memorials.
//!
//! It is open ground with no building, so it is drawn with `extras`, and the game asks here for the shape of its
//! ground (`level`) and what is solid on it (`solids`). The layout was traced by eye. Places are in block
//! coordinates, and heights are those of `map::ground`.

mod monuments;
mod park;

use glam::Vec2;

use crate::{
    batch::contains,
    city::{
        Scene,
        world::parcel::{Evidence, Known, Parcel},
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Rosa Parks Square, Poplar St and 1st St",
    evidence: &[
        Evidence {
            what: "Lawn, walks and wall lines",
            known: Known::Measured,
            from: "Macon-Bibb County Imagery2026, level 19. See notes/rosa-parks-square.md for uncertainty at obscured ends",
        },
        Evidence {
            what: "Stairs, sail shades, furniture, lamps, pillars, plinth and planting, and their colours",
            known: Known::Seen,
            from: "Photos by Macon-Bibb County (2026), Georgia Trend (Feb 2026) and WPGA (Feb 2026)",
        },
        Evidence {
            what: "Levels of the lawn, terrace, north beds and foot of the north stairs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Heights of the walls, sail columns, flagpoles and lamps",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Riser counts of the north-east stairs and the terrace steps",
            known: Known::Seen,
            from: "Photos in Georgia Trend and by Macon-Bibb County, 2026",
        },
        Evidence {
            what: "Riser count and rail lengths of the south-west stairs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Memorial wall as a plain framed panel; whether plaques have been added since",
            known: Known::Guess,
            from: "A photo of early 2026, and the county's design of 2021",
        },
        Evidence {
            what: "Sgt. Rodney M. Davis stele: form and words",
            known: Known::Seen,
            from: "Photos and transcription at hmdb.org, marker 53214",
        },
        Evidence {
            what: "Welcome Home bench of the Vietnam Veterans of America",
            known: Known::Seen,
            from: "County drone photo of May 2026",
        },
        Evidence {
            what: "Words of the Rosa Parks marker",
            known: Known::Seen,
            from: "Photos at hmdb.org, taken before the square was rebuilt",
        },
        Evidence {
            what: "That the Rosa Parks marker is the stone at the east end of the south strip",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Names and words of the west stone and the brick post's plaque; the Blue Star and Gold Star markers are left out",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The order and sizes of the three flags",
            known: Known::Seen,
            from: "WPGA photo of Feb 2026",
        },
        Evidence {
            what: "The old machine yard in the north-west corner",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No statue: the plinth for one stands empty",
            known: Known::Seen,
            from: "wpganews.com, 20 Feb 2026",
        },
    ],
    extras: Some(Scene::rosa_parks_square),
    ..Parcel::EMPTY
};

/// The lawn and walk, the south terrace, the north beds, the foot of the north-east stairs.
const LAWN: f32 = 7.5;
const TERRACE: f32 = 8.25;
const NORTH_BED: f32 = 6.0;
const NE_FOOT: f32 = 5.19;

/// The oval lawn: its middle and its half widths along x and z.

const OVAL: (Vec2, Vec2) = (Vec2::new(-186.6, 275.6), Vec2::new(15.5, 22.8));

/// The level floor inside the walls, from the north wall clockwise.
const FLOOR: &[[f32; 2]] = &[
    [-202.9, 254.3],
    [-198.0, 248.8],
    [-194.0, 246.3],
    [-192.0, 245.5],
    [-187.0, 244.7],
    [-183.0, 245.1],
    [-178.2, 246.7],
    [-176.9, 247.6],
    [-172.8, 253.5],
    [-172.8, 256.8],
    [-171.0, 260.0],
    [-169.0, 265.8],
    [-167.8, 271.5],
    [-164.2, 271.5],
    [-164.2, 278.7],
    [-167.7, 278.8],
    [-168.3, 282.5],
    [-169.6, 287.2],
    [-171.7, 292.4],
    [-172.1, 297.2],
    [-174.8, 298.3],
    [-178.5, 300.6],
    [-183.0, 302.1],
    [-187.0, 302.5],
    [-190.0, 302.3],
    [-194.0, 301.3],
    [-198.2, 299.2],
    [-203.1, 297.4],
    [-203.8, 294.0],
    [-205.4, 289.8],
    [-207.8, 280.9],
    [-208.4, 278.1],
    [-208.6, 272.8],
    [-207.8, 266.9],
    [-205.7, 260.4],
];

/// The foot of the terrace steps, west to east.
const STEP_ARC: &[[f32; 2]] = &[
    [-203.1, 297.4],
    [-198.2, 299.2],
    [-194.0, 301.3],
    [-190.0, 302.3],
    [-187.0, 302.5],
    [-183.0, 302.1],
    [-178.5, 300.6],
    [-174.8, 298.3],
    [-172.1, 297.2],
];
/// How far the five steps run.
const STEP_RUN: f32 = 2.1;

/// The terrace, with its foot along `STEP_ARC` and the walk to the south-east corner.
const SOUTH: &[[f32; 2]] = &[
    [-203.1, 297.4],
    [-198.2, 299.2],
    [-194.0, 301.3],
    [-190.0, 302.3],
    [-187.0, 302.5],
    [-183.0, 302.1],
    [-178.5, 300.6],
    [-174.8, 298.3],
    [-172.1, 297.2],
    [-170.4, 301.3],
    [-167.8, 304.1],
    [-165.4, 305.1],
    [-165.9, 308.5],
    [-169.2, 311.5],
    [-170.4, 308.1],
    [-172.4, 306.4],
    [-175.0, 305.9],
    [-177.2, 307.1],
    [-177.4, 309.7],
    [-180.0, 310.9],
    [-182.7, 311.6],
    [-187.0, 312.0],
    [-190.0, 312.0],
    [-194.0, 310.9],
    [-196.6, 309.9],
    [-197.1, 307.0],
    [-199.6, 306.0],
    [-202.7, 307.6],
    [-204.9, 310.9],
    [-205.3, 314.1],
    [-211.6, 313.0],
    [-206.2, 307.6],
    [-203.8, 302.1],
];

/// The north-east stairs: the middle of their top, the way down, half their width and their run.
const NE_TOP: Vec2 = Vec2::new(-174.8, 250.5);
const NE_DOWN: Vec2 = Vec2::new(0.819, -0.574);
const NE_HALF: f32 = 3.6;
const NE_RUN: f32 = 6.5;
/// The south-west stairs, up to Poplar Street: their foot on the terrace and the sidewalk that they reach.

// County Imagery2026. The coping centers are 2.64 m apart at the neck.
// Two half walls take 0.50 m. See notes/rosa-parks-steps.md.
const SW_FOOT: Vec2 = Vec2::new(-202.0, 304.2);
const SW_HEAD: Vec2 = Vec2::new(-208.8, 314.2);
const SW_WIDTH: f32 = 2.1;
const SW_RAIL: f32 = SW_WIDTH / 2.0 - 0.1;
/// Where along that line the flight begins and ends.
const SW_FLIGHT: [f32; 2] = [3.0, 8.0];
/// The natural height of the sidewalk at the head of those stairs.
const SW_TOP: f32 = 9.85;

/// The height of the north-east stairs `s` metres down from their top: two flights and a landing.
fn ne_height(s: f32) -> f32 {
    let half = (LAWN - NE_FOOT) / 2.0;
    LAWN - half * (s / 2.6).clamp(0.0, 1.0) - half * ((s - 3.9) / 2.6).clamp(0.0, 1.0)
}

fn near(p: Vec2, outline: &[[f32; 2]], margin: f32) -> bool {
    (0..outline.len()).any(|i| {
        map::distance_to_line(
            p,
            outline[i].into(),
            outline[(i + 1) % outline.len()].into(),
        ) < margin
    })
}

/// The height of the terrace and its steps at `p`.
fn terrace_height(p: Vec2, natural: f32) -> f32 {
    let up = STEP_ARC
        .windows(2)
        .map(|pair| map::distance_to_line(p, pair[0].into(), pair[1].into()))
        .fold(f32::MAX, f32::min);
    let height = LAWN + (TERRACE - LAWN) * (up / STEP_RUN).min(1.0);
    // The walk to the corner runs down to meet the sidewalk.
    let out = ((p.x + 172.0) * 0.6 + (p.y - 303.0) * 0.8) / 6.0;
    if p.x > -173.5 && p.y > 301.0 {
        height + (natural - height) * out.clamp(0.0, 1.0)
    } else {
        height
    }
}

/// The height of the ground at a point of the ground grid, where the square has been cut and filled.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if p.x < -215.0 || p.x > -163.0 || p.y < 241.0 || p.y > 317.0 {
        return natural;
    }
    // Grid points just outside an edge take its level too, so that the slope to the next one is behind the wall.
    const MARGIN: f32 = 0.7;

    // The stairs cross the grid diagonally. Include every corner of
    // every metre square that can reach either side of a tread. Do this
    // before the lawn and beds give a shared corner their higher level.
    let from = p - NE_TOP;
    let (s, aside) = (from.dot(NE_DOWN), from.perp_dot(NE_DOWN).abs());
    let margin = map::FINE * std::f32::consts::SQRT_2;
    if s > -margin && s < NE_RUN + 2.5 && aside < NE_HALF + margin {
        // Across the first riser use one plane, so the lower walk meets
        // the full width of the flight in a straight line.
        let height = if s >= NE_RUN - margin {
            NE_FOOT + 0.10 * (NE_RUN - s)
        } else {
            ne_height(s) - 0.18 * (s / 0.8).clamp(0.0, 1.0)
        };
        let beyond = ((s - NE_RUN - margin) / (2.5 - margin)).clamp(0.0, 1.0);
        return height + (natural - height) * beyond;
    }
    if contains(FLOOR, p) {
        return LAWN;
    }
    let way = (SW_HEAD - SW_FOOT).normalize();
    let from = p - SW_FOOT;
    let (s, aside) = (from.dot(way), from.perp_dot(way).abs());
    if s > 0.0 && s < 13.0 && aside < 2.6 {
        let height = TERRACE
            + (SW_TOP - TERRACE)
                * ((s - SW_FLIGHT[0]) / (SW_FLIGHT[1] - SW_FLIGHT[0])).clamp(0.0, 1.0);
        let height = height
            - if (SW_FLIGHT[0]..SW_FLIGHT[1]).contains(&s) {
                0.1
            } else {
                0.0
            };
        return height + (natural - height) * ((s - 10.0) / 3.0).clamp(0.0, 1.0);
    }
    if contains(SOUTH, p) {
        return terrace_height(p, natural);
    }

    if near(p, FLOOR, MARGIN) {
        return LAWN;
    }
    if near(p, SOUTH, MARGIN) {
        return terrace_height(p, natural);
    }
    // The beds between the two north walls.
    if (-202.5..=-175.5).contains(&p.x) && (242.5..252.0).contains(&p.y) {
        return NORTH_BED;
    }
    // The beds behind the west wall are filled up to nearly its top.
    if p.x >= -214.5 && p.x < -203.0 && (252.0..300.0).contains(&p.y) {
        return natural.max(8.7);
    }
    natural
}

/// The posts of the square's lamps.
pub const LAMPS: [[f32; 2]; 11] = [
    [-195.3, 247.4],
    [-178.6, 248.1],
    [-165.7, 248.5],
    [-169.7, 265.4],
    [-169.5, 285.6],
    [-197.0, 305.7],
    [-175.8, 305.8],
    [-196.6, 315.5],
    [-177.3, 318.0],
    [-163.5, 256.7],
    [-162.2, 288.8],
];

impl Scene {
    fn rosa_parks_square(&mut self) {
        self.go_to([-187.0, 275.0]);
        self.square_ground();
        self.square_walls();
        self.square_stairs();
        self.square_shades();
        self.square_furniture();
        self.square_planting();
        self.square_memorials();
        self.go_to([0.0, 0.0]);
    }
}

#[test]
fn northeast_stair_foot_meets_the_walk_across_its_width() {
    for a in [-NE_HALF, 0., NE_HALF] {
        let p = NE_TOP + NE_DOWN * NE_RUN + NE_DOWN.perp() * a;
        assert!((level(p, LAWN) - NE_FOOT).abs() < 0.002);
    }
}

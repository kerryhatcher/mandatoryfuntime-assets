//! 659 Arlington Place: a two-storey four-square house with a porch across its front. The kitchen is a part of
//! its own at the back, one storey high. The lot falls away from the street, so the front door is just above the
//! ground and the back door is a full storey up, with brick stairs from a small porch.
//!
//! Places here are `[u, v]`, in metres: `u` runs along the front from the side of 645 (the right, seen from the
//! street) to the side of 669, and `v` runs back from the street. Heights are above the lab's floor, as
//! everywhere in the block, which is 103.0 m above sea level.

mod building;

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0351"],
    address: "659 Arlington Pl",
    evidence: &[
        Evidence {
            what: "Heights and slopes of the roofs, the eaves, and the size of both porch roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Outline of the walls",
            known: Known::Seen,
            from: "OpenStreetMap way 184027223, which agrees with the lidar survey",
        },
        Evidence {
            what: "Slope of the lot",
            known: Known::Measured,
            from: "Macon-Bibb County elevation model",
        },
        Evidence {
            what: "Places of the four chimneys, the vent, the back stairs, and the tree behind the house",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo, 2025",
        },
        Evidence {
            what: "Front: windows, shutters, door with a light over it, columns on brick piers, porch swing, house number, path",
            known: Known::Seen,
            from: "A street photo of 2022 from the owner",
        },
        Evidence {
            what: "Side towards 645: windows on both floors, chimneys outside the wall, brick foundation",
            known: Known::Seen,
            from: "A picture from above, from the owner",
        },
        Evidence {
            what: "Front door with its pilasters, the small window beside it, the lantern, and the boards of the porch",
            known: Known::Seen,
            from: "The owner's photos of December 2026",
        },
        Evidence {
            what: "Rooms of the ground floor and the kitchen, and which room each door leads to",
            known: Known::Seen,
            from: "The owner's photos of December 2026, with the compass bearing of each",
        },
        Evidence {
            what: "Stairs: 14 steps up along the wall towards 645, a landing over a closet, then a turn to the left over the dining room",
            known: Known::Seen,
            from: "The owner's photos and word",
        },
        Evidence {
            what: "Sizes of those rooms, places of their doors and windows, and height of the ceilings, to about 0.3 m",
            known: Known::Seen,
            from: "Perspective in the owner's photos, with a door taken as 2.1 m high",
        },
        Evidence {
            what: "Colours, wainscot, fireplace in the living room, lamps, kitchen, washers",
            known: Known::Seen,
            from: "The owner's photos of December 2026",
        },
        Evidence {
            what: "Piano and bench in the foyer: where they stand, to about 0.3 m. Their details are made up",
            known: Known::Seen,
            from: "The owner's photos of December 2026",
        },
        Evidence {
            what: "Back: porch, rails, brick stairs, door to the porch, door under the kitchen, windows, the boarded window upstairs",
            known: Known::Seen,
            from: "The owner's photos of December 2026",
        },
        Evidence {
            what: "The front room: its colour, its fireplace and its windows towards 669",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Upstairs: two bedrooms at the front, whose doors meet in a slanted lobby, the third beside the hall towards 669, a closet and a bathroom across from it, and a door to the old back porch at the end",
            known: Known::Seen,
            from: "The owner's word, and photos of December 2026",
        },
        Evidence {
            what: "Sizes upstairs, to about 0.4 m, with the open stairwell, the closets between the front bedrooms, the mantels and the colours",
            known: Known::Seen,
            from: "Perspective in the owner's photos of December 2026, with a door taken as 2.1 m high",
        },
        Evidence {
            what: "The inside of the third bedroom and of the old porch upstairs, what the narrow door by the bathroom leads to, and the number of steps after the landing",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Exact places of the windows towards 669, and the pantry's window",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Bathroom downstairs: a closet under old stairs, left in place, that went down to a back porch. The hallway was that porch, and has been floored and walled in",
            known: Known::Seen,
            from: "The owner's word, and photos of December 2026",
        },
        Evidence {
            what: "The first flight of the old stairs: it climbs towards 645, its lowest steps are gone, and a door with a high sill shuts it off",
            known: Known::Seen,
            from: "The owner's photos of December 2026",
        },
        Evidence {
            what: "The rest of the old stairs: a landing halfway, whose right half is over the toilet, and a second flight back over the bathroom. The narrow door by the toilet leads to a pantry under the first flight and the left half of the landing",
            known: Known::Seen,
            from: "The owner's word, December 2026",
        },
        Evidence {
            what: "The inside of that pantry, and the number of steps over it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Basement: one room, as large as the kitchen above it, used as an office",
            known: Known::Seen,
            from: "The owner's word",
        },
        Evidence {
            what: "The office's height, colours, lamp and furniture, and that it has no windows",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1035.0, 757.5),
    open_ground: false,
    cellars,
    doors,
    tops,
    contents: building::contents,
    ground: building::ground,
};

/// The front corner on the side of 645, and the directions of `u` and `v`.
const CORNER: Vec2 = Vec2::new(-1027.784, 751.752);
const ACROSS: Vec2 = Vec2::new(0.28614, 0.95819);
const BACK: Vec2 = Vec2::new(-0.95819, 0.28614);

/// Below the lowest ground round the house.
const FOOT: f32 = 30.6;
const FLOOR: f32 = 34.3;
/// The floor and the ceiling of the office under the kitchen. The floor is just above the ground at its door.
const OFFICE: f32 = 31.8;
const OFFICE_CEILING: f32 = FLOOR - 0.32;
const CEILING: f32 = 37.6;
const UPSTAIRS: f32 = 37.9;
const UPPER_CEILING: f32 = 40.9;
const EAVES: f32 = 41.3;
const KITCHEN_CEILING: f32 = 37.2;
const KITCHEN_EAVES: f32 = 37.5;
const FRONT_PORCH: f32 = 34.15;
const BACK_PORCH: f32 = 34.2;
/// The underside of the front porch's roof.
const PORCH_TOP: f32 = 37.3;

/// How thick the outside walls are, and those between rooms.
const OUTER: f32 = 0.2;
const INNER: f32 = 0.14;

/// The stairs. The first flight runs back along the wall of the foyer to a landing in the corner of the dining room,
/// over a closet. The second turns left there, and runs over the dining room to the hall upstairs.
const STAIRS: [f32; 4] = [OUTER, 3.5, 1.3, 7.0];

const SECOND: [f32; 4] = [1.3, 7.0, 2.7, 8.2];
const RISE: f32 = (UPSTAIRS - FLOOR) / 20.0;
const TURN_Y: f32 = FLOOR + 14.0 * RISE;
/// The stairwell, open from the foyer to the ceiling upstairs, starts at this `v`, where the front bedrooms end.
const WELL: f32 = 5.3;
/// The front porch, and the middles of its columns.
const PORCH: [f32; 4] = [0.0, -3.1, 10.2, 0.4];
const COLUMNS: [f32; 4] = [0.3, 3.45, 6.75, 9.9];
const COLUMN_LINE: f32 = -2.8;
/// The back porch, the landing beside it, and the brick stairs down from there, with the ground at their foot.
const DECK: [f32; 4] = [4.0, 14.5, 6.2, 18.3];
const LANDING: [f32; 4] = [6.2, 14.5, 7.4, 15.8];
const BACK_STAIRS: [f32; 4] = [6.2, 15.8, 7.4, 19.2];
const YARD: f32 = 31.75;
const RAIL: f32 = 0.9;

/// The chimneys outside the walls, with their tops, and the fireplaces inside.
const CHIMNEYS: [([f32; 4], f32); 3] = [
    ([-0.45, 2.95, 0.1, 3.85], 43.7),
    ([-0.45, 9.85, 0.1, 10.75], 43.7),
    ([1.25, 20.3, 1.95, 20.9], 39.9),
];
const FIREPLACES: [[f32; 4]; 2] = [[6.4, 11.6, 7.9, 12.13], [9.6, 3.0, 10.05, 4.4]];
/// The kitchen: the counter in three parts, the fridge, and the tall cupboard in front of the chimney.
const COUNTERS: [[f32; 4]; 3] = [
    [OUTER, 16.47, 0.82, 20.2],
    [0.82, 16.47, 1.75, 17.09],
    [0.82, 19.58, 1.2, 20.2],
];
const FRIDGE: [f32; 4] = [1.75, 16.47, 2.72, 17.2];
const CUPBOARD: [f32; 4] = [1.2, 19.58, 2.05, 20.2];
const KITCHEN_TABLE: [f32; 4] = [3.05, 18.0, 3.85, 19.25];
/// In the foyer: the piano under the small window, and the bench with its end against the stairs.
const PIANO: [f32; 4] = [2.75, 0.45, 4.2, 1.07];
const BENCH: [f32; 4] = [1.42, 4.3, 2.55, 4.8];
const DINING_TABLE: [f32; 4] = [1.4, 9.3, 2.4, 11.3];
const WASHERS: [f32; 4] = [7.2, 12.75, 7.9, 14.15];
/// The bathroom is under old stairs that nobody can use now. Their landing is over the toilet, behind a low wall, and
/// their second flight rises from there to the door. The first flight climbs beside it, behind a door of its own,
/// and below that flight and its half of the landing is a pantry.
const UNDER_LANDING: [f32; 4] = [OUTER, 12.27, 1.25, 13.53];
const OLD_LANDING: f32 = FLOOR + 1.75;
const BATHROOM_CEILING: f32 = FLOOR + 2.6;
/// Where the slope under the second flight meets that ceiling.
const SLOPE_END: f32 = 2.35;
/// What is left of the first flight. Its lowest steps are gone, so it starts at the sill of its door.
const OLD_FLIGHT: [f32; 4] = [0.9, 13.67, 2.05, 14.43];
const OLD_SILL: f32 = 0.74;
/// The narrow door to the pantry under the old stairs: the middle of its hinges, its width and height.
const NOOK_DOOR: ([f32; 2], f32, f32) = ([1.21, 13.49], 0.34, 1.5);
const TOILET: [f32; 4] = [0.35, 12.45, 1.05, 12.9];
const CABINET: [f32; 4] = [1.7, 13.13, 2.35, 13.53];
/// The pantry's shelves, and the counter under its window.
const SHELVES: [f32; 4] = [OUTER, 16.0, 1.6, 16.33];
const PANTRY_COUNTER: [f32; 4] = [OUTER, 14.57, 0.6, 16.0];
/// The brick pier under the corner of the back porch.
const PIER: [f32; 4] = [5.7, 17.75, 6.2, 18.25];

/// Upstairs: the chimney breast, and the furniture with its height.
const BREAST: [f32; 4] = [9.6, 3.0, 10.05, 4.1];
const BED: [f32; 4] = [0.42, 2.7, 2.45, 4.1];
const WORKTABLE: [f32; 4] = [0.7, 4.6, 2.2, 5.18];
const DRESSER: [f32; 4] = [1.75, 0.4, 2.7, 0.88];
const LOFT: [f32; 4] = [5.4, 0.42, 7.4, 1.42];
const LOFT_STEPS: [f32; 4] = [7.4, 0.42, 7.85, 1.42];
const OAK_BED: [f32; 4] = [7.95, 4.2, 9.95, 5.18];
const FILES: [f32; 4] = [2.82, 5.42, 3.28, 6.05];
const TUB: [f32; 4] = [0.28, 9.85, 1.03, 11.5];
const RACK: [f32; 4] = [0.9, 9.0, 1.8, 9.46];

/// The office: how far it reaches, the desk and the bookcase.
const OFFICE_PLAN: [f32; 4] = [0.1, 16.4, 4.0, 20.3];
const DESK: [f32; 4] = [OUTER + 0.02, 17.3, 0.95, 19.1];
const BOOKCASE: [f32; 4] = [0.6, 19.86, 2.4, 20.18];

/// The floors of each storey, as rectangles that meet.
const DOWN: [[f32; 4]; 3] = [
    [0.05, 0.25, 10.15, 12.15],
    [0.05, 12.15, 8.05, 14.55],
    [0.05, 14.55, 4.05, 20.35],
];
const UP: [[f32; 4]; 4] = [
    [0.05, 0.25, 10.15, WELL],
    [SECOND[2], WELL, 10.15, 8.2],
    [0.05, 8.2, 10.15, 12.15],
    [0.05, 12.15, 8.05, 14.55],
];

/// An opening in a wall. `at` is its middle, along the wall. Its foot and top are above the floor.
#[derive(Clone, Copy)]
struct Gap {
    at: f32,
    width: f32,
    sill: f32,
    head: f32,
    door: Option<Leaf>,
}

/// The door in an opening, which a passage has none of: its names, the way it opens along the axis that the wall does not run on, and
/// whether it is open at the start.
#[derive(Clone, Copy)]
struct Leaf {
    id: &'static str,
    label: &'static str,
    into: f32,
    open: bool,
    /// The name of the second door of a pair, which meets the first in the middle.
    pair: Option<&'static str>,
    /// Whether it hangs at the high end of the opening.
    high: bool,
}

impl Gap {
    /// Only the front door is tall enough for a light over it. The door of the old stairs just starts higher.
    fn has_transom(&self) -> bool {
        self.door.is_some() && self.head - self.sill > 2.2
    }

    fn is_window(&self) -> bool {
        self.door.is_none() && self.sill > 0.0
    }
}

/// A straight wall, from its lowest to its highest `u` or `v`.
struct Run {
    from: [f32; 2],
    to: [f32; 2],
    /// Its foot and top, and the floor that its openings are measured from.
    low: f32,
    high: f32,
    floor: f32,
    /// The way out of the house, or nothing for a wall between rooms. An outside wall lies inside of its line, and
    /// one between rooms lies on it.
    out: Option<[f32; 2]>,
    gaps: &'static [Gap],
}

const fn window(at: f32, width: f32, sill: f32, head: f32) -> Gap {
    Gap {
        at,
        width,
        sill,
        head,
        door: None,
    }
}

const fn door(at: f32, id: &'static str, label: &'static str, into: f32) -> Gap {
    Gap {
        at,
        width: 0.9,
        sill: 0.0,
        head: 2.1,
        door: Some(Leaf {
            id,
            label,
            into,
            open: true,
            pair: None,
            high: false,
        }),
    }
}

const fn shut(gap: Gap) -> Gap {
    let Some(leaf) = gap.door else { return gap };
    Gap {
        door: Some(Leaf { open: false, ..leaf }),
        ..gap
    }
}

const fn pair(at: f32, width: f32, ids: [&'static str; 2], label: &'static str, into: f32) -> Gap {
    Gap {
        at,
        width,
        sill: 0.0,
        head: 2.1,
        door: Some(Leaf {
            id: ids[0],
            label,
            into,
            open: true,
            pair: Some(ids[1]),
            high: false,
        }),
    }
}

const fn passage(at: f32, width: f32, head: f32) -> Gap {
    Gap {
        at,
        width,
        sill: 0.0,
        head,
        door: None,
    }
}

const fn outside(from: [f32; 2], to: [f32; 2], out: [f32; 2], upper: bool, gaps: &'static [Gap]) -> Run {
    let (low, high, floor) = if upper {
        (UPSTAIRS, EAVES, UPSTAIRS)
    } else {
        (FOOT, UPSTAIRS, FLOOR)
    };
    Run {
        from,
        to,
        low,
        high,
        floor,
        out: Some(out),
        gaps,
    }
}

const fn kitchen(from: [f32; 2], to: [f32; 2], out: [f32; 2], gaps: &'static [Gap]) -> Run {
    Run {
        from,
        to,
        low: FOOT,
        high: KITCHEN_EAVES,
        floor: FLOOR,
        out: Some(out),
        gaps,
    }
}

const fn inside(from: [f32; 2], to: [f32; 2], upper: bool, gaps: &'static [Gap]) -> Run {
    let (floor, high) = if upper {
        (UPSTAIRS, UPPER_CEILING)
    } else {
        (FLOOR, CEILING)
    };
    Run {
        from,
        to,
        low: floor,
        high,
        floor,
        out: None,
        gaps,
    }
}

const STREET: [f32; 2] = [0.0, -1.0];
const YARD_SIDE: [f32; 2] = [0.0, 1.0];
const TO_645: [f32; 2] = [-1.0, 0.0];
const TO_669: [f32; 2] = [1.0, 0.0];
const FRONT_DOOR: Gap = Gap {
    at: 1.6,
    width: 1.0,
    sill: 0.0,
    head: 2.65,
    door: Some(Leaf {
        id: "659-front-door",
        label: "Front door",
        into: 1.0,
        open: false,
        pair: None,
        high: false,
    }),
};
/// Its foot is below the floor that the wall's openings are measured from.
const OFFICE_DOOR: Gap = Gap {
    at: 19.72,
    width: 0.82,
    sill: OFFICE - FLOOR,
    head: OFFICE - FLOOR + 1.98,
    door: Some(Leaf {
        id: "659-office",
        label: "Door to the office",
        into: -1.0,
        open: false,
        pair: None,
        high: false,
    }),
};
const OLD_STAIRS_DOOR: Gap = Gap {
    at: 14.03,
    width: 0.7,
    sill: OLD_SILL,
    head: OLD_SILL + 2.05,
    door: Some(Leaf {
        id: "659-old-stairs",
        label: "Door to the old stairs",
        into: 1.0,
        open: true,
        pair: None,
        high: true,
    }),
};
const KITCHEN_DOOR: Gap = Gap {
    at: 3.25,
    width: 0.9,
    sill: 0.0,
    head: 2.1,
    door: Some(Leaf {
        id: "659-kitchen",
        label: "Door to the kitchen",
        into: 1.0,
        open: true,
        pair: None,
        high: true,
    }),
};

const UPPER_BATHROOM_DOOR: Gap = Gap {
    at: 10.9,
    width: 0.85,
    sill: 0.0,
    head: 2.1,
    door: Some(Leaf {
        id: "659-bathroom",
        label: "Door to the bathroom",
        into: -1.0,
        open: true,
        pair: None,
        high: true,
    }),
};

/// A wall upstairs that runs askew.
struct Slant {
    from: [f32; 2],
    to: [f32; 2],
    /// The paint on the side towards higher `u` and `v`, or towards the hall, and on the other.
    sides: [Mat; 2],
    /// A door in its middle, which opens away from the first side: its names, and whether it hangs at the far end.
    door: Option<(&'static str, &'static str, bool)>,
}

/// Round the lobby at the front end of the hall, which is a square turned by 45 degrees, and the end of the closets.
const SLANTS: [Slant; 4] = [
    Slant {
        from: [3.4, 5.3],
        to: [4.4, 4.3],
        sides: [Mat::Butter, Mat::Butter],
        door: Some(("659-small-bedroom", "Door to the small bedroom", true)),
    },
    Slant {
        from: [4.4, 4.3],
        to: [5.4, 5.3],
        sides: [Mat::Butter, Mat::Sunny],
        door: Some(("659-front-bedroom", "Door to the front bedroom", false)),
    },
    Slant {
        from: [4.4, 6.3],
        to: [5.4, 5.3],
        sides: [Mat::Putty, Mat::Butter],
        door: None,
    },
    Slant {
        from: [4.4, 4.3],
        to: [5.1, 3.6],
        sides: [Mat::Sunny, Mat::Trim],
        door: None,
    },
];
const SLANT_DOOR: f32 = 0.84;

impl Slant {
    fn length(&self) -> f32 {
        Vec2::from(self.from).distance(self.to.into())
    }

    /// The direction along it, and the one out of its first side.
    fn axes(&self) -> (Vec2, Vec2) {
        let along = (Vec2::from(self.to) - Vec2::from(self.from)).normalize();
        (along, along.perp())
    }

    fn at(&self, along: f32, out: f32) -> [f32; 2] {
        let (a, o) = self.axes();
        (Vec2::from(self.from) + a * along + o * out).into()
    }

    /// Its parts round the door: from and to along it, and how far they are above the floor.
    fn pieces(&self) -> Vec<(f32, f32, f32, f32)> {
        let (length, high) = (self.length(), UPPER_CEILING - UPSTAIRS);
        let (a, b) = ((length - SLANT_DOOR) / 2.0, (length + SLANT_DOOR) / 2.0);
        if self.door.is_some() {
            vec![(0.0, a, 0.0, high), (a, b, 2.1, high), (b, length, 0.0, high)]
        } else {
            vec![(0.0, length, 0.0, high)]
        }
    }
}

static RUNS: [Run; 39] = [
    // Outside, on the ground floor.
    outside(
        [0.0, 0.2],
        [10.2, 0.2],
        STREET,
        false,
        &[
            FRONT_DOOR,
            window(3.3, 0.85, 1.3, 2.15),
            window(6.2, 1.0, 0.55, 2.5),
            window(8.7, 1.0, 0.55, 2.5),
        ],
    ),
    outside(
        [0.0, 0.2],
        [0.0, 14.6],
        TO_645,
        false,
        &[
            window(1.9, 0.9, 0.75, 2.5),
            window(9.05, 0.9, 0.75, 2.5),
            window(11.45, 0.9, 0.75, 2.5),
        ],
    ),
    outside(
        [10.2, 0.2],
        [10.2, 12.2],
        TO_669,
        false,
        &[
            window(1.9, 0.9, 0.75, 2.5),
            window(7.9, 0.9, 0.75, 2.5),
            window(10.7, 0.9, 0.75, 2.5),
        ],
    ),
    outside(
        [8.1, 12.2],
        [10.2, 12.2],
        YARD_SIDE,
        false,
        &[window(9.1, 0.9, 0.75, 2.5)],
    ),
    outside([8.1, 12.2], [8.1, 14.6], TO_669, false, &[window(13.4, 0.75, 1.1, 2.4)]),
    outside([4.1, 14.6], [8.1, 14.6], YARD_SIDE, false, &[]),
    kitchen(
        [0.0, 14.6],
        [0.0, 20.4],
        TO_645,
        &[window(15.5, 0.8, 1.1, 2.2), window(17.6, 0.9, 1.1, 2.3)],
    ),
    kitchen(
        [4.1, 14.6],
        [4.1, 20.4],
        TO_669,
        &[
            shut(door(15.2, "659-back-door", "Back door", 1.0)),
            window(18.8, 0.9, 0.85, 2.4),
            OFFICE_DOOR,
        ],
    ),
    kitchen([0.0, 20.4], [4.1, 20.4], YARD_SIDE, &[]),
    // Between the rooms there. The stairs have their own wall, from the landing to where the second one starts.
    inside(
        [4.4, 0.35],
        [4.4, 7.0],
        false,
        &[shut(pair(
            2.7,
            1.5,
            ["659-foyer-front-room", "659-foyer-front-room-2"],
            "Double door between the foyer and the front room",
            1.0,
        ))],
    ),
    inside(
        [2.7, 7.0],
        [10.05, 7.0],
        false,
        &[
            pair(
                3.5,
                1.2,
                ["659-foyer-dining-room", "659-foyer-dining-room-2"],
                "Double door between the foyer and the dining room",
                -1.0,
            ),
            shut(pair(
                7.2,
                1.8,
                ["659-front-room-living-room", "659-front-room-living-room-2"],
                "Double door between the front room and the living room",
                -1.0,
            )),
        ],
    ),
    inside(
        [4.4, 7.0],
        [4.4, 12.2],
        false,
        &[door(
            10.7,
            "659-dining-room-living-room",
            "Door between the dining room and the living room",
            1.0,
        )],
    ),
    inside([0.15, 8.2], [1.3, 8.2], false, &[]),
    inside(
        [0.15, 12.2],
        [8.05, 12.2],
        false,
        &[
            door(3.55, "659-hallway", "Door to the hallway", 1.0),
            shut(door(
                5.5,
                "659-living-room-laundry",
                "Door between the living room and the laundry",
                1.0,
            )),
        ],
    ),
    inside(
        [2.75, 12.2],
        [2.75, 13.67],
        false,
        &[Gap {
            width: 0.8,
            ..door(
                12.88,
                "659-downstairs-bathroom",
                "Door to the downstairs bathroom",
                -1.0,
            )
        }],
    ),
    // Between the bathroom and the old stairs, whose second flight goes over it.
    Run {
        from: [1.2, 13.6],
        to: [2.1, 13.6],
        low: FLOOR,
        high: BATHROOM_CEILING,
        floor: FLOOR,
        out: None,
        gaps: &[],
    },
    inside([2.1, 13.6], [2.75, 13.6], false, &[]),
    inside([2.1, 13.6], [2.1, 14.5], false, &[OLD_STAIRS_DOOR]),
    inside([4.1, 12.2], [4.1, 14.45], false, &[passage(13.0, 0.9, 2.1)]),
    inside([0.15, 14.5], [4.1, 14.5], false, &[passage(3.03, 1.86, 2.85)]),
    inside(
        [1.7, 14.5],
        [1.7, 16.4],
        false,
        &[door(15.65, "659-pantry", "Door to the pantry", 1.0)],
    ),
    inside([0.15, 16.4], [3.95, 16.4], false, &[KITCHEN_DOOR]),
    // The inner wall of the office.
    Run {
        from: [0.15, 16.4],
        to: [3.95, 16.4],
        low: FOOT,
        high: OFFICE_CEILING,
        floor: OFFICE,
        out: None,
        gaps: &[],
    },
    // Outside, upstairs. The wide window at the back is boarded up.
    outside(
        [0.0, 0.2],
        [10.2, 0.2],
        STREET,
        true,
        &[window(2.3, 0.95, 0.75, 2.4), window(7.4, 2.1, 0.75, 2.4)],
    ),
    outside(
        [0.0, 0.2],
        [0.0, 14.6],
        TO_645,
        true,
        &[
            window(1.5, 0.75, 0.9, 2.4),
            window(4.72, 0.9, 0.75, 2.4),
            window(11.45, 0.75, 1.2, 2.4),
        ],
    ),
    outside(
        [10.2, 0.2],
        [10.2, 12.2],
        TO_669,
        true,
        &[window(4.72, 0.9, 0.75, 2.4), window(9.9, 0.9, 0.75, 2.4)],
    ),
    outside(
        [8.1, 12.2],
        [10.2, 12.2],
        YARD_SIDE,
        true,
        &[window(9.1, 0.9, 0.75, 2.4)],
    ),
    outside([8.1, 12.2], [8.1, 14.6], TO_669, true, &[window(13.4, 0.75, 1.1, 2.4)]),
    outside([0.0, 14.6], [8.1, 14.6], YARD_SIDE, true, &[]),
    // Between the rooms there: the front bedrooms with their closets, the third one, and the rooms beside the hall.
    inside([0.15, WELL], [3.4, WELL], true, &[]),
    inside(
        [5.4, WELL],
        [10.05, WELL],
        true,
        &[shut(door(
            6.15,
            "659-bedroom-bedroom",
            "Door between two bedrooms",
            1.0,
        ))],
    ),
    inside(
        [4.4, 0.35],
        [4.4, 4.3],
        true,
        &[Gap {
            width: 0.75,
            ..door(1.2, "659-small-bedroom-closet", "Door to the closet", -1.0)
        }],
    ),
    inside(
        [5.1, 0.35],
        [5.1, 3.6],
        true,
        &[Gap {
            width: 0.7,
            ..door(3.02, "659-front-bedroom-closet", "Door to the closet", 1.0)
        }],
    ),
    inside([4.45, 2.1], [5.05, 2.1], true, &[]),
    inside(
        [4.4, 6.3],
        [4.4, 12.2],
        true,
        &[shut(door(7.7, "659-third-bedroom", "Door to the third bedroom", 1.0))],
    ),
    inside([0.15, 8.2], [2.85, 8.2], true, &[]),
    inside(
        [2.85, 8.2],
        [2.85, 12.2],
        true,
        &[
            shut(door(8.95, "659-upstairs-closet", "Door to the closet", 1.0)),
            UPPER_BATHROOM_DOOR,
        ],
    ),
    inside([0.15, 9.55], [2.85, 9.55], true, &[]),
    inside(
        [0.15, 12.2],
        [8.05, 12.2],
        true,
        &[shut(door(3.62, "659-old-porch", "Door to the old back porch", 1.0))],
    ),
];

/// How a room looks. `low` is the paint of the lower part of its walls, and how high that goes.
struct Room {
    plan: [f32; 4],
    walls: Mat,
    low: Option<(Mat, f32)>,
    boards: bool,
    ceiling: f32,
}

const fn room(plan: [f32; 4], walls: Mat) -> Room {
    Room {
        plan,
        walls,
        low: None,
        boards: false,
        ceiling: CEILING,
    }
}

/// The rooms of the ground floor, out to the middle of their walls. The first that has a place wins.
static ROOMS: [Room; 14] = [
    // The green corner of the dining room, below the stairs.
    room([0.0, 8.2, 1.4, 8.5], Mat::Olive),
    room([0.0, 7.0, 1.3, 8.2], Mat::Putty),
    Room {
        low: Some((Mat::Trim, 0.95)),
        ..room([0.0, 0.0, 4.4, 7.0], Mat::Putty)
    },
    room([4.4, 0.0, 10.2, 7.0], Mat::Putty),
    room([0.0, 7.0, 4.4, 12.2], Mat::TanBrick),
    room([4.4, 7.0, 10.2, 12.2], Mat::Butter),
    Room {
        ceiling: BATHROOM_CEILING,
        ..room([0.0, 12.2, 2.75, 13.6], Mat::Putty)
    },
    Room {
        boards: true,
        ..room([0.0, 13.6, 2.1, 14.5], Mat::Stone)
    },
    Room {
        boards: true,
        ..room([2.1, 13.6, 2.75, 14.5], Mat::Trim)
    },
    Room {
        boards: true,
        ..room([2.75, 12.2, 4.1, 14.5], Mat::Trim)
    },
    room([4.1, 12.2, 8.1, 14.6], Mat::Slate),
    Room {
        boards: true,
        ceiling: KITCHEN_CEILING,
        ..room([1.7, 14.5, 4.1, 16.4], Mat::Trim)
    },
    Room {
        ceiling: KITCHEN_CEILING,
        ..room([0.0, 14.5, 1.7, 16.4], Mat::Trim)
    },
    Room {
        ceiling: KITCHEN_CEILING,
        ..room([0.0, 16.4, 4.1, 20.4], Mat::Butter)
    },
];
/// The rooms upstairs. The last is the hall with the stairwell.
static UPPER_ROOMS: [Room; 8] = [
    upper([0.0, 0.0, 4.4, WELL], Mat::Butter),
    upper([4.4, 0.0, 5.1, 3.6], Mat::Trim),
    upper([4.4, 0.0, 10.2, WELL], Mat::Sunny),
    upper([4.4, WELL, 10.2, 12.2], Mat::Putty),
    upper([0.0, 8.2, 2.85, 9.55], Mat::Trim),
    Room {
        low: Some((Mat::Trim, 1.2)),
        ..upper([0.0, 9.55, 2.85, 12.2], Mat::PaleBlue)
    },
    Room {
        boards: true,
        ..upper([0.0, 12.2, 8.1, 14.6], Mat::Stone)
    },
    upper([0.0, WELL, 4.4, 12.2], Mat::Butter),
];

const fn upper(plan: [f32; 4], walls: Mat) -> Room {
    Room {
        ceiling: UPPER_CEILING,
        ..room(plan, walls)
    }
}

static OFFICE_ROOM: Room = Room {
    ceiling: OFFICE_CEILING,
    ..room(OFFICE_PLAN, Mat::Putty)
};

/// The room at a place on the storey with this floor, as seen from a wall.
fn room_at([u, v]: [f32; 2], run: &Run, floor: f32) -> &'static Room {
    let has = |room: &&Room| u > room.plan[0] && v > room.plan[1] && u < room.plan[2] && v < room.plan[3];
    // Only the wall below the stairs is green, and not the outside wall that it meets.
    let skip = if run.is_across() { 0 } else { 1 };
    if floor > FLOOR {
        UPPER_ROOMS.iter().find(has).unwrap_or(&UPPER_ROOMS[7])
    } else if floor < FLOOR {
        &OFFICE_ROOM
    } else {
        ROOMS.iter().skip(skip).find(has).unwrap_or(&ROOMS[3])
    }
}

fn runs() -> impl Iterator<Item = &'static Run> {
    RUNS.iter()
}

impl Run {
    /// Whether it runs along `u`.
    fn is_across(&self) -> bool {
        self.from[1] == self.to[1]
    }

    /// Where it starts and ends along itself.
    fn ends(&self) -> (f32, f32) {
        if self.is_across() {
            (self.from[0], self.to[0])
        } else {
            (self.from[1], self.to[1])
        }
    }

    /// The plan of a part of it, from `s0` to `s1` along it, and from `d0` to `d1` inwards from its outer face.
    fn part(&self, s0: f32, s1: f32, d0: f32, d1: f32) -> [f32; 4] {
        let across = self.is_across();
        let line = if across { self.from[1] } else { self.from[0] };
        let (face, inwards) = match self.out {
            Some(out) => (line, -(out[0] + out[1])),
            None => (line - INNER / 2.0, 1.0),
        };
        let (a, b) = (face + inwards * d0, face + inwards * d1);
        let (a, b) = (a.min(b), a.max(b));
        if across { [s0, a, s1, b] } else { [a, s0, b, s1] }
    }

    fn thickness(&self) -> f32 {
        if self.out.is_some() { OUTER } else { INNER }
    }

    /// The parts of it round those openings that `open` picks: from and to along it, foot and top.
    fn pieces(&self, open: impl Fn(&Gap) -> bool) -> Vec<(f32, f32, f32, f32)> {
        let (mut from, end) = self.ends();
        let mut pieces = Vec::new();
        for gap in self.gaps.iter().filter(|gap| open(gap)) {
            let (s0, s1) = (gap.at - gap.width / 2.0, gap.at + gap.width / 2.0);
            pieces.push((from, s0, self.low, self.high));
            pieces.push((s0, s1, self.low, self.floor + gap.sill));
            pieces.push((s0, s1, self.floor + gap.head, self.high));
            from = s1;
        }
        pieces.push((from, end, self.low, self.high));
        pieces.retain(|(s0, s1, low, high)| s1 - s0 > 0.01 && high - low > 0.01);
        pieces
    }
}

fn place([u, v]: [f32; 2]) -> Vec2 {
    CORNER + ACROSS * u + BACK * v
}

fn spot(u: f32, v: f32, y: f32) -> Vec3 {
    let p = place([u, v]);
    Vec3::new(p.x, y, p.y)
}

/// A direction on the plan.
fn way([u, v]: [f32; 2]) -> Vec2 {
    ACROSS * u + BACK * v
}

fn outline([u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
    [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
        .map(|p| place(p).into())
        .to_vec()
}

fn post(u: f32, v: f32, width: f32) -> [f32; 4] {
    let half = width / 2.0;
    [u - half, v - half, u + half, v + half]
}

/// The height of the second flight at `u`.
fn on_second(u: f32) -> f32 {
    TURN_Y + (UPSTAIRS - TURN_Y) * (u - SECOND[0]) / (SECOND[2] - SECOND[0])
}

/// The height of stairs at `v`.
fn on_stairs(plan: [f32; 4], (y0, y1): (f32, f32), v: f32) -> f32 {
    y0 + (y1 - y0) * (v - plan[1]) / (plan[3] - plan[1])
}

fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(outline(OFFICE_PLAN), OFFICE)]
}

fn doors() -> Vec<Door> {
    let mut doors = Vec::new();
    for (run, gap, leaf) in runs().flat_map(|run| run.gaps.iter().filter_map(move |gap| Some((run, gap, gap.door?)))) {
        let (s0, s1) = (gap.at - gap.width / 2.0, gap.at + gap.width / 2.0);
        let [u0, v0, u1, v1] = run.part(s0, s1, 0.0, run.thickness());
        let mut hang = |id: &'static str, s: f32, towards: f32, width: f32| {
            let (hinge, along, into) = if run.is_across() {
                ([s, (v0 + v1) / 2.0], [towards, 0.0], [0.0, leaf.into])
            } else {
                ([(u0 + u1) / 2.0, s], [0.0, towards], [leaf.into, 0.0])
            };
            doors.push(Door {
                id,
                label: leaf.label,
                hinge: spot(hinge[0], hinge[1], run.floor + gap.sill + 0.01),
                along: way(along),
                into: way(into),
                width,
                height: (gap.head - gap.sill).min(2.1) - 0.03,
                mat: if gap.has_transom() { Mat::Charcoal } else { Mat::Trim },
                panes: match id {
                    "659-old-stairs" => 3,
                    "659-old-porch" => 1,
                    _ => 0,
                },
                open: leaf.open,
            });
        };
        match leaf.pair {
            Some(second) => {
                hang(leaf.id, s0, 1.0, gap.width / 2.0);
                hang(second, s1, -1.0, gap.width / 2.0);
            }
            None if leaf.high => hang(leaf.id, s1, -1.0, gap.width),
            None => hang(leaf.id, s0, 1.0, gap.width),
        }
    }
    // This one is too narrow for a player, who can only look in.
    let ([u, v], width, height) = NOOK_DOOR;
    doors.push(Door {
        id: "659-under-stairs-pantry",
        label: "Narrow door to the pantry under the old stairs",
        hinge: spot(u, v, FLOOR + 0.01),
        along: way([0.0, -1.0]),
        into: way([1.0, 0.0]),
        width,
        height: height - 0.02,
        mat: Mat::Trim,
        panes: 0,
        open: false,
    });
    for (slant, (id, label, far)) in SLANTS.iter().filter_map(|slant| Some((slant, slant.door?))) {
        let (along, out) = slant.axes();
        let side = if far { 1.0 } else { -1.0 };
        let [u, v] = slant.at((slant.length() + side * SLANT_DOOR) / 2.0, 0.0);
        doors.push(Door {
            id,
            label,
            hinge: spot(u, v, UPSTAIRS + 0.01),
            along: way((along * -side).into()),
            into: way((-out).into()),
            width: SLANT_DOOR,
            height: 2.07,
            mat: Mat::Trim,
            panes: 0,
            open: true,
        });
    }
    doors
}

#[derive(Clone, Copy, PartialEq)]
enum Lamp {
    Plain,
    /// A ceiling fan with lamps below it.
    Fan,
    Chandelier,
}

/// The place of each lamp on its ceiling, its kind, and how far below it shines.
fn lamps() -> Vec<(Vec3, Lamp, f32)> {
    use Lamp::*;
    let down = [
        ([2.6, 2.6], Chandelier, 1.05),
        ([7.2, 3.4], Plain, 0.1),
        ([1.9, 10.3], Fan, 0.95),
        ([7.2, 9.6], Fan, 0.95),
        ([3.42, 13.2], Plain, 0.5),
        ([2.45, 12.85], Plain, CEILING - BATHROOM_CEILING + 0.03),
        ([6.0, 13.4], Plain, 0.1),
    ];
    let wing = [
        ([2.1, 18.4], Fan, 0.6),
        ([2.9, 15.4], Plain, 0.1),
        ([0.9, 15.4], Plain, 0.1),
    ];
    let office = (spot(2.0, 18.3, OFFICE_CEILING), Plain, 0.05);
    let up = [
        ([2.3, 2.8], Fan, 0.8),
        ([7.4, 2.8], Fan, 0.8),
        ([1.6, 6.4], Chandelier, 1.3),
        ([3.6, 7.4], Plain, 0.1),
        ([3.62, 11.2], Chandelier, 0.7),
        ([1.5, 8.9], Plain, 0.1),
        ([1.9, 10.9], Plain, 0.3),
        ([7.2, 9.0], Plain, 0.1),
        ([4.0, 13.4], Plain, 0.1),
    ];
    let on = |ceiling: f32| move |([u, v], lamp, drop): ([f32; 2], Lamp, f32)| (spot(u, v, ceiling), lamp, drop);
    down.into_iter()
        .map(on(CEILING))
        .chain(wing.into_iter().map(on(KITCHEN_CEILING)))
        .chain(up.into_iter().map(on(UPPER_CEILING)))
        .chain([office])
        .collect()
}

/// The lanterns on the walls of the porches.
const LANTERNS: [([f32; 2], f32); 2] = [([2.5, 0.08], 36.05), ([4.22, 16.6], 36.2)];

/// The trees on the lot and in front of it: the middle, height, and radius of the crown.
const TREES: [([f32; 2], f32, f32); 2] = [([-3.6, -9.3], 17.3, 6.0), ([9.6, 22.3], 5.5, 2.4)];

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let parts = [
        ([-0.5, -0.3, 10.7, 12.7], 44.1),
        ([-0.5, 12.7, 8.6, 15.1], 42.6),
        ([-0.5, 15.1, 4.7, 20.9], 39.1),
        ([-0.35, -3.4, 10.55, -0.3], 38.2),
        ([4.7, 15.1, 6.9, 18.5], 37.2),
    ];
    parts
        .into_iter()
        .chain(CHIMNEYS)
        .map(|(plan, top)| (outline(plan), top))
        .collect()
}

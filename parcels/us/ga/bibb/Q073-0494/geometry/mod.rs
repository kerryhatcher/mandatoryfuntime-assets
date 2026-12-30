//! 1257 Oglethorpe St: the Tattnall Square Center for the Arts of Mercer University, a Presbyterian church of about 1930 in red brick, with a square tower, a slender slate spire and a porch of pale cast stone. It has been a theatre since the works of 2013.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0494"],
    address: "1257 Oglethorpe St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, tower with its pale parapet, slate spire, stone porch with a pointed white door and two lanterns, steps, iron rails, pointed windows, beds",
            known: Known::Seen,
            from: "Photos of the university and of the Georgia Trust, looked at only",
        },
        Evidence {
            what: "The height of the spire, scaled from the tower in a photo",
            known: Known::Seen,
            from: "Photo of the Georgia Trust, looked at only",
        },
        Evidence {
            what: "No door or steps at the east end: a strip of grass a metre wide, then the drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "On the north of the wing at the east end: a walk of concrete from the drive, steps down from it between the building and a low wall, and a landing before the wall of the wing",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "How deep that landing lies, 0.4 m",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The door at that landing, which the roof hides, and how high the low wall is",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back, the north side and the wings behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The theatre: articles tell that the church hall became a theatre and the Sunday school rooms studios, shops and offices, but no plan was found. The seats and the stage are our own, and the rooms behind stay shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-959.4, 1234.5));

pub static HOME: Home = Home {
    at: [-984.81, 1223.70, 90.3],
    floor: 33.75,
    coat: Coat {
        wall: C(0x9a4a3b),
        boards: None,
        base: C(0x6e352b),
        trim: C(0xe9e4d6),
        shutter: C(0x2a302e),
        roof: C(0x77797b),
        door: C(0xf1efe9),
    },
    parts: &[
        Part::new([4.8, 4.2, 17.9, 22.4], 5.5, 0.3, Crown::Deep(13.1)),
        Part::new([4.8, 22.4, 17.9, 39.5], 3.1, 0.3, Crown::Deep(6.8)),
        Part::new([4.5, 39.5, 15.6, 47.0], 3.0, 0.3, Crown::Deep(6.0)),
        Part::new([0.2, 32.7, 4.8, 41.2], 2.4, 0.3, Crown::Wide(5.6)),
        Part::new([0.0, 24.2, 4.8, 30.2], 2.8, 0.3, Crown::Wide(5.0)),
        Part::new([14.7, 0.9, 19.2, 6.0], 14.0, 0.12, Crown::Flat(0.0)),
        Part::new([9.0, 1.6, 14.7, 4.2], 5.9, 0.12, Crown::Flat(0.0)),
    ],
    turrets: &[Turret {
        middle: [16.95, 3.45],
        r: 1.05,
        sides: 8,
        from: Some(13.9),
        eaves: 14.6,
        peak: 24.0,
        windows: &[],
    }],
    walls: &[
        (On::Front(4.2), &[sash(&[11.35], 0.36, [5.85, 6.95]).panes([2, 4])]),
        (On::Back(22.4), &[sash(&[11.35], 0.36, [5.85, 6.95]).panes([2, 4])]),
        (
            On::Left(4.8),
            &[sash(&[5.72, 8.75, 11.78, 14.82, 17.85, 20.88], 0.46, [0.65, 2.75]).panes([2, 4])],
        ),
        (
            On::Right(17.9),
            &[sash(&[7.64, 10.92, 14.2, 17.48, 20.76], 0.46, [0.65, 2.75]).panes([2, 4])],
        ),
        (
            On::Back(39.5),
            &[
                sash(&[16.75], 0.46, [0.65, 2.55]).panes([2, 4]),
                sash(&[11.35], 0.36, [3.45, 4.55]).panes([2, 4]),
            ],
        ),
        (On::Left(4.8), &[sash(&[23.2, 31.4], 0.46, [0.65, 2.55]).panes([2, 4])]),
        (
            On::Right(17.9),
            &[sash(&[23.82, 26.67, 29.52, 32.38, 35.23, 38.08], 0.46, [0.65, 2.55]).panes([2, 4])],
        ),
        (On::Front(39.5), &[sash(&[10.05], 0.36, [3.35, 4.45]).panes([2, 4])]),
        (
            On::Back(47.0),
            &[
                sash(&[5.89, 8.66, 11.44, 14.21], 0.46, [0.65, 2.55]).panes([2, 4]),
                sash(&[10.05], 0.36, [3.35, 4.45]).panes([2, 4]),
            ],
        ),
        (
            On::Left(4.5),
            &[
                sash(&[42.58, 45.53], 0.46, [0.65, 2.55]).panes([2, 4]),
                hole(Kind::Door, &[42.6], 0.45, [-3.55, -1.5]),
            ],
        ),
        (
            On::Right(15.6),
            &[sash(&[41.38, 45.12], 0.46, [0.65, 2.55]).panes([2, 4])],
        ),
        (On::Front(32.7), &[sash(&[2.5], 0.42, [0.65, 2.05]).panes([2, 4])]),
        (On::Back(41.2), &[sash(&[2.3], 0.42, [0.65, 2.05]).panes([2, 4])]),
        (
            On::Left(0.2),
            &[
                sash(&[34.12, 36.95, 39.78], 0.42, [0.65, 2.05]).panes([2, 4]),
                sash(&[36.95], 0.36, [2.75, 3.85]).panes([2, 4]),
            ],
        ),
        (On::Front(24.2), &[sash(&[1.2, 3.6], 0.46, [0.65, 2.45]).panes([2, 4])]),
        (On::Back(30.2), &[sash(&[1.2, 3.6], 0.46, [0.65, 2.45]).panes([2, 4])]),
        (
            On::Left(0.0),
            &[
                sash(&[25.7, 28.7], 0.46, [0.65, 2.45]).panes([2, 4]),
                sash(&[27.2], 0.36, [3.15, 4.01]).panes([2, 4]),
            ],
        ),
        (On::Right(4.8), &[sash(&[27.2], 0.36, [3.15, 4.01]).panes([2, 4])]),
        (On::Back(6.0), &[sash(&[18.55], 0.46, [0.65, 2.75]).panes([2, 4])]),
        (
            On::Right(19.2),
            &[sash(&[2.17, 4.72], 0.46, [0.65, 2.75]).panes([2, 4])],
        ),
        (On::Front(1.6), &[hole(Kind::Glazed, &[11.8], 0.48, [0.0, 2.15])]),
        (On::Left(9.0), &[sash(&[2.9], 0.46, [0.65, 2.75]).panes([2, 4])]),
        (
            On::Front(0.9),
            &[
                hole(Kind::Fixed([4, 6]), &[16.95], 0.75, [7.0, 11.6]),
                sash(&[16.95], 0.5, [0.9, 2.4]).panes([3, 3]),
            ],
        ),
        (
            On::Right(19.2),
            &[
                hole(Kind::Fixed([4, 6]), &[3.45], 0.75, [7.0, 11.6]),
                sash(&[3.45], 0.5, [0.9, 2.4]).panes([3, 3]),
            ],
        ),
        (On::Front(4.2), &[hole(Kind::Arched(2), &[11.35], 0.55, [7.4, 9.2])]),
    ],
    porches: &[
        Porch {
            deck: [11.0, 0.5, 12.6, 1.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.8, 0.5], On::Front(0.0), 1.4, Mat::Stone)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        // The top of the steps down to the landing on the north: the walk goes on over it.
        Porch {
            deck: [1.08, 41.81, 1.58, 43.41],
            y: [-3.1, -3.07],
            beam: 0.0,
            over: 0.0,
            roof: Crown::Bare,
            steps: &[([1.58, 42.61], On::Right(0.0), 1.5, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[&[
            [14.4, -1.4],
            [20.6, -1.4],
            [20.6, 6.4],
            [19.4, 6.4],
            [19.4, 0.6],
            [14.4, 0.6],
        ]],
        paths: &[
            (Mat::Stone, &[[11.8, 0.1], [11.8, -8.3]], 3.0),
            (Mat::Concrete, &[[0.78, 47.8], [0.78, 41.81]], 1.4),
            (Mat::Concrete, &[[1.58, 42.61], [4.5, 42.61]], 1.6),
        ],
        walls: &[(&[[1.6, 43.5], [4.45, 43.5]], 0.15, 0.3, Mat::Concrete)],
        shrubs: &[
            ([14.9, -0.6], 0.4, 0.5, Mat::DarkLeaf),
            ([16.2, -0.7], 0.4, 0.5, Mat::DarkLeaf),
            ([17.5, -0.6], 0.4, 0.5, Mat::DarkLeaf),
            ([19.9, 1.4], 0.4, 0.5, Mat::DarkLeaf),
            ([20.0, 3.2], 0.4, 0.5, Mat::DarkLeaf),
            ([20.0, 5.0], 0.4, 0.5, Mat::DarkLeaf),
            ([3.6, 9.0], 1.2, 2.0, Mat::DarkLeaf),
            ([18.9, 22.6], 1.0, 1.8, Mat::DarkLeaf),
        ],
        coolers: &[[2.0, 9.1], [2.0, 10.4], [3.2, 9.1], [3.2, 10.4]],
        trees: &[[-938.5, 1249.5, 1.5, 12.8]],
        lot: &[[-931.9, 1220.8], [-981.8, 1222.0], [-981.3, 1247.5], [-931.8, 1250.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "oglethorpe_st_1257",
    storeys: &[[0.0, 5.2]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [9.0, 1.6, 14.7, 4.2],
        }, // hall
        Section {
            level: 0,
            plan: [4.8, 4.2, 17.9, 22.4],
        }, // empty
    ],
};

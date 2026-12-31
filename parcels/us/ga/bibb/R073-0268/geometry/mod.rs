//! 520 Mulberry St: Spearman Lofts, a building of buff brick of about 1920 with four storeys, homes over a front of pale marble with round arches in black frames.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0268"],
    address: "520 Mulberry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Marble with three arches in black frames, letters of the optician, lanterns, further door, buff brick, green windows and cornice",
            known: Known::Seen,
            from: "Photo at the preservation awards of the Historic Macon Foundation, looked at only of 2019",
        },
        Evidence {
            what: "Homes upstairs, shop below",
            known: Known::Seen,
            from: "List of the preservation awards of 2019",
        },
        Evidence {
            what: "The upper windows of the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "All the rooms: only that there are homes over a shop is known. The two floors above the first are shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(144.0, 8.0));

pub static HOME: Home = Home {
    at: [152.90, -3.40, 180.0],
    floor: -1.2,
    coat: Coat {
        wall: C(0xc9b48c),
        boards: None,
        base: C(0xdedad2),
        trim: C(0x47604c),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x1b1c1f),
    },
    parts: &[
        Part::new([0.0, 0.0, 16.3, 25.2], 18.0, 0.0, Crown::Flat(0.0)),
        Part::new([0.6, 25.2, 14.0, 29.6], 2.0, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.0, 16.3], [-0.2, 4.6], 0.04, C(0xdcd8d0)),
        Skin(On::Front(0.0), [0.6, 0.63], [-0.2, 4.6], 0.075, C(0xb9b4ab)),
        Skin(On::Front(0.0), [4.15, 4.18], [-0.2, 4.6], 0.075, C(0xb9b4ab)),
        Skin(On::Front(0.0), [7.65, 7.68], [-0.2, 4.6], 0.075, C(0xb9b4ab)),
        Skin(On::Front(0.0), [11.2, 11.23], [-0.2, 4.6], 0.075, C(0xb9b4ab)),
        Skin(On::Front(0.0), [12.3, 12.33], [-0.2, 4.6], 0.075, C(0xb9b4ab)),
        Skin(On::Front(0.0), [15.0, 15.03], [-0.2, 4.6], 0.075, C(0xb9b4ab)),
    ],
    lumps: &[
        ([-0.05, -0.3, 16.35, 0.0], 4.6, 4.95, C(0xd3cec4)),
        ([-0.1, -0.55, 16.4, 0.0], 16.75, 17.15, C(0x47604c)),
        ([-0.05, -0.3, 16.35, 0.0], 16.4, 16.75, C(0x47604c)),
        ([0.0, -0.1, 16.3, 0.0], 12.35, 12.5, C(0xb09a72)),
        ([0.0, -0.1, 16.3, 0.0], 8.45, 8.6, C(0xb09a72)),
        ([0.1, -0.42, 0.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([0.6, -0.42, 0.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([1.1, -0.42, 1.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([1.6, -0.42, 1.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([2.1, -0.42, 2.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([2.6, -0.42, 2.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([3.1, -0.42, 3.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([3.6, -0.42, 3.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([4.1, -0.42, 4.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([4.6, -0.42, 4.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([5.1, -0.42, 5.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([5.6, -0.42, 5.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([6.1, -0.42, 6.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([6.6, -0.42, 6.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([7.1, -0.42, 7.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([7.6, -0.42, 7.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([8.1, -0.42, 8.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([8.6, -0.42, 8.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([9.1, -0.42, 9.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([9.6, -0.42, 9.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([10.1, -0.42, 10.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([10.6, -0.42, 10.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([11.1, -0.42, 11.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([11.6, -0.42, 11.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([12.1, -0.42, 12.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([12.6, -0.42, 12.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([13.1, -0.42, 13.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([13.6, -0.42, 13.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([14.1, -0.42, 14.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([14.6, -0.42, 14.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([15.1, -0.42, 15.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([15.6, -0.42, 15.82, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([16.1, -0.42, 16.32, -0.02], 16.45, 16.72, C(0xd8d2c2)),
        ([0.34, -0.32, 0.56, -0.07], 2.5, 3.0, C(0x1b1c1f)),
        ([4.04, -0.32, 4.26, -0.07], 2.5, 3.0, C(0x1b1c1f)),
        ([7.54, -0.32, 7.76, -0.07], 2.5, 3.0, C(0x1b1c1f)),
        ([11.19, -0.32, 11.41, -0.07], 2.5, 3.0, C(0x1b1c1f)),
        ([15.29, -0.32, 15.51, -0.07], 2.5, 3.0, C(0x1b1c1f)),
        ([11.35, -0.95, 12.15, -0.45], -0.1, 0.55, C(0x3b3f3c)),
        ([15.2, -0.95, 16.0, -0.45], -0.1, 0.55, C(0x3b3f3c)),
    ],

    signs: &[Plate {
        on: On::Front(0.0),
        at: [5.9, 4.2],
        text: "FINCH FRAME OPTICAL",
        dot: 0.026,
        mat: Mat::Trim,
        board: Plank::Flat(1.62, 0.36, C(0x26423c)),
    }],
    units: &[
        ([12.3, 4.0], 18.1),
        ([10.5, 4.0], 18.1),
        ([4.8, 7.8], 18.1),
        ([1.9, 7.8], 18.1),
        ([3.3, 10.2], 18.1),
        ([12.3, 15.5], 18.1),
        ([11.1, 17.4], 18.1),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Arched(2), &[2.4, 5.9, 9.4], 1.25, [0.35, 3.7]),
                hole(Kind::Entrance, &[13.6], 0.55, [0.0, 2.3]),
                sash(&[2.2, 5.2, 8.2, 11.2, 14.1], 0.6, [5.6, 7.9]).panes([2, 2]),
                sash(&[2.2, 5.2, 8.2, 11.2, 14.1], 0.6, [9.5, 11.8]).panes([2, 2]),
                sash(&[2.2, 5.2, 8.2, 11.2, 14.1], 0.6, [13.4, 15.6]).panes([2, 2]),
            ],
        ),
        (
            On::Back(25.2),
            &[
                sash(&[2.6, 5.6, 8.6, 11.6], 0.5, [5.6, 7.7]).panes([2, 2]),
                sash(&[2.6, 5.6, 8.6, 11.6], 0.5, [9.5, 11.6]).panes([2, 2]),
                sash(&[2.6, 5.6, 8.6, 11.6], 0.5, [13.4, 15.4]).panes([2, 2]),
                hole(Kind::Door, &[15.2], 0.48, [0.0, 2.1]),
            ],
        ),
    ],
    porches: &[
        // The lane behind is a little higher than the floor: a sunk landing before the back door.
        Porch {
            deck: [14.4, 25.2, 16.0, 26.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[[136.6, -3.4], [153.0, -3.4], [153.0, 33.0], [136.6, 33.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "mulberry_st_520",
    storeys: &[[0.0, 4.4], [5.0, 8.5]],
    trim: C(0xe9e6dd),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 11.6, 15.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 15.0, 5.6, 20.0],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 20.0, 5.6, 25.2],
        }, // store
        Section {
            level: 0,
            plan: [5.6, 15.0, 11.6, 20.0],
        }, // waiting
        Section {
            level: 0,
            plan: [5.6, 20.0, 8.6, 25.2],
        }, // half
        Section {
            level: 0,
            plan: [8.6, 20.0, 11.6, 25.2],
        }, // store
        Section {
            level: 0,
            plan: [11.6, 0.0, 16.3, 25.2],
        }, // hall
        Section {
            level: 1,
            plan: [7.4, 9.6, 16.3, 15.2],
        }, // hall
        Section {
            level: 1,
            plan: [0.0, 0.0, 7.4, 6.6],
        }, // living
        Section {
            level: 1,
            plan: [0.0, 6.6, 7.4, 11.0],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.0, 14.0, 4.6, 19.6],
        }, // bed
        Section {
            level: 1,
            plan: [4.6, 14.0, 7.4, 19.6],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 11.0, 7.4, 14.0],
        }, // hall
        Section {
            level: 1,
            plan: [0.0, 19.6, 7.4, 25.2],
        }, // bed
        Section {
            level: 1,
            plan: [7.4, 0.0, 15.0, 6.0],
        }, // living
        Section {
            level: 1,
            plan: [15.0, 3.7, 16.3, 9.6],
        }, // stairs
        Section {
            level: 1,
            plan: [15.0, 0.0, 16.3, 3.7],
        }, // closet
        Section {
            level: 1,
            plan: [7.4, 6.0, 15.0, 9.6],
        }, // kitchen
        Section {
            level: 1,
            plan: [7.4, 15.2, 9.4, 25.2],
        }, // hall
        Section {
            level: 1,
            plan: [9.4, 19.4, 16.3, 25.2],
        }, // bed
        Section {
            level: 1,
            plan: [9.4, 15.2, 12.4, 19.4],
        }, // bath
        Section {
            level: 1,
            plan: [12.4, 15.2, 16.3, 19.4],
        }, // store
    ],
};

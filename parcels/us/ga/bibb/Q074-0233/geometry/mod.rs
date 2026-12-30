//! 947 Cherry St: six houses in a row on the rising street, five narrow ones alike and a wider one at the east end, all under long red hipped roofs with red-roofed porches, above their front gardens.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0233"],
    address: "947 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Red roofs, their hips and small dormers, porch roofs, walks with steps, clipped shrubs, flowering trees, garden and red-roofed outbuildings behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "How high each house stands, from the ground before it",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(-546.5, 123.9),
        Vec2::new(-577.5, 123.8),
        Vec2::new(-566.6, 123.1),
        Vec2::new(-556.7, 123.2),
        Vec2::new(-536.3, 123.2),
    ],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-524.4, 123.2));

pub static HOME: Home = Home {
    at: [-531.20, 133.67, 0.0],
    floor: 13.42,
    coat: Coat {
        wall: C(0xe6dcc6),
        boards: Some(0.14),
        base: C(0x87493a),
        trim: C(0xf5f3ec),
        shutter: C(0x2a302e),
        roof: C(0x7b4238),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.2, 4.6, 11.6, 18.4], 6.8, 0.35, Crown::Hip(9.4)),
        Part::new([-9.59, 5.0, -1.61, 20.0], 7.88, 0.4, Crown::Hip(10.58)),
        Part::new([-19.8, 5.0, -12.01, 20.0], 8.36, 0.4, Crown::Hip(11.06)),
        Part::new([-30.0, 5.0, -22.41, 20.0], 8.92, 0.4, Crown::Hip(11.62)),
        Part::new([-39.9, 5.0, -32.37, 20.0], 9.49, 0.4, Crown::Hip(12.19)),
        Part::new([-50.1, 5.0, -42.61, 20.0], 10.13, 0.4, Crown::Hip(12.83)),
    ],
    walls: &[
        (
            On::Front(4.6),
            &[
                hole(Kind::Glazed, &[4.6], 0.48, [0.0, 2.15]),
                sash(&[1.62, 7.33, 10.17], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(18.4),
            &[
                hole(Kind::Glazed, &[7.33], 0.45, [0.0, 2.1]),
                sash(&[1.62, 4.48, 10.17], 0.46, [0.65, 2.55]),
                sash(&[1.62, 4.48, 7.33, 10.17], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Left(0.2),
            &[
                sash(&[6.32, 9.77, 13.22, 16.67], 0.46, [0.65, 2.55]),
                sash(&[6.32, 9.77, 13.22, 16.67], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Right(11.6),
            &[
                sash(&[6.32, 9.77, 13.22, 16.67], 0.46, [0.65, 2.55]),
                sash(&[6.32, 9.77, 13.22, 16.67], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[-3.61], 0.46, [0.98, 3.13]),
                sash(&[-7.59], 0.46, [1.58, 3.48]),
                sash(&[-7.59, -3.61], 0.46, [5.08, 6.78]),
            ],
        ),
        (
            On::Left(-9.59),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [1.58, 3.48]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [5.08, 6.78]),
            ],
        ),
        (
            On::Right(-1.61),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [1.58, 3.48]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [5.08, 6.78]),
            ],
        ),
        (
            On::Back(20.0),
            &[
                sash(&[-7.59, -3.61], 0.45, [1.58, 3.48]),
                sash(&[-7.59, -3.61], 0.45, [5.08, 6.78]),
            ],
        ),
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[-14.01], 0.46, [1.46, 3.61]),
                sash(&[-17.85], 0.46, [2.06, 3.96]),
                sash(&[-17.85, -13.96], 0.46, [5.56, 7.26]),
            ],
        ),
        (
            On::Left(-19.8),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [2.06, 3.96]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [5.56, 7.26]),
            ],
        ),
        (
            On::Right(-12.01),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [2.06, 3.96]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [5.56, 7.26]),
            ],
        ),
        (
            On::Back(20.0),
            &[
                sash(&[-17.85, -13.96], 0.45, [2.06, 3.96]),
                sash(&[-17.85, -13.96], 0.45, [5.56, 7.26]),
            ],
        ),
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[-24.41], 0.46, [2.02, 4.17]),
                sash(&[-28.1], 0.46, [2.62, 4.52]),
                sash(&[-28.1, -24.31], 0.46, [6.12, 7.82]),
            ],
        ),
        (
            On::Left(-30.0),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [2.62, 4.52]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [6.12, 7.82]),
            ],
        ),
        (
            On::Right(-22.41),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [2.62, 4.52]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [6.12, 7.82]),
            ],
        ),
        (
            On::Back(20.0),
            &[
                sash(&[-28.1, -24.31], 0.45, [2.62, 4.52]),
                sash(&[-28.1, -24.31], 0.45, [6.12, 7.82]),
            ],
        ),
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[-34.37], 0.46, [2.59, 4.74]),
                sash(&[-38.02], 0.46, [3.19, 5.09]),
                sash(&[-38.02, -34.25], 0.46, [6.69, 8.39]),
            ],
        ),
        (
            On::Left(-39.9),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [3.19, 5.09]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [6.69, 8.39]),
            ],
        ),
        (
            On::Right(-32.37),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [3.19, 5.09]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [6.69, 8.39]),
            ],
        ),
        (
            On::Back(20.0),
            &[
                sash(&[-38.02, -34.25], 0.45, [3.19, 5.09]),
                sash(&[-38.02, -34.25], 0.45, [6.69, 8.39]),
            ],
        ),
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[-44.61], 0.46, [3.23, 5.38]),
                sash(&[-48.23], 0.46, [3.83, 5.73]),
                sash(&[-48.23, -44.48], 0.46, [7.33, 9.03]),
            ],
        ),
        (
            On::Left(-50.1),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [3.83, 5.73]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [7.33, 9.03]),
            ],
        ),
        (
            On::Right(-42.61),
            &[
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [3.83, 5.73]),
                sash(&[6.88, 10.62, 14.38, 18.12], 0.45, [7.33, 9.03]),
            ],
        ),
        (
            On::Back(20.0),
            &[
                sash(&[-48.23, -44.48], 0.45, [3.83, 5.73]),
                sash(&[-48.23, -44.48], 0.45, [7.33, 9.03]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.2, 0.0, 11.6, 4.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[
                [0.5, 0.3],
                [3.2, 0.3],
                [5.9, 0.3],
                [8.6, 0.3],
                [11.3, 0.3],
                [0.5, 2.4],
                [0.5, 4.5],
                [11.3, 2.4],
                [11.3, 4.5],
            ],
            rails: &[
                &[[0.7, 0.3], [3.0, 0.3]],
                &[[6.1, 0.3], [8.4, 0.3]],
                &[[8.8, 0.3], [11.1, 0.3]],
                &[[0.5, 0.5], [0.5, 2.2]],
                &[[0.5, 2.6], [0.5, 4.3]],
                &[[11.3, 0.5], [11.3, 2.2]],
                &[[11.3, 2.6], [11.3, 4.3]],
            ],
            steps: &[([4.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.53, 18.4, 8.12, 19.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.33, 19.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-9.59, 0.2, -1.61, 5.0],
            y: [0.92, 3.63],
            beam: 0.35,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[[-9.29, 0.5], [-6.83, 0.5], [-4.37, 0.5], [-1.91, 0.5]],
            rails: &[
                &[[-9.09, 0.5], [-7.03, 0.5]],
                &[[-6.63, 0.5], [-4.57, 0.5]],
                &[[-9.29, 0.7], [-9.29, 4.9]],
                &[[-1.91, 0.7], [-1.91, 4.9]],
            ],
            steps: &[([-3.14, 0.2], On::Front(0.0), 1.6, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-19.8, 0.2, -12.01, 5.0],
            y: [1.4, 4.11],
            beam: 0.35,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[[-19.5, 0.5], [-17.1, 0.5], [-14.71, 0.5], [-12.31, 0.5]],
            rails: &[
                &[[-19.3, 0.5], [-17.3, 0.5]],
                &[[-16.9, 0.5], [-14.91, 0.5]],
                &[[-19.5, 0.7], [-19.5, 4.9]],
                &[[-12.31, 0.7], [-12.31, 4.9]],
            ],
            steps: &[([-13.51, 0.2], On::Front(0.0), 1.6, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-30.0, 0.2, -22.41, 5.0],
            y: [1.96, 4.67],
            beam: 0.35,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[[-29.7, 0.5], [-27.37, 0.5], [-25.04, 0.5], [-22.71, 0.5]],
            rails: &[
                &[[-29.5, 0.5], [-27.57, 0.5]],
                &[[-27.17, 0.5], [-25.24, 0.5]],
                &[[-29.7, 0.7], [-29.7, 4.9]],
                &[[-22.71, 0.7], [-22.71, 4.9]],
            ],
            steps: &[([-23.88, 0.2], On::Front(0.0), 1.6, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-39.9, 0.2, -32.37, 5.0],
            y: [2.53, 5.24],
            beam: 0.35,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[[-39.6, 0.5], [-37.29, 0.5], [-34.98, 0.5], [-32.67, 0.5]],
            rails: &[
                &[[-39.4, 0.5], [-37.49, 0.5]],
                &[[-37.09, 0.5], [-35.18, 0.5]],
                &[[-39.6, 0.7], [-39.6, 4.9]],
                &[[-32.67, 0.7], [-32.67, 4.9]],
            ],
            steps: &[([-33.83, 0.2], On::Front(0.0), 1.6, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-50.1, 0.2, -42.61, 5.0],
            y: [3.17, 5.88],
            beam: 0.35,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[[-49.8, 0.5], [-47.5, 0.5], [-45.21, 0.5], [-42.91, 0.5]],
            rails: &[
                &[[-49.6, 0.5], [-47.7, 0.5]],
                &[[-47.3, 0.5], [-45.41, 0.5]],
                &[[-49.8, 0.7], [-49.8, 4.9]],
                &[[-42.91, 0.7], [-42.91, 4.9]],
            ],
            steps: &[([-44.06, 0.2], On::Front(0.0), 1.6, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.6, -1.5], [4.6, -6.9]], 1.4)],
        shrubs: &[
            ([1.6, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([3.2, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-8.39, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-6.79, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-18.6, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-17.0, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-28.8, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-27.2, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-38.7, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-37.1, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-48.9, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([-47.3, -1.4], 0.7, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-531.5, 113.0, 2.5, 11.5],
            [-553.0, 111.0, 2.5, 8.7],
            [-564.0, 111.0, 2.5, 7.5],
            [-544.0, 111.5, 2.5, 5.5],
        ],
        lot: &[[-519.0, 108.7], [-586.1, 108.5], [-582.9, 136.0], [-519.4, 136.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

//! 1193 Forsyth St: a one-story business with a drive-through and an old house with a steep roof and a south porch.
//!
//! Sources are in `notes/forsyth-1193.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0300"],
    address: "1193 Forsyth St",
    evidence: &[
        Evidence {
            what: "Footprints, main roof planes, walk and tree canopy",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Hipped roofs, north cross gable, round vent, dormers, south porch, east walk, lane, parking, hatching, bin and planting",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Facade materials and openings, floor levels, columns, roof junctions, parking intervals and planting sizes",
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
    also: &[Vec2::new(-768.3, 731.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-798.0, 746.5));

pub static HOME: Home = Home {
    at: [-802.07, 761.44, -14.8],
    floor: 33.81,
    coat: Coat {
        wall: C(0xc2b9a9),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x545b58),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.18, 1.17, 14.3, 23.07], 3.49, 0.35, Crown::Hip(6.11)),
        Part::new([4.08, 23.07, 11.33, 27.7], 3.32, 0.35, Crown::Deep(5.18)).on(2.90),
        Part::new([34.5, 14.23, 44.25, 28.86], 3.95, 0.35, Crown::Hip(8.69)),
        Part::new([37.22, 14.18, 41.53, 18.85], 4.22, 0.16, Crown::Deep(6.98)).on(3.95),
    ],
    lumps: &[
        // The rear gable spans the lane. The 2019–20 lidar has ground returns under the roof.
        ([4.20, 27.30, 4.48, 27.58], -1.2, 2.90, C(0xd8d2c5)),
        ([10.93, 27.30, 11.21, 27.58], -1.2, 2.90, C(0xd8d2c5)),
        ([7.56, 11.55, 8.14, 12.11], 6.06, 7.24, C(0xf0eee8)),
        ([28.55, 25.59, 30.09, 26.64], -2.1, 0.32, C(0x435640)),
        ([28.47, 25.51, 30.17, 26.72], 0.32, 0.44, C(0x343c35)),
    ],
    walls: &[
        (On::Front(14.18), &[sash(&[38.76, 39.99], 0.41, [4.46, 5.72])]),
        (On::Front(1.17), &[sash(&[2.82, 6.1, 9.38, 12.66], 0.46, [0.65, 2.75])]),
        (On::Back(23.07), &[sash(&[2.58, 12.84], 0.46, [0.65, 2.75])]),
        (
            On::Left(1.18),
            &[sash(&[2.73, 5.86, 12.12, 15.25, 18.38, 21.51], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(14.3),
            &[sash(&[2.73, 5.86, 12.12, 15.25, 18.38, 21.51], 0.46, [0.65, 2.75])],
        ),
        (On::Back(23.07), &[sash(&[7.70], 1.20, [0.55, 2.25])]),
        (On::Front(14.23), &[sash(&[36.12, 42.62], 0.46, [-0.12, 1.42])]),
        (
            On::Back(28.86),
            &[
                hole(Kind::Glazed, &[39.38], 0.45, [0.0, 2.1]),
                sash(&[36.12, 42.62], 0.46, [-0.12, 1.42]),
            ],
        ),
        (
            On::Left(34.5),
            &[
                sash(&[15.69, 18.62, 21.55, 24.47, 27.4], 0.46, [-0.12, 1.42]),
                sash(&[18.62, 21.55, 24.47], 0.41, [2.25, 3.63]),
            ],
        ),
        (
            On::Right(44.25),
            &[
                sash(&[15.69, 18.62, 21.55, 24.47, 27.4], 0.46, [-0.12, 1.42]),
                sash(&[18.62, 21.55, 24.47], 0.41, [2.25, 3.63]),
            ],
        ),
        (On::Front(14.23), &[hole(Kind::Door, &[39.5], 0.48, [-0.8, 1.35])]),
        (On::Right(14.3), &[hole(Kind::Glazed, &[9.0], 0.51, [0.0, 2.3])]),
    ],
    porches: &[
        Porch {
            deck: [38.58, 28.86, 40.17, 29.96],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([39.38, 29.96], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [36.56, 12.55, 42.51, 14.23],
            y: [-0.86, 1.54],
            beam: 0.24,
            over: 0.18,
            roof: Crown::Shed(On::Back(0.0), 2.46),
            post: Post::Square(0.09),
            posts: &[[36.8, 12.86], [42.25, 12.86]],
            steps: &[([39.5, 12.55], On::Front(0.0), 1.45, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.3, 4.8, 16.3, 18.2],
            y: [-0.06, 2.92],
            beam: 0.2,
            over: 0.13,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.11),
            posts: &[[16.0, 5.2], [16.0, 11.5], [16.0, 17.8]],
            steps: &[([16.3, 9.0], On::Right(0.0), 1.65, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[[1.18, 23.07], [14.3, 23.07], [14.3, 27.8], [1.18, 27.8]],
            ),
            (Mat::Asphalt, &[[-6.0, -8.0], [30.0, -8.0], [30.0, 1.17], [-6.0, 1.17]]),
            (Mat::Asphalt, &[[-6.0, 1.17], [1.18, 1.17], [1.18, 27.8], [-6.0, 27.8]]),
            (Mat::Asphalt, &[[14.3, 1.17], [30.0, 1.17], [30.0, 27.8], [14.3, 27.8]]),
            (
                Mat::Asphalt,
                &[[-1.0, -15.65], [23.0, -15.65], [23.0, -8.0], [-1.0, -8.0]],
            ),
            (Mat::Asphalt, &[[32.65, 1.5], [44.0, 1.5], [44.0, 10.4], [32.65, 10.4]]),
            (Mat::Asphalt, &[[-11.0, 0.0], [-6.0, 0.0], [-6.0, 5.4], [-11.0, 5.4]]),
        ],
        paths: &[
            (Mat::WhitePaint, &[[1.0, -15.5], [1.0, -10.4]], 0.1),
            (Mat::WhitePaint, &[[3.78, -15.5], [3.78, -10.4]], 0.1),
            (Mat::WhitePaint, &[[6.56, -15.5], [6.56, -10.4]], 0.1),
            (Mat::WhitePaint, &[[9.34, -15.5], [9.34, -10.4]], 0.1),
            (Mat::WhitePaint, &[[12.12, -15.5], [12.12, -10.4]], 0.1),
            (Mat::WhitePaint, &[[14.9, -15.5], [14.9, -10.4]], 0.1),
            (Mat::WhitePaint, &[[17.68, -15.5], [17.68, -10.4]], 0.1),
            (Mat::WhitePaint, &[[20.46, -15.5], [20.46, -10.4]], 0.1),
            (Mat::WhitePaint, &[[18.5, 1.45], [23.65, 1.45]], 0.1),
            (Mat::WhitePaint, &[[18.5, 9.58], [23.65, 9.58]], 0.1),
            (Mat::WhitePaint, &[[18.5, 12.29], [23.65, 12.29]], 0.1),
            (Mat::WhitePaint, &[[18.5, 15.0], [23.65, 15.0]], 0.1),
            (Mat::WhitePaint, &[[18.5, 17.71], [23.65, 17.71]], 0.1),
            (Mat::WhitePaint, &[[18.5, 20.42], [23.65, 20.42]], 0.1),
            (Mat::WhitePaint, &[[18.5, 23.13], [23.65, 23.13]], 0.1),
            (Mat::WhitePaint, &[[34.35, 3.0], [34.35, 8.4]], 0.1),
            (Mat::WhitePaint, &[[36.97, 3.0], [36.97, 8.4]], 0.1),
            (Mat::WhitePaint, &[[39.59, 3.0], [39.59, 8.4]], 0.1),
            (Mat::WhitePaint, &[[42.21, 3.0], [42.21, 8.4]], 0.1),
            (Mat::WhitePaint, &[[17.38, 6.2], [17.34, 3.11]], 0.16),
            (Mat::WhitePaint, &[[18.01, 6.03], [17.97, 2.94]], 0.16),
            (Mat::WhitePaint, &[[18.64, 5.87], [18.6, 2.78]], 0.16),
            (Mat::WhitePaint, &[[19.27, 5.7], [19.22, 2.61]], 0.16),
            (Mat::WhitePaint, &[[19.89, 5.54], [19.85, 2.44]], 0.16),
            (Mat::WhitePaint, &[[20.52, 5.37], [20.48, 2.28]], 0.16),
            (Mat::WhitePaint, &[[21.15, 5.2], [21.11, 2.11]], 0.16),
            (Mat::WhitePaint, &[[-6.1, 4.65], [-6.01, 2.05]], 0.16),
            (Mat::WhitePaint, &[[-5.47, 4.49], [-5.38, 1.88]], 0.16),
            (Mat::WhitePaint, &[[-4.84, 4.32], [-4.75, 1.71]], 0.16),
            (Mat::WhitePaint, &[[-4.21, 4.16], [-4.12, 1.55]], 0.16),
            (Mat::WhitePaint, &[[-3.58, 3.99], [-3.5, 1.38]], 0.16),
            (Mat::BlueCloth, &[[21.05, 6.57], [21.87, 6.57]], 0.82),
            (Mat::Concrete, &[[-11.0, 27.0], [-11.0, -15.0]], 1.43),
        ],
        shrubs: &[
            ([31.08, 7.75], 0.83, 1.16, Mat::DarkLeaf),
            ([31.1, 5.45], 0.83, 1.16, Mat::DarkLeaf),
            ([31.12, 3.15], 0.83, 1.16, Mat::DarkLeaf),
            ([31.14, 0.85], 0.83, 1.16, Mat::DarkLeaf),
            ([31.16, -1.45], 0.83, 1.16, Mat::DarkLeaf),
            ([31.18, -3.75], 0.83, 1.16, Mat::DarkLeaf),
            ([31.2, -6.05], 0.83, 1.16, Mat::DarkLeaf),
            ([31.22, -8.35], 0.83, 1.16, Mat::DarkLeaf),
            ([31.24, -10.65], 0.83, 1.16, Mat::DarkLeaf),
            ([31.26, -12.95], 0.83, 1.16, Mat::DarkLeaf),
        ],
        trees: &[
            [-779.0, 726.5, 3.0, 10.8],
            [-816.9, 735.0, 2.0, 11.5],
            [-788.0, 728.0, 5.0, 9.0],
            [-791.5, 728.5, 3.0, 8.1],
            [-815.5, 749.0, 2.5, 5.0],
            [-777.5, 771.2, 2.5, 5.0],
            [-810.0, 733.0, 2.0, 6.2],
        ],
        lot: &[[-766.3, 720.6], [-822.2, 735.5], [-809.0, 784.2], [-754.4, 765.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

#[test]
fn the_drive_is_open_under_the_canopy() {
    use crate::city::world::walking::reach_indoors;
    let site = HOME.site();
    let start = site.at(2.5, 25.25);
    let middle = site.at(7.75, 25.25);
    let route = reach_indoors(start, middle, 8.0);
    for p in [middle, site.at(13.0, 25.25)] {
        assert!(route.stood(p, crate::map::ground(p)), "blocked at {p}");
    }
}

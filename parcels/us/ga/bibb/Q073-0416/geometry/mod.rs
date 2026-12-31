//! 753 College Street: St. Paul's Episcopal Church of 1895, of red brick in the Gothic way, with a rose window to the street and a tower with a tall spire at the corner of Forsyth Street.
//!
//! Sources are in `notes/college-street-753.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

mod gothic;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0416"],
    address: "753 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves and ridges, the tower with the point of its spire, trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Gable with its white timbers, rose window, small windows, tower with its door, slits, open arches, bands of stone and spire, railing, lamps with globes",
            known: Known::Seen,
            from: "Photos in the packets of Macon-Bibb County's planning commission of 2024 and 2025",
        },
        Evidence {
            what: "Vents in the roof, red ridge, walks of brick, hedges, bed with its wall, air conditioner",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The area behind the railing lies about three metres deep in the lidar. Here it is level",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and the south porch from the ground, also their windows and doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static MODEL: std::sync::LazyLock<crate::city::world::kit::Model> = std::sync::LazyLock::new(|| HOME.model());
static DETAIL: Detail = Detail {
    at: Vec2::new(-856.5, 829.0),
    open_ground: false,

    cellars: || HOME.cellars(),
    doors: || HOME.doors(),

    tops: || HOME.tops(),

    contents: |s| {
        HOME.draw(s, &MODEL);
        gothic::draw(s);
    },
    ground: |s, tile| HOME.ground(s, tile),
};

pub static HOME: Home = Home {
    at: [-844.96, 837.83, -101.5],
    floor: 34.17,
    coat: Coat {
        wall: C(0x9d4a38),
        boards: None,
        base: C(0x8c4334),
        trim: C(0xeceae3),
        shutter: C(0x2a302e),
        roof: C(0x5f646a),
        door: C(0x8a5a34),
    },
    parts: &[
        Part::new([2.2, 1.9, 14.0, 18.6], 5.0, 0.45, Crown::Deep(12.7)),
        Part::new([14.0, 6.4, 15.9, 11.7], 3.6, 0.25, Crown::Shed(On::Left(0.0), 5.1)),
        Part::new([11.5, 11.7, 19.0, 18.6], 3.6, 0.3, Crown::Wide(8.0)),
        Part::new([0.2, 2.2, 2.2, 6.4], 3.2, 0.25, Crown::Wide(4.8)),
        Part::new([4.9, 18.6, 11.5, 25.4], 4.9, 0.35, Crown::Hip(9.3)),
        Part::new([11.5, 18.6, 16.3, 24.2], 2.6, 0.3, Crown::Shed(On::Left(0.0), 5.0)),
        Part::new([1.0, 19.4, 4.9, 23.4], 4.4, 0.25, Crown::Shed(On::Right(0.0), 5.9)),
        Part::new([11.6, 2.9, 14.3, 4.7], 8.2, 0.1, Crown::Flat(0.0))
            .on(4.5)
            .ink(C(0x6b7075)),
        Part::new([14.3, 1.9, 18.9, 6.5], 14.0, 0.12, Crown::Flat(0.0)),
    ],
    turrets: &[Turret {
        middle: [18.9, 15.15],
        r: 3.7,
        sides: 8,
        from: None,
        eaves: 3.6,
        peak: 8.0,
        windows: &[(1, [1.0, 2.6]), (2, [1.0, 2.6]), (3, [1.0, 2.6])],
    }],
    lumps: &[
        ([1.6, 1.3, 2.6, 2.2], -1.6, 5.6, C(0x9d4a38)),
        ([1.5, 1.2, 2.7, 2.3], 5.6, 5.8, C(0xdad6cb)),
        ([14.2, 1.4, 15.0, 1.9], -1.4, 6.2, C(0x9d4a38)),
        ([14.14, 1.32, 15.06, 1.9], 3.0, 3.25, C(0xdad6cb)),
        ([14.14, 1.32, 15.06, 1.9], 3.55, 3.8, C(0xdad6cb)),
        ([14.14, 1.32, 15.06, 1.9], 4.1, 4.35, C(0xdad6cb)),
        ([14.14, 1.32, 15.06, 1.9], 5.5, 5.75, C(0xdad6cb)),
        ([14.14, 1.32, 15.06, 1.9], 6.2, 6.45, C(0xdad6cb)),
        ([18.2, 1.4, 19.0, 1.9], -1.4, 6.2, C(0x9d4a38)),
        ([18.14, 1.32, 19.06, 1.9], 3.0, 3.25, C(0xdad6cb)),
        ([18.14, 1.32, 19.06, 1.9], 3.55, 3.8, C(0xdad6cb)),
        ([18.14, 1.32, 19.06, 1.9], 4.1, 4.35, C(0xdad6cb)),
        ([18.14, 1.32, 19.06, 1.9], 5.5, 5.75, C(0xdad6cb)),
        ([18.14, 1.32, 19.06, 1.9], 6.2, 6.45, C(0xdad6cb)),
        ([18.9, 2.0, 19.4, 2.8], -1.6, 6.2, C(0x9d4a38)),
        ([18.9, 1.94, 19.48, 2.86], 3.0, 3.25, C(0xdad6cb)),
        ([18.9, 1.94, 19.48, 2.86], 4.1, 4.35, C(0xdad6cb)),
        ([18.9, 1.94, 19.48, 2.86], 6.2, 6.45, C(0xdad6cb)),
        ([18.9, 5.6, 19.4, 6.4], -1.6, 6.2, C(0x9d4a38)),
        ([18.9, 5.54, 19.48, 6.46], 3.0, 3.25, C(0xdad6cb)),
        ([18.9, 5.54, 19.48, 6.46], 4.1, 4.35, C(0xdad6cb)),
        ([18.9, 5.54, 19.48, 6.46], 6.2, 6.45, C(0xdad6cb)),
        ([14.9, -1.9, 15.5, -1.3], -1.2, 0.1, C(0xdad6cb)),
        ([18.7, -1.9, 19.3, -1.3], -1.2, 0.1, C(0xdad6cb)),
        ([1.7, 6.3, 2.2, 6.9], -4.3, 3.6, C(0x9d4a38)),
        ([1.65, 6.25, 2.2, 6.95], 3.6, 3.8, C(0xdad6cb)),
        ([1.7, 9.3, 2.2, 9.9], -4.3, 3.6, C(0x9d4a38)),
        ([1.65, 9.25, 2.2, 9.95], 3.6, 3.8, C(0xdad6cb)),
        ([1.7, 12.3, 2.2, 12.9], -4.3, 3.6, C(0x9d4a38)),
        ([1.65, 12.25, 2.2, 12.95], 3.6, 3.8, C(0xdad6cb)),
        ([1.7, 15.3, 2.2, 15.9], -4.3, 3.6, C(0x9d4a38)),
        ([1.65, 15.25, 2.2, 15.95], 3.6, 3.8, C(0xdad6cb)),
    ],
    walls: &[
        (On::Front(1.9), &[hole(Kind::Door, &[16.6], 0.72, [0.0, 2.5])]),
        (
            On::Right(15.9),
            &[hole(Kind::Fixed([1, 2]), &[7.6, 9.0, 10.4], 0.4, [1.0, 2.7])],
        ),
        (On::Front(11.7), &[hole(Kind::Fixed([1, 2]), &[17.6], 0.5, [1.0, 2.7])]),
        (On::Back(18.6), &[hole(Kind::Fixed([1, 2]), &[17.6], 0.5, [1.0, 2.7])]),
        (
            On::Right(16.3),
            &[hole(Kind::Fixed([1, 2]), &[20.4, 22.6], 0.42, [0.6, 2.0])],
        ),
        (On::Back(24.2), &[hole(Kind::Glazed, &[12.5], 0.46, [0.0, 2.1])]),
        (On::Back(23.4), &[hole(Kind::Fixed([1, 2]), &[2.9], 0.42, [1.0, 2.7])]),
        (On::Front(2.2), &[hole(Kind::Door, &[1.0], 0.5, [0.0, 2.2])]),
    ],
    porches: &[
        Porch {
            deck: [15.3, 0.9, 17.9, 1.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([16.6, 0.9], On::Front(0.0), 2.4, Mat::Stone)],
            rails: &[&[[15.35, 1.35], [15.35, 0.9]], &[[17.85, 1.35], [17.85, 0.9]]],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.3, 1.2, 1.5, 2.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([0.9, 1.2], On::Front(0.0), 1.2, Mat::RedBrick)],
            floor: Mat::RedBrick,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.7, 24.2, 13.3, 25.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.5, 25.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[
            (Mat::RedPaver, &[[15.0, 1.3], [15.0, -10.6], [18.9, -9.2], [18.9, 1.3]]),
            (Mat::RedPaver, &[[-5.0, 2.0], [0.2, 2.0], [0.2, 4.7], [-5.0, 4.7]]),
        ],
        beds: &[
            &[[2.7, 0.0], [11.4, 0.0], [11.4, 1.9], [2.7, 1.9]],
            &[[-4.5, 12.0], [-1.9, 12.0], [-1.9, 14.5], [-4.5, 14.5]],
        ],
        paths: &[
            (Mat::RedPaver, &[[-0.6, -0.9], [14.9, -0.9]], 1.0),
            (Mat::RedPaver, &[[19.0, -0.9], [23.4, -0.9]], 1.0),
            (Mat::RedPaver, &[[0.9, 0.6], [0.9, -1.3]], 1.2),
        ],
        fences: &[(
            &[[2.75, 0.9], [2.75, -0.1], [11.4, -0.1], [11.4, 1.7]],
            0.95,
            Fence::Iron,
        )],
        walls: &[(
            &[[-4.6, 11.9], [-1.8, 11.9], [-1.8, 14.6], [-4.6, 14.6], [-4.6, 11.9]],
            0.25,
            0.4,
            Mat::RedBrick,
        )],
        hedges: &[
            (&[[1.6, -2.3], [7.9, -5.2]], 0.8, 0.8),
            (&[[9.3, -5.8], [14.6, -8.4]], 0.8, 0.8),
        ],
        shrubs: &[
            ([13.2, 0.7], 1.0, 1.7, Mat::DarkLeaf),
            ([21.3, -3.7], 1.3, 1.4, Mat::DarkLeaf),
            ([21.3, -6.4], 1.3, 1.4, Mat::DarkLeaf),
        ],
        coolers: &[[14.6, 26.3]],
        trees: &[
            // Trunk north of the concrete stair (county aerials 2025–26, estimated
            // within 1 m). The lidar crown peak is over the first tread.
            [-900.0, 873.4, 7.0, 26.5],
            [-899.5, 881.5, 6.0, 23.8],
            [-915.5, 892.5, 7.0, 23.4],
            [-926.5, 886.5, 7.0, 22.8],
            [-881.5, 839.5, 6.5, 22.1],
            [-878.5, 867.0, 7.0, 20.9],
            [-871.0, 874.0, 6.5, 20.0],
            [-904.5, 890.0, 3.0, 21.5],
            [-971.0, 952.5, 7.0, 19.0],
            [-880.5, 855.5, 6.0, 18.5],
            [-883.0, 824.0, 3.5, 11.6],
            [-882.0, 830.5, 3.0, 10.7],
            [-891.5, 933.0, 4.5, 12.1],
            [-897.5, 937.0, 3.0, 8.2],
            [-855.5, 842.8, 2.2, 7.5],
            [-860.5, 845.2, 1.8, 6.9],
        ],
        lot: &[
            [-833.9, 813.2],
            [-889.6, 824.5],
            [-883.9, 852.4],
            [-903.0, 856.5],
            [-901.7, 862.2],
            [-930.7, 868.5],
            [-926.0, 885.9],
            [-966.7, 916.2],
            [-984.9, 950.9],
            [-971.2, 958.0],
            [-954.4, 926.5],
            [-938.5, 935.1],
            [-898.5, 955.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

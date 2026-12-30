//! Memorial Park at the center on Long Street: the pool, a ball field, two courts for basketball and a play ground.
//!
//! Places are on the map, read from the county's aerial photo of early 2025. See `world::park`. The notes are in `notes/county-parks.md` in the
//! research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{parcel::*, park::*},
    },
    park_detail,
};

pub static PARCEL: Parcel = Parcel {
    address: "Memorial Park, 963 Long Street",
    evidence: &[
        Evidence {
            what: "Courts, walks, play grounds, fences and what stands in them: places and sizes",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "The ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Colours, and what kind of thing each is",
            known: Known::Seen,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Heights, and the make of the play sets, tables, benches and fences",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

pub static PARK: Park = Park {
    name: "Memorial Park",
    areas: &[
        Area(
            Mat::Buff,
            3,
            &[
                [-59.4, 3149.1],
                [-66.0, 3142.9],
                [-68.9, 3139.5],
                [-70.7, 3135.4],
                [-71.4, 3131.1],
                [-70.9, 3126.7],
                [-69.3, 3122.5],
                [-66.7, 3118.9],
                [-63.2, 3116.2],
                [-59.2, 3114.4],
                [-54.8, 3113.8],
                [-50.4, 3114.3],
                [-46.3, 3116.0],
                [-42.7, 3118.7],
                [-40.0, 3122.2],
                [-38.4, 3126.3],
                [-37.8, 3130.7],
                [-38.4, 3135.1],
                [-40.2, 3139.2],
                [-42.9, 3142.7],
                [-46.5, 3145.3],
                [-50.6, 3146.9],
            ],
        ),
        Area(
            Mat::Asphalt,
            3,
            &[[-93.0, 3040.6], [-61.8, 3022.6], [-52.9, 3034.6], [-84.6, 3054.3]],
        ),
        Area(
            Mat::Asphalt,
            3,
            &[[-15.0, 2987.8], [-2.3, 2983.0], [18.6, 3005.3], [0.1, 3015.4]],
        ),
        Area(
            Mat::Mulch,
            3,
            &[[-33.0, 3016.6], [-25.6, 3011.8], [-10.7, 3033.4], [-18.1, 3038.9]],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [6.1, 3074.4],
                [18.6, 3063.4],
                [25.3, 3063.4],
                [36.8, 3080.7],
                [36.8, 3087.4],
                [23.4, 3098.0],
                [18.6, 3094.6],
            ],
        ),
        Area(
            Mat::Asphalt,
            2,
            &[[-35.4, 3141.4], [18.6, 3110.2], [23.9, 3117.4], [-31.8, 3151.0]],
        ),
    ],
    nets: &[
        Net(
            1.5,
            Mat::Charcoal,
            &[
                [-42.6, 3142.6],
                [-15.0, 3126.3],
                [14.3, 3107.8],
                [-0.6, 3082.6],
                [-22.2, 3059.8],
                [-41.4, 3055.7],
                [-63.0, 3054.3],
                [-84.6, 3056.7],
                [-105.0, 3061.0],
                [-115.8, 3081.4],
                [-103.8, 3101.8],
                [-77.4, 3139.7],
            ],
        ),
        Net(5.0, Mat::Charcoal, &[[-66.6, 3151.7], [-60.1, 3154.6], [-51.5, 3150.3]]),
        Net(
            2.4,
            Mat::Charcoal,
            &[[5.2, 3074.9], [18.6, 3096.0], [23.4, 3098.9], [38.3, 3087.9]],
        ),
    ],
    set: &[
        Fix(Set::Bases(18.3, 60.0), [-59.4, 3148.6, -79.0]),
        Fix(Set::Dugout(8.0, 2.4, C(0x8a6248)), [-70.4, 3149.1, 59.5]),
        Fix(Set::Dugout(8.0, 2.4, C(0x8a6248)), [-52.9, 3154.1, 148.0]),
        Fix(Set::Seats(6.0, 4), [-75.0, 3137.3, 240.0]),
        Fix(Set::Seats(6.0, 4), [-43.3, 3146.4, 328.0]),
        Fix(Set::Seats(5.0, 5), [-28.0, 3055.7, 50.0]),
        Fix(Set::Seats(5.0, 5), [-23.6, 3053.1, 50.0]),
        Fix(Set::Basket(24.0, 12.6), [-73.1, 3038.2, -30.0]),
        Fix(Set::Hoop, [-89.4, 3047.6, -30.0]),
        Fix(Set::Hoop, [-57.0, 3028.8, 150.0]),
        Fix(Set::Basket(24.0, 13.0), [1.3, 2999.1, 47.0]),
        Fix(Set::Tower(C(0x8a7a50), C(0xc8b27a), C(0xb99a5c)), [-19.8, 3029.3, 60.0]),
        Fix(Set::Lamp(18.0, 6), [-91.8, 3107.8, 20.0]),
        Fix(Set::Lamp(18.0, 6), [-99.5, 3058.1, 60.0]),
        Fix(Set::Lamp(18.0, 6), [-58.2, 3045.6, 90.0]),
        Fix(Set::Lamp(18.0, 6), [-4.0, 3079.2, 150.0]),
        Fix(Set::Lamp(18.0, 6), [-17.9, 3126.3, 200.0]),
        Fix(Set::Lamp(18.0, 6), [-70.7, 3022.6, 90.0]),
        Fix(Set::Lamp(18.0, 6), [-90.1, 3050.4, 0.0]),
    ],
    pools: &[&[[9.2, 3074.0], [21.5, 3065.6], [34.0, 3085.0], [22.2, 3092.7]]],
    walk: ([-34.2, 3049.0], [-39.0, 3073.0], 96.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-55.8, 3097.0), true);

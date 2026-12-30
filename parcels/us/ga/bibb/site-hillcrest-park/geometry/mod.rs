//! Hillcrest Park on Hillcrest Avenue: a green shelter, courts for basketball, a play ground, and what is left of a ball field.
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
    address: "Hillcrest Park, 2880 Hillcrest Avenue",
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
    name: "Hillcrest Park",
    areas: &[
        Area(
            Mat::Dirt,
            3,
            &[
                [-3288.2, 2086.5],
                [-3289.2, 2091.8],
                [-3292.2, 2096.2],
                [-3296.7, 2099.2],
                [-3302.0, 2100.3],
                [-3307.3, 2099.2],
                [-3311.8, 2096.2],
                [-3314.8, 2091.8],
                [-3315.8, 2086.5],
                [-3314.8, 2081.2],
                [-3311.8, 2076.7],
                [-3307.3, 2073.7],
                [-3302.0, 2072.7],
                [-3296.7, 2073.7],
                [-3292.2, 2076.7],
                [-3289.2, 2081.2],
            ],
        ),
        Area(
            Mat::Dirt,
            2,
            &[
                [-3374.8, 2051.9],
                [-3352.4, 2039.8],
                [-3324.4, 2028.6],
                [-3316.9, 2028.6],
                [-3303.9, 2045.4],
                [-3302.0, 2054.7],
                [-3309.5, 2059.4],
                [-3320.7, 2052.9],
                [-3331.9, 2045.4],
                [-3348.7, 2044.5],
            ],
        ),
        Area(
            Mat::Asphalt,
            3,
            &[
                [-3272.5, 2104.8],
                [-3258.7, 2097.7],
                [-3242.6, 2121.9],
                [-3255.7, 2129.0],
            ],
        ),
        Area(
            Mat::Asphalt,
            3,
            &[
                [-3256.8, 2093.9],
                [-3245.1, 2088.3],
                [-3228.3, 2109.2],
                [-3237.6, 2116.3],
            ],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [-3301.1, 2135.0],
                [-3293.6, 2127.9],
                [-3285.2, 2133.1],
                [-3292.7, 2142.8],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [-3315.4, 2121.6],
                [-3310.4, 2119.7],
                [-3307.2, 2123.4],
                [-3312.3, 2126.0],
            ],
        ),
    ],
    walks: &[
        Walk(
            Mat::Concrete,
            2.0,
            &[
                [-3370.1, 2048.2],
                [-3354.3, 2067.8],
                [-3333.7, 2096.7],
                [-3316.9, 2116.3],
                [-3312.3, 2122.9],
            ],
        ),
        Walk(
            Mat::Concrete,
            1.7,
            &[[-3264.7, 2085.5], [-3253.5, 2103.3], [-3238.5, 2125.7]],
        ),
        Walk(
            Mat::Concrete,
            1.4,
            &[
                [-3273.6, 2095.8],
                [-3279.2, 2099.9],
                [-3278.1, 2105.1],
                [-3272.1, 2114.5],
                [-3264.7, 2125.7],
            ],
        ),
    ],
    nets: &[
        Net(3.0, Mat::Charcoal, &[[-3266.5, 2124.2], [-3274.0, 2107.4]]),
        Net(3.0, Mat::Charcoal, &[[-3255.3, 2095.8], [-3237.6, 2121.2]]),
    ],
    set: &[
        Fix(Set::Basket(26.0, 14.6), [-3257.6, 2113.5, 61.0]),
        Fix(Set::Hoop, [-3265.6, 2101.8, 61.0]),
        Fix(Set::Hoop, [-3249.5, 2125.7, 241.0]),
        Fix(Set::Basket(24.0, 13.0), [-3242.1, 2102.0, 51.0]),
        Fix(Set::Shelter(8.6, 8.6, 2.6, 4.6, C(0x2f5a48)), [-3269.3, 2091.1, 30.0]),
        Fix(Set::Table, [-3271.2, 2090.2, 30.0]),
        Fix(Set::Table, [-3267.1, 2092.4, 30.0]),
        Fix(
            Set::Tower(C(0xd8b02c), C(0x2f7a78), C(0xc83a30)),
            [-3294.5, 2134.6, -25.0],
        ),
        Fix(Set::Table, [-3311.3, 2123.1, 30.0]),
        Fix(Set::Seats(10.0, 3), [-3321.0, 2107.4, 190.0]),
        Fix(Set::Bench, [-3355.8, 2065.2, 232.0]),
        Fix(Set::Bench, [-3348.7, 2074.9, 235.0]),
        Fix(Set::Bench, [-3341.6, 2085.0, 235.0]),
        Fix(Set::Bench, [-3334.9, 2095.1, 235.0]),
        Fix(Set::Lamp(16.0, 6), [-3327.0, 2085.0, 0.0]),
        Fix(Set::Lamp(16.0, 6), [-3318.8, 2098.6, -30.0]),
        Fix(Set::Lamp(16.0, 6), [-3313.2, 2021.5, 90.0]),
        Fix(Set::Lamp(16.0, 6), [-3302.0, 2101.8, -90.0]),
        Fix(Set::Lamp(16.0, 6), [-3278.1, 2085.0, 200.0]),
    ],
    walk: ([-3285.2, 2114.5], [-3296.4, 2101.4], 86.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-3269.3, 2091.1), false);

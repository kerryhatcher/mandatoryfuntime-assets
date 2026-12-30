//! Frank Johnson Park at the corner of Mercer University Drive: the pool of the center, a ball field, courts for tennis and basketball, and a play ground.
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
    address: "Frank Johnson Park, 2227 Mercer University Drive",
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
    name: "Frank Johnson Park",
    areas: &[
        Area(
            Mat::Buff,
            3,
            &[
                [-2047.1, 2875.2],
                [-2054.3, 2873.0],
                [-2058.2, 2871.2],
                [-2061.5, 2868.4],
                [-2063.9, 2864.9],
                [-2065.3, 2860.8],
                [-2065.6, 2856.5],
                [-2064.7, 2852.3],
                [-2062.7, 2848.4],
                [-2059.8, 2845.3],
                [-2056.1, 2843.0],
                [-2051.9, 2841.8],
                [-2047.6, 2841.8],
                [-2043.5, 2842.9],
                [-2039.8, 2845.1],
                [-2036.7, 2848.2],
                [-2034.7, 2852.0],
                [-2033.7, 2856.2],
                [-2033.9, 2860.5],
                [-2035.2, 2864.6],
                [-2037.6, 2868.2],
                [-2040.8, 2871.0],
            ],
        ),
        Area(
            Mat::Asphalt,
            3,
            &[
                [-2138.8, 2857.7],
                [-2111.1, 2839.5],
                [-2097.2, 2859.8],
                [-2126.0, 2876.9],
            ],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [-2016.8, 2873.7],
                [-1998.0, 2877.9],
                [-1996.9, 2890.3],
                [-2020.0, 2884.3],
            ],
        ),
        Area(
            Mat::Sage,
            2,
            &[
                [-2075.9, 2906.7],
                [-2053.5, 2889.7],
                [-2032.1, 2917.4],
                [-2057.7, 2937.7],
            ],
        ),
        Area(
            Mat::BlueCloth,
            3,
            &[
                [-2072.7, 2912.1],
                [-2064.1, 2905.5],
                [-2050.5, 2923.8],
                [-2059.2, 2930.6],
            ],
        ),
        Area(
            Mat::BlueCloth,
            3,
            &[
                [-2060.1, 2902.9],
                [-2051.8, 2896.7],
                [-2038.1, 2915.3],
                [-2046.4, 2921.7],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [-2001.8, 2949.8],
                [-1989.5, 2934.9],
                [-1969.2, 2937.0],
                [-1951.1, 2965.4],
                [-1971.3, 2976.1],
                [-1986.3, 2968.6],
            ],
        ),
    ],
    walks: &[
        Walk(
            Mat::Concrete,
            1.8,
            &[[-1986.7, 2813.9], [-1986.1, 2836.3], [-1984.8, 2863.6]],
        ),
        Walk(Mat::Concrete, 1.8, &[[-1984.8, 2874.7], [-1985.2, 2892.9]]),
        Walk(
            Mat::Concrete,
            1.8,
            &[
                [-2097.2, 2886.5],
                [-2091.9, 2882.8],
                [-2074.8, 2882.4],
                [-2057.7, 2882.8],
                [-2034.3, 2885.4],
                [-2023.6, 2888.6],
                [-2006.5, 2893.9],
                [-1993.7, 2898.2],
            ],
        ),
    ],
    nets: &[
        Net(
            1.5,
            Mat::Charcoal,
            &[
                [-2034.3, 2866.2],
                [-2010.8, 2839.5],
                [-1987.8, 2810.7],
                [-2001.2, 2799.0],
                [-2012.9, 2792.0],
                [-2030.0, 2787.3],
                [-2047.1, 2785.6],
                [-2062.0, 2786.2],
                [-2081.2, 2791.5],
                [-2098.3, 2801.1],
                [-2117.5, 2822.5],
                [-2089.7, 2843.8],
                [-2062.0, 2866.2],
            ],
        ),
        Net(
            5.0,
            Mat::Charcoal,
            &[[-2053.5, 2875.2], [-2047.1, 2878.4], [-2041.1, 2874.3]],
        ),
        Net(
            3.0,
            Mat::Charcoal,
            &[
                [-2062.0, 2934.9],
                [-2076.5, 2906.7],
                [-2053.0, 2889.2],
                [-2031.7, 2917.8],
                [-2055.6, 2937.0],
            ],
        ),
        Net(
            2.4,
            Mat::Charcoal,
            &[
                [-1969.2, 2936.2],
                [-1950.2, 2965.6],
                [-1970.9, 2977.1],
                [-1986.3, 2969.5],
                [-2002.7, 2950.3],
                [-1991.6, 2936.2],
            ],
        ),
    ],
    set: &[
        Fix(Set::Bases(18.3, 60.0), [-2047.1, 2874.7, -95.3]),
        Fix(Set::Seats(5.0, 4), [-2063.7, 2870.9, 217.0]),
        Fix(Set::Seats(5.0, 4), [-2033.0, 2868.3, 311.0]),
        Fix(Set::Basket(24.5, 14.0), [-2111.9, 2854.3, 55.6]),
        Fix(Set::Basket(24.5, 14.0), [-2125.1, 2863.6, 55.6]),
        Fix(Set::Swings(2, C(0x6a5f52)), [-2013.8, 2880.3, 75.0]),
        Fix(
            Set::Tower(C(0x8a7a50), C(0xc8b27a), C(0xb99a5c)),
            [-2004.0, 2882.8, 15.0],
        ),
        Fix(Set::Shelter(11.0, 9.0, 2.6, 4.6, C(0x4a4038)), [-1986.3, 2869.0, 0.0]),
        Fix(Set::Table, [-1988.4, 2867.9, 0.0]),
        Fix(Set::Table, [-1983.5, 2870.0, 0.0]),
        Fix(Set::Tennis, [-2061.6, 2918.0, 53.5]),
        Fix(Set::Tennis, [-2049.0, 2909.3, 53.5]),
        Fix(Set::Lamp(18.0, 6), [-2074.8, 2853.0, -60.0]),
        Fix(Set::Lamp(18.0, 6), [-2021.9, 2852.3, -120.0]),
        Fix(Set::Lamp(18.0, 6), [-2069.5, 2793.7, 70.0]),
        Fix(Set::Lamp(18.0, 6), [-2001.6, 2793.7, 120.0]),
        Fix(Set::Lamp(18.0, 6), [-2097.2, 2800.5, 40.0]),
        Fix(Set::Lamp(18.0, 6), [-2058.2, 2871.5, -85.0]),
        Fix(Set::Lamp(18.0, 6), [-2039.6, 2870.9, -100.0]),
    ],
    pools: &[&[
        [-1995.9, 2951.1],
        [-1987.3, 2946.2],
        [-1984.1, 2950.5],
        [-1972.0, 2943.0],
        [-1958.5, 2963.9],
        [-1968.6, 2969.9],
        [-1976.0, 2960.5],
        [-1987.8, 2965.4],
    ]],
    walk: ([-2023.6, 2876.9], [-2044.9, 2868.3], 84.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-1986.3, 2869.0), false);

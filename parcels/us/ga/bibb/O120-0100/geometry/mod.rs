//! The Macon-Bibb Fire Training Center, 5520 Tinker Drive: the yard with its drives and the pond, the training building of 2023 with its shed,
//! and what stood there before: the old wooden tower, a maze of pipes to crawl through, an office, and a house with a green roof.
//!
//! Places are the map's own. Sources are in `docs/research/fire-training-center.md`. Locks, cameras and alarms are left out, and so are names of people.

mod old;
mod shed;
mod tower;
mod works;

use std::sync::LazyLock;

use glam::{IVec2, Vec2};

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{firehouse::heights, home::*, kit::Model, parcel::*, park::*},
    },
    map::Patch,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["O120-0100"],
    address: "The Macon-Bibb Fire Training Center, 5520 Tinker Drive",
    evidence: &[
        Evidence {
            what: "The ground, as it was levelled for the new building",
            known: Known::Measured,
            from: "Macon-Bibb County's elevation model of one height a foot",
        },
        Evidence {
            what: "Yard, drives, car park with its lines, pond, pipes, stones, covers and paths",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Outlines and heights of the old tower's decks, the office, the house with the green roof, the pipes and the pole by the drive",
            known: Known::Measured,
            from: "Lidar survey of 2019 to 2020",
        },
        Evidence {
            what: "Heights of three lamp posts and of the covers of the drains, from their shadows and that of the old tower",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "The old tower: boards with three windows on the north side, open bays, stubs of posts, guys",
            known: Known::Seen,
            from: "The county's photo of 2021",
        },
        Evidence {
            what: "Pale walls of the office",
            known: Known::Seen,
            from: "The builder's photos of 2023",
        },
        Evidence {
            what: "Outlines, heights, roofs, openings and outside stairs of the training building, to about 0.2 m",
            known: Known::Measured,
            from: "The county aerial photo of 2025 with its shadows, a photo by the builder and stills of the county's film, solved together",
        },
        Evidence {
            what: "Colors, trims, shutters, emblem, sign and rails of the training building",
            known: Known::Seen,
            from: "The county's film and the builder's photos of 2023",
        },
        Evidence {
            what: "Burn rooms, hall with its stairs, hatch, shaft, stairs in the tower, terrace, attic and deck",
            known: Known::Seen,
            from: "The county's film of February 2023",
        },
        Evidence {
            what: "Partitions of the training building, on which floor the hatch and the second burn room are, and the steps to the deck",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Outline, ridge and posts of the shed",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Height of the shed, to half a meter, and what is in its closed bay",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The old tower's other sides",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Doors, windows and walls of the house with the green roof, of the office and of the small training house, and all that is inside",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Height of the black post with a bar across it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

/// The office at the car park. Its front looks to the south-west.
static OFFICE: Home = Home {
    at: [1922.9, 9970.2, 50.0],
    floor: 7.15,
    coat: Coat {
        wall: C(0xdcdcd6),
        base: C(0x9c9a94),
        trim: C(0xf0efea),
        shutter: C(0x4a4f54),
        roof: C(0x3b4046),
        door: C(0x4a5560),
        boards: None,
    },
    parts: &[Part::new([-5.2, -4.65, 7.75, 3.1], 2.8, 0.25, Crown::Wide(4.05))],
    walls: &[
        (
            On::Front(-4.65),
            &[
                hole(Kind::Door, &[0.6], 0.47, [0.0, 2.1]),
                hole(Kind::Sash([1, 1]), &[-3.2, 3.4, 5.9], 0.5, [0.9, 2.1]),
            ],
        ),
        (
            On::Back(3.1),
            &[hole(Kind::Sash([1, 1]), &[-1.5, 2.0, 5.5], 0.5, [0.9, 2.1])],
        ),
    ],
    ..Home::EMPTY
};

/// The house with the green roof. Its front looks to the north-east, over the paved lot.
static GREEN: Home = Home {
    at: [1831.9, 9863.0, 234.0],
    floor: 2.32,
    coat: Coat {
        wall: C(0xcfcdc2),
        base: C(0xa9a79f),
        trim: C(0xe8e7e0),
        shutter: C(0x3d5a4c),
        roof: C(0x55695c),
        door: C(0x3d5a4c),
        boards: None,
    },
    parts: &[
        Part::new([-10.8, -11.4, 8.5, 7.2], 5.1, 0.2, Crown::Deep(6.1)),
        Part::new(
            [-18.8, -11.4, -10.8, 7.2],
            2.95,
            0.2,
            Crown::Shed(On::Right(-10.8), 3.55),
        ),
        Part::new([8.5, -11.4, 15.9, 7.2], 3.05, 0.2, Crown::Shed(On::Left(8.5), 3.45)),
    ],
    walls: &[
        (
            On::Front(-11.4),
            &[
                hole(Kind::Garage, &[-6.6, -1.2, 4.2], 1.8, [0.0, 3.6]),
                hole(Kind::Door, &[-12.4], 0.47, [0.0, 2.1]),
                hole(Kind::Sash([1, 1]), &[-16.4], 0.55, [0.9, 2.1]),
            ],
        ),
        (
            On::Left(-18.8),
            &[hole(Kind::Sash([1, 1]), &[-6.5, -1.5, 3.5], 0.55, [0.9, 2.1])],
        ),
    ],
    ..Home::EMPTY
};

/// The small house for training by the shed, on a slab.
static SMALL: Home = Home {
    at: [2011.0, 9949.5, -30.5],
    floor: 1.75,
    coat: Coat {
        wall: C(0xbdb7a8),
        base: C(0x8d8a82),
        trim: C(0x9d968a),
        shutter: C(0x2a2d30),
        roof: C(0xb5ab96),
        door: C(0x2f3234),
        boards: None,
    },
    parts: &[Part::new([-3.4, -1.6, 3.0, 1.4], 2.6, 0.0, Crown::Flat(0.1))],
    walls: &[(On::Front(-1.6), &[hole(Kind::Door, &[-1.8], 0.47, [0.0, 2.1])])],
    ..Home::EMPTY
};

/// The water of the pond. `tools/station_ground.py` reads this too, and makes the ground under it level.
const POND: &[[f32; 2]] = &[
    [2013.0, 9849.0],
    [2030.0, 9848.0],
    [2060.0, 9847.6],
    [2070.0, 9846.8],
    [2080.0, 9844.0],
    [2100.0, 9840.6],
    [2112.0, 9836.5],
    [2122.0, 9836.0],
    [2132.0, 9841.0],
    [2140.0, 9846.0],
    [2144.0, 9856.0],
    [2144.0, 9872.5],
    [2140.0, 9886.0],
    [2125.0, 9900.0],
    [2110.0, 9911.0],
    [2097.5, 9916.9],
    [2078.7, 9908.7],
    [2067.5, 9902.5],
    [2060.0, 9893.7],
    [2052.5, 9882.5],
    [2041.0, 9872.5],
    [2030.0, 9868.7],
    [2020.0, 9863.7],
];

/// The drive from Tinker Drive to the car park, and the one beside the yard: from OpenStreetMap, as wide as in the photo.
const DRIVES: [&[[f32; 2]]; 2] = [
    &[
        [2206.0, 9787.5],
        [2202.9, 9789.3],
        [2169.5, 9809.0],
        [2158.0, 9816.5],
        [2151.9, 9819.2],
        [2143.6, 9821.8],
        [2119.1, 9826.9],
        [2090.7, 9832.4],
        [2070.1, 9836.1],
        [2054.4, 9836.9],
        [2037.2, 9838.2],
        [2020.7, 9841.0],
        [2001.8, 9847.4],
        [1978.0, 9857.3],
        [1968.2, 9861.4],
        [1951.0, 9864.8],
        [1914.0, 9868.4],
        [1886.2, 9873.5],
        [1876.8, 9876.2],
        [1867.6, 9880.9],
        [1838.0, 9899.9],
        [1835.8, 9903.5],
        [1835.8, 9907.4],
        [1836.9, 9911.5],
        [1839.8, 9916.5],
        [1900.5, 10000.4],
        [1905.6, 10006.0],
        [1909.9, 10008.8],
    ],
    &[
        [1978.0, 9857.3],
        [1987.7, 9881.1],
        [2001.6, 9913.8],
        [2006.0, 9925.1],
        [2012.3, 9935.3],
        [2020.4, 9947.0],
    ],
];

static PARK: Park = Park {
    name: "Fire Training Center",
    areas: &[
        Area(
            Mat::Lawn,
            1,
            &[
                [1841.0, 9909.0],
                [1860.0, 9890.0],
                [1880.0, 9878.0],
                [1916.0, 9870.0],
                [1990.0, 9858.0],
                [2015.0, 9853.0],
                [2019.0, 9864.0],
                [2041.0, 9874.0],
                [2058.0, 9894.0],
                [2070.0, 9912.0],
                [2060.0, 9935.0],
                [2015.0, 9950.0],
                [1985.0, 9965.0],
                [1978.0, 9998.0],
                [1940.0, 10010.0],
                [1915.0, 10014.0],
                [1905.0, 10005.0],
                [1848.0, 9925.0],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [1916.5, 9871.3],
                [1955.7, 9868.7],
                [1953.7, 9881.0],
                [1954.5, 9885.5],
                [1960.0, 9890.3],
                [1970.6, 9896.9],
                [1975.6, 9901.9],
                [1993.7, 9929.1],
                [2002.9, 9942.5],
                [1978.1, 9959.8],
                [1969.0, 9946.9],
                [1937.5, 9900.8],
            ],
        ),
        Area(
            Mat::Charcoal,
            6,
            &[
                [1933.92, 9895.67],
                [1953.62, 9884.17],
                [1953.78, 9884.43],
                [1934.08, 9895.93],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [1838.5, 9848.0],
                [1848.8, 9840.5],
                [1852.7, 9838.2],
                [1880.0, 9871.8],
                [1868.3, 9877.8],
                [1868.0, 9874.0],
                [1865.0, 9867.0],
                [1860.0, 9860.0],
                [1855.5, 9859.3],
                [1848.5, 9862.5],
                [1847.0, 9862.8],
            ],
        ),
        Area(
            Mat::Asphalt,
            3,
            &[
                [1908.3, 9978.8],
                [1915.4, 9973.8],
                [1940.8, 10006.7],
                [1934.2, 10010.4],
                [1925.0, 10014.0],
                [1918.3, 10014.6],
                [1910.8, 10012.5],
                [1906.0, 10008.5],
                [1911.5, 10005.5],
                [1915.4, 10004.2],
                [1901.5, 9984.3],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[[2004.2, 9950.3], [2013.8, 9944.2], [2018.0, 9949.6], [2008.6, 9955.6]],
        ),
        Area(
            Mat::Cobble,
            2,
            &[
                [1913.5, 9875.5],
                [1918.0, 9877.0],
                [1921.0, 9881.5],
                [1932.0, 9897.5],
                [1934.5, 9903.0],
                [1931.0, 9903.0],
                [1922.0, 9888.0],
                [1914.5, 9881.0],
            ],
        ),
        Area(
            Mat::Cobble,
            2,
            &[
                [1975.6, 9893.8],
                [1980.6, 9886.3],
                [1985.0, 9886.3],
                [1983.8, 9893.8],
                [1979.4, 9897.5],
            ],
        ),
        Area(
            Mat::Cobble,
            2,
            &[
                [2010.6, 9860.6],
                [2017.0, 9860.6],
                [2019.6, 9862.5],
                [2019.6, 9866.6],
                [2012.0, 9866.8],
            ],
        ),
        Area(
            Mat::Cobble,
            2,
            &[[1955.9, 9869.6], [1958.2, 9870.0], [1955.6, 9880.0], [1953.9, 9880.6]],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1902.72, 9986.88],
                [1907.05, 9983.71],
                [1907.11, 9983.79],
                [1902.78, 9986.96],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1904.41, 9989.04],
                [1908.74, 9985.87],
                [1908.79, 9985.95],
                [1904.46, 9989.12],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1906.09, 9991.2],
                [1910.42, 9988.03],
                [1910.48, 9988.11],
                [1906.15, 9991.28],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1907.78, 9993.35],
                [1912.11, 9990.18],
                [1912.16, 9990.26],
                [1907.83, 9993.43],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1909.46, 9995.51],
                [1913.79, 9992.34],
                [1913.85, 9992.42],
                [1909.52, 9995.59],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1911.15, 9997.67],
                [1915.48, 9994.5],
                [1915.53, 9994.58],
                [1911.2, 9997.75],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1912.83, 9999.83],
                [1917.16, 9996.66],
                [1917.22, 9996.74],
                [1912.89, 9999.91],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1914.52, 10002.0],
                [1918.85, 9998.82],
                [1918.9, 9998.9],
                [1914.57, 10002.1],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1916.2, 10004.1],
                [1920.53, 10001.0],
                [1920.59, 10001.0],
                [1916.26, 10004.2],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1917.89, 10006.3],
                [1922.22, 10003.1],
                [1922.27, 10003.2],
                [1917.94, 10006.4],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1911.22, 9976.96],
                [1915.55, 9973.88],
                [1915.61, 9973.96],
                [1911.28, 9977.04],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1912.88, 9979.13],
                [1917.21, 9976.05],
                [1917.26, 9976.13],
                [1912.93, 9979.21],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1914.53, 9981.29],
                [1918.86, 9978.21],
                [1918.92, 9978.29],
                [1914.59, 9981.37],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1916.19, 9983.46],
                [1920.52, 9980.38],
                [1920.58, 9980.46],
                [1916.25, 9983.54],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1917.85, 9985.63],
                [1922.18, 9982.55],
                [1922.23, 9982.63],
                [1917.9, 9985.71],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1919.5, 9987.79],
                [1923.83, 9984.71],
                [1923.89, 9984.8],
                [1919.56, 9987.88],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1921.16, 9989.96],
                [1925.49, 9986.88],
                [1925.54, 9986.96],
                [1921.21, 9990.04],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1922.81, 9992.13],
                [1927.14, 9989.05],
                [1927.2, 9989.13],
                [1922.87, 9992.21],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1924.47, 9994.3],
                [1928.8, 9991.22],
                [1928.86, 9991.3],
                [1924.53, 9994.38],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1926.13, 9996.46],
                [1930.46, 9993.38],
                [1930.51, 9993.46],
                [1926.18, 9996.54],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1927.78, 9998.63],
                [1932.11, 9995.55],
                [1932.17, 9995.63],
                [1927.84, 9998.71],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1929.44, 10000.8],
                [1933.77, 9997.72],
                [1933.82, 9997.8],
                [1929.49, 10000.9],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1931.09, 10003.0],
                [1935.42, 9999.88],
                [1935.48, 9999.96],
                [1931.15, 10003.0],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1932.75, 10005.1],
                [1937.08, 10002.0],
                [1937.14, 10002.1],
                [1932.81, 10005.2],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1934.41, 10007.3],
                [1938.74, 10004.2],
                [1938.79, 10004.3],
                [1934.46, 10007.4],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1936.06, 10009.5],
                [1940.39, 10006.4],
                [1940.45, 10006.5],
                [1936.12, 10009.5],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1848.33, 9846.54],
                [1840.73, 9851.84],
                [1840.67, 9851.76],
                [1848.27, 9846.46],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1849.53, 9848.42],
                [1841.93, 9853.72],
                [1841.87, 9853.64],
                [1849.47, 9848.34],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1850.73, 9850.31],
                [1843.13, 9855.61],
                [1843.07, 9855.53],
                [1850.67, 9850.23],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1851.93, 9852.19],
                [1844.33, 9857.49],
                [1844.27, 9857.41],
                [1851.87, 9852.11],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1853.13, 9854.07],
                [1845.53, 9859.37],
                [1845.47, 9859.29],
                [1853.07, 9853.99],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1854.33, 9855.96],
                [1846.73, 9861.26],
                [1846.67, 9861.18],
                [1854.27, 9855.88],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1855.53, 9857.84],
                [1847.93, 9863.14],
                [1847.87, 9863.06],
                [1855.47, 9857.76],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1848.34, 9846.47],
                [1855.54, 9857.77],
                [1855.46, 9857.83],
                [1848.26, 9846.53],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1846.82, 9847.53],
                [1854.02, 9858.83],
                [1853.94, 9858.89],
                [1846.74, 9847.59],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1845.3, 9848.59],
                [1852.5, 9859.89],
                [1852.42, 9859.95],
                [1845.22, 9848.65],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1843.78, 9849.65],
                [1850.98, 9860.95],
                [1850.9, 9861.01],
                [1843.7, 9849.71],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1842.26, 9850.71],
                [1849.46, 9862.01],
                [1849.38, 9862.07],
                [1842.18, 9850.77],
            ],
        ),
        Area(
            Mat::WhitePaint,
            6,
            &[
                [1840.74, 9851.77],
                [1847.94, 9863.07],
                [1847.86, 9863.13],
                [1840.66, 9851.83],
            ],
        ),
    ],
    walks: &[
        Walk(Mat::Asphalt, 5.8, DRIVES[0]),
        Walk(Mat::Asphalt, 5.1, DRIVES[1]),
        Walk(
            Mat::Dirt,
            3.0,
            &[[2020.4, 9947.0], [2030.0, 9952.0], [2045.0, 9953.5], [2060.0, 9948.5]],
        ),
        Walk(
            Mat::Dirt,
            2.5,
            &[[2151.0, 9821.0], [2152.0, 9834.0], [2155.0, 9850.0], [2158.0, 9867.5]],
        ),
        Walk(Mat::Concrete, 0.9, &[[1849.6, 9864.4], [1861.5, 9881.5]]),
        Walk(
            Mat::Concrete,
            1.0,
            &[[1942.5, 9943.0], [1933.0, 9953.5], [1922.4, 9962.3]],
        ),
    ],
    set: &[
        // Covers of drains on shafts of concrete. Three stand clear of the ground, as high as their shadows say. The one in the stones lies flat.
        Fix(Set::Post(0.65, 1.4, C(0xb8b2a4)), [1971.3, 9872.8, 0.0]),
        Fix(Set::Post(0.65, 1.2, C(0xb8b2a4)), [1972.8, 9884.0, 0.0]),
        Fix(Set::Post(0.65, 0.05, C(0xb8b2a4)), [1916.6, 9879.4, 0.0]),
        Fix(Set::Post(0.65, 1.2, C(0x9aa79c)), [1919.4, 9897.9, 0.0]),
        // Where the drains come out.
        Fix(Set::Case(3.6, 0.5, 0.6, C(0xc4bda6)), [1984.5, 9884.5, 78.0]),
        Fix(Set::Case(3.2, 0.4, 0.8, C(0xcfcabd)), [2016.3, 9864.0, 62.0]),
        // Lamps on poles.
        Fix(Set::Lamp(11.0, 1), [1936.3, 9951.4, 230.0]),
        Fix(Set::Lamp(8.3, 1), [1928.2, 9945.9, 230.0]),
        Fix(Set::Lamp(8.3, 1), [1912.9, 9970.8, 50.0]),
        Fix(Set::Lamp(9.9, 1), [1888.9, 9970.3, 140.0]),
        Fix(Set::Lamp(8.3, 1), [1970.8, 9990.3, 230.0]),
        // Lids of valves by the hydrants, and a red post by the stairs of the training building.
        Fix(Set::Post(0.2, 0.03, C(0x8f8c84)), [1979.4, 9899.1, 0.0]),
        Fix(Set::Post(0.2, 0.03, C(0x8f8c84)), [1937.2, 9902.7, 0.0]),
        Fix(Set::Post(0.09, 1.2, C(0xa3222b)), [1966.7, 9928.7, 0.0]),
        // Air conditioners and cabinets.
        Fix(Set::Case(1.2, 1.0, 1.1, C(0xb9beb8)), [1927.6, 9976.5, 50.0]),
        Fix(Set::Case(1.0, 0.9, 1.0, C(0xb9beb8)), [1849.6, 9862.0, 54.0]),
        Fix(Set::Case(1.0, 0.9, 1.0, C(0xb9beb8)), [1835.6, 9841.8, 54.0]),
        Fix(Set::Case(0.7, 0.5, 0.9, C(0x6d8a78)), [1991.0, 9958.4, 330.0]),
        // A red-brown box of steel.
        Fix(Set::Case(2.6, 2.0, 2.1, C(0x8a5a50)), [1869.6, 9933.2, 60.0]),
    ],
    pools: &[POND],
    homes: &[&GREEN, &OFFICE, &SMALL],
    walk: ([1945.0, 9890.0], [1925.0, 9915.0], 75.0),
    ..Park::EMPTY
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = PARK.model();
    old::build(&mut m);
    m
});
static MODELS: LazyLock<Vec<Model>> = LazyLock::new(|| PARK.models());

static DETAIL: Detail = Detail {
    at: Vec2::new(1831.9, 9863.0),
    open_ground: false,

    cellars: || tower::cellars().into_iter().chain([shed::cellar()]).collect(),
    doors: || {
        PARK.homes
            .iter()
            .flat_map(|h| h.doors())
            .chain(tower::all_doors())
            .collect()
    },

    tops: || {
        PARK.homes
            .iter()
            .flat_map(|h| h.tops())
            .chain([old::top(), shed::top()])
            .chain(tower::tops())
            .collect()
    },

    contents: |s| {
        PARK.draw(s, &MODEL, &MODELS);
        old::draw(s);
        shed::draw(s);
        tower::draw(s);
    },
    ground: |s, tile| PARK.ground(s, tile),
};

/// The ground as it is since the yard was levelled: the squares of the map are older.
static HEIGHTS: [i16; 296 * 241] = heights(include_bytes!("fire-training-center-ground.bin"));

pub static PATCH: Patch = Patch {
    first: IVec2::new(1865, 9775),
    wide: 296,
    heights: &HEIGHTS,
};

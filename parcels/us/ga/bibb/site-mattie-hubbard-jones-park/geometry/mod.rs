//! Mattie Hubbard Jones Park between First Avenue and Second Street: two courts for tennis, one for basketball, two playgrounds and a shelter on a walk.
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
    address: "Mattie Hubbard Jones Playground, 1991 First Avenue",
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
    name: "Mattie Hubbard Jones Playground",
    areas: &[
        Area(
            Mat::Sage,
            2,
            &[[-1957.4, 410.0], [-1925.6, 401.0], [-1917.2, 441.0], [-1949.6, 448.0]],
        ),
        Area(
            Mat::BlueCloth,
            3,
            &[[-1952.4, 417.8], [-1941.8, 415.6], [-1936.6, 438.8], [-1947.4, 441.2]],
        ),
        Area(
            Mat::BlueCloth,
            3,
            &[[-1938.2, 414.4], [-1927.6, 412.2], [-1922.4, 435.6], [-1933.2, 438.0]],
        ),
        Area(
            Mat::Sage,
            3,
            &[[-1922.6, 522.0], [-1894.4, 513.6], [-1890.4, 528.0], [-1918.6, 536.6]],
        ),
        Area(
            Mat::Mulch,
            3,
            &[[-1903.0, 422.6], [-1892.2, 420.8], [-1888.6, 439.2], [-1899.4, 441.4]],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [-1892.4, 453.6],
                [-1887.0, 450.8],
                [-1881.0, 451.4],
                [-1876.6, 454.4],
                [-1876.4, 457.8],
                [-1879.6, 460.4],
                [-1886.4, 464.4],
                [-1892.2, 458.2],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[[-1914.2, 425.4], [-1906.6, 424.2], [-1905.4, 432.6], [-1912.4, 433.6]],
        ),
        Area(
            Mat::Cream,
            2,
            &[[-1860.4, 478.0], [-1855.6, 476.0], [-1851.6, 492.6], [-1857.2, 493.0]],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [-1836.0, 518.4],
                [-1832.6, 515.6],
                [-1828.6, 516.4],
                [-1828.0, 520.6],
                [-1831.4, 523.6],
                [-1835.4, 522.4],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[[-1881.4, 484.4], [-1873.6, 481.6], [-1870.6, 487.6], [-1878.4, 491.6]],
        ),
    ],
    walks: &[
        Walk(
            Mat::Concrete,
            2.0,
            &[
                [-1908.4, 414.0],
                [-1905.6, 426.0],
                [-1902.6, 438.0],
                [-1898.8, 448.0],
                [-1891.6, 459.0],
                [-1880.4, 472.0],
                [-1873.6, 482.6],
                [-1869.4, 493.0],
                [-1866.6, 503.0],
                [-1863.6, 516.0],
                [-1861.2, 524.6],
            ],
        ),
        Walk(
            Mat::Concrete,
            1.8,
            &[
                [-1866.8, 499.6],
                [-1857.0, 497.6],
                [-1847.0, 495.2],
                [-1839.6, 495.8],
                [-1831.6, 499.6],
                [-1828.4, 506.0],
                [-1825.4, 517.0],
            ],
        ),
        Walk(
            Mat::Concrete,
            1.8,
            &[
                [-1868.4, 532.6],
                [-1861.4, 525.6],
                [-1855.6, 529.4],
                [-1848.0, 531.4],
                [-1840.0, 530.6],
                [-1825.6, 526.4],
            ],
        ),
    ],
    nets: &[Net(
        3.0,
        Mat::Charcoal,
        &[[-1921.0, 423.4], [-1917.2, 441.0], [-1949.6, 448.0], [-1957.4, 412.0]],
    )],
    lows: &[
        Low(
            0.2,
            0.2,
            Mat::Trim,
            &[[-1899.8, 441.0], [-1903.0, 422.6], [-1892.2, 420.8], [-1888.6, 439.0]],
        ),
        Low(
            0.2,
            0.2,
            Mat::Bark,
            &[
                [-1892.2, 457.6],
                [-1892.4, 453.6],
                [-1887.0, 450.8],
                [-1881.0, 451.4],
                [-1876.6, 454.4],
                [-1876.4, 457.8],
                [-1879.6, 460.4],
            ],
        ),
    ],
    set: &[
        Fix(Set::Tennis, [-1944.6, 428.4, 77.4]),
        Fix(Set::Tennis, [-1930.4, 425.1, 77.4]),
        Fix(Set::Basket(28.0, 14.2), [-1906.5, 525.0, -16.8]),
        Fix(Set::Hoop, [-1920.4, 529.2, -16.8]),
        Fix(Set::Hoop, [-1892.6, 520.8, 163.2]),
        Fix(
            Set::Tower(C(0x8a7a50), C(0xc8b27a), C(0xb99a5c)),
            [-1897.0, 427.6, 200.0],
        ),
        Fix(Set::Swings(2, C(0x4a4f52)), [-1895.6, 435.8, -9.0]),
        Fix(Set::Tower(C(0x3f5a42), C(0x9aa860), C(0x3f6a4a)), [-1886.6, 456.6, 0.0]),
        Fix(Set::Rider(C(0x7f9a4a)), [-1886.4, 460.0, 30.0]),
        Fix(Set::Shelter(5.8, 3.8, 2.4, 3.2, C(0x8a5f5a)), [-1908.4, 430.2, 82.0]),
        Fix(Set::Table, [-1908.4, 430.2, 82.0]),
        Fix(Set::Shelter(7.0, 6.0, 2.5, 3.9, C(0x3c5a50)), [-1876.8, 486.0, 63.0]),
        Fix(Set::Table, [-1877.6, 484.6, 63.0]),
        Fix(Set::Table, [-1876.0, 487.8, 63.0]),
        Fix(Set::Bench, [-1904.2, 440.4, 72.0]),
        Fix(Set::Bench, [-1890.6, 464.3, 42.0]),
        Fix(Set::Bin, [-1888.7, 465.4, 0.0]),
        Fix(Set::Bench, [-1852.6, 499.0, 347.0]),
        Fix(Set::Bench, [-1861.4, 516.2, 260.0]),
        Fix(Set::Bin, [-1864.6, 504.0, 0.0]),
        Fix(Set::Lamp(9.0, 2), [-1917.4, 432.2, 167.0]),
        Fix(Set::Lamp(9.0, 2), [-1955.4, 420.0, 347.0]),
        Fix(
            Set::Sign(2.2, 1.0, "MATTIE HUBBARD JONES|PARK"),
            [-1832.4, 519.8, 305.0],
        ),
    ],
    walk: ([-1880.0, 475.0], [-1890.0, 475.0], 66.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-1876.8, 486.0), false);

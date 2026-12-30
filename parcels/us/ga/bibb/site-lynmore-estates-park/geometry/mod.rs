//! The park of Lynmore Estates at Mead Road: a walk round a wide lawn, a lot of gravel, a playground, a court for basketball and a shelter.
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
    address: "Lynmore Estates Park, 4056 Mead Road",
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
    name: "Lynmore Estates",
    areas: &[
        Area(
            Mat::Mulch,
            3,
            &[[1809.4, 4826.4], [1820.0, 4824.8], [1823.6, 4842.8], [1813.0, 4844.8]],
        ),
        Area(
            Mat::Asphalt,
            3,
            &[[1822.8, 4856.2], [1834.0, 4850.8], [1843.2, 4870.0], [1832.0, 4875.4]],
        ),
        Area(
            Mat::Cobble,
            2,
            &[
                [1829.4, 4806.0],
                [1836.0, 4801.6],
                [1849.0, 4803.6],
                [1866.0, 4811.0],
                [1880.0, 4815.6],
                [1884.4, 4806.0],
                [1887.4, 4806.6],
                [1887.4, 4818.0],
                [1889.0, 4822.0],
                [1892.0, 4820.0],
                [1893.6, 4810.0],
                [1897.6, 4811.6],
                [1898.0, 4826.0],
                [1902.0, 4836.0],
                [1905.0, 4850.0],
                [1886.0, 4842.0],
                [1866.0, 4833.0],
                [1848.0, 4824.0],
                [1832.0, 4817.6],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[[1879.4, 4848.6], [1886.6, 4851.2], [1884.8, 4854.2], [1878.6, 4851.2]],
        ),
    ],
    walks: &[
        Walk(
            Mat::Asphalt,
            1.6,
            &[
                [1881.0, 4812.6],
                [1866.0, 4805.0],
                [1848.0, 4801.0],
                [1836.0, 4796.6],
                [1818.0, 4788.6],
                [1804.0, 4781.0],
                [1797.0, 4775.6],
                [1793.6, 4775.0],
                [1791.6, 4778.0],
                [1792.0, 4785.0],
                [1795.0, 4800.0],
                [1799.6, 4818.0],
                [1804.0, 4833.0],
                [1805.0, 4846.0],
                [1810.0, 4860.0],
                [1822.0, 4880.0],
                [1832.0, 4893.0],
                [1839.0, 4906.0],
                [1849.0, 4920.0],
                [1858.0, 4930.0],
                [1863.0, 4940.0],
                [1868.0, 4945.0],
                [1877.0, 4945.6],
                [1892.0, 4941.6],
                [1908.0, 4936.0],
                [1922.0, 4933.4],
            ],
        ),
        Walk(
            Mat::Asphalt,
            1.6,
            &[
                [1899.0, 4822.0],
                [1910.0, 4829.6],
                [1920.0, 4836.0],
                [1940.0, 4845.6],
                [1958.0, 4852.0],
                [1974.0, 4861.0],
                [1990.0, 4865.6],
                [2003.0, 4870.0],
            ],
        ),
    ],
    lows: &[Low(
        0.2,
        0.2,
        Mat::Bark,
        &[[1823.6, 4842.8], [1820.0, 4824.8], [1809.4, 4826.4], [1813.0, 4844.8]],
    )],
    set: &[
        Fix(
            Set::Tower(C(0x8f8468), C(0xc4b68e), C(0xb8a878)),
            [1815.6, 4828.6, 90.0],
        ),
        Fix(Set::Swings(2, C(0x5a5a58)), [1816.8, 4838.4, -10.0]),
        Fix(Set::Basket(21.0, 12.4), [1833.0, 4863.0, 64.5]),
        Fix(Set::Hoop, [1827.8, 4852.4, 64.5]),
        Fix(Set::Hoop, [1838.0, 4873.2, 244.5]),
        Fix(Set::Shelter(6.8, 4.2, 2.4, 3.3, C(0x2f5a48)), [1882.6, 4850.6, 22.0]),
        Fix(Set::Table, [1882.6, 4850.6, 22.0]),
        Fix(Set::Bin, [1808.6, 4835.4, 0.0]),
        Fix(Set::Bin, [1826.4, 4845.7, 0.0]),
        Fix(Set::Bin, [1831.4, 4887.0, 0.0]),
        Fix(Set::Bin, [1834.8, 4892.4, 0.0]),
        Fix(Set::Table, [1808.8, 4846.2, 40.0]),
        Fix(Set::Grill, [1863.6, 4857.6, 180.0]),
    ],
    walk: ([1850.0, 4850.0], [1850.0, 4850.0], 62.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(1840.0, 4850.0), true);

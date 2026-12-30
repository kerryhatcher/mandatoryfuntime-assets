//! Henry Burns Park on Ingleside Avenue: three playgrounds in wood chips, a court for tennis with a bed beside it, and its car park round a tree.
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
    address: "Henry Burns Park, 3298 Ingleside Avenue",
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
    name: "Henry Burns Park",
    areas: &[
        Area(
            Mat::Sage,
            2,
            &[[-4968.6, 1007.6], [-4945.6, 981.6], [-4934.2, 993.2], [-4960.6, 1016.8]],
        ),
        Area(
            Mat::BlueCloth,
            3,
            &[[-4964.6, 1001.6], [-4948.8, 986.4], [-4941.4, 994.4], [-4959.2, 1009.8]],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [-4959.8, 1019.0],
                [-4925.8, 986.8],
                [-4921.8, 996.0],
                [-4929.6, 1000.6],
                [-4946.0, 1013.6],
                [-4956.6, 1021.2],
            ],
        ),
        Area(
            Mat::Buff,
            3,
            &[
                [-4946.6, 1016.8],
                [-4945.0, 1015.0],
                [-4928.0, 1001.4],
                [-4920.6, 1000.2],
                [-4917.8, 1004.0],
                [-4916.2, 1009.4],
                [-4918.6, 1011.4],
                [-4924.0, 1017.4],
                [-4931.6, 1020.0],
                [-4938.0, 1019.6],
                [-4943.4, 1021.0],
                [-4946.4, 1019.6],
            ],
        ),
        Area(
            Mat::Buff,
            3,
            &[
                [-4940.6, 1026.6],
                [-4943.4, 1025.6],
                [-4950.6, 1028.4],
                [-4960.6, 1034.6],
                [-4967.6, 1042.0],
                [-4970.4, 1049.2],
                [-4969.4, 1053.0],
                [-4965.4, 1056.4],
                [-4957.0, 1058.2],
                [-4951.6, 1056.8],
                [-4947.0, 1052.0],
                [-4945.2, 1045.6],
                [-4944.4, 1036.0],
            ],
        ),
        Area(
            Mat::Buff,
            3,
            &[
                [-4898.6, 1036.4],
                [-4895.6, 1033.6],
                [-4891.4, 1034.4],
                [-4888.4, 1038.6],
                [-4888.2, 1046.0],
                [-4887.4, 1052.6],
                [-4891.0, 1057.0],
                [-4896.4, 1063.0],
                [-4901.0, 1065.8],
                [-4907.6, 1063.0],
                [-4908.4, 1057.6],
                [-4904.6, 1053.0],
                [-4900.6, 1048.0],
                [-4899.0, 1042.0],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [-4938.4, 987.4],
                [-4929.6, 979.6],
                [-4929.0, 975.4],
                [-4923.6, 975.4],
                [-4903.6, 1016.6],
                [-4906.4, 1032.6],
                [-4911.4, 1036.6],
                [-4911.0, 1044.2],
                [-4918.0, 1043.6],
                [-4932.0, 1034.2],
                [-4927.0, 1029.0],
                [-4926.0, 1021.6],
                [-4915.6, 1010.4],
                [-4917.6, 1002.0],
                [-4922.0, 995.4],
                [-4926.4, 986.6],
                [-4934.0, 993.4],
            ],
        ),
        Area(
            Mat::Mulch,
            4,
            &[
                [-4916.6, 1022.6],
                [-4915.4, 1020.2],
                [-4913.0, 1019.2],
                [-4910.6, 1020.2],
                [-4909.4, 1022.8],
                [-4910.4, 1025.6],
                [-4913.0, 1026.8],
                [-4915.6, 1025.8],
            ],
        ),
    ],
    walks: &[
        Walk(
            Mat::Concrete,
            1.9,
            &[[-4929.8, 988.6], [-4945.6, 1003.0], [-4960.4, 1018.0]],
        ),
        Walk(
            Mat::Concrete,
            2.0,
            &[
                [-5000.0, 1058.0],
                [-4999.4, 1050.0],
                [-4993.6, 1040.6],
                [-4984.0, 1035.0],
                [-4975.0, 1034.0],
                [-4968.0, 1032.4],
                [-4958.6, 1024.6],
                [-4947.6, 1016.6],
                [-4936.0, 1007.0],
                [-4922.6, 997.6],
            ],
        ),
        Walk(
            Mat::Concrete,
            2.0,
            &[
                [-4949.6, 1019.0],
                [-4940.6, 1026.0],
                [-4932.6, 1035.2],
                [-4922.6, 1043.6],
                [-4912.0, 1048.6],
                [-4904.6, 1051.6],
            ],
        ),
        Walk(Mat::Concrete, 1.8, &[[-4960.4, 1018.0], [-4966.6, 1013.6]]),
    ],
    nets: &[
        Net(
            3.0,
            Mat::Charcoal,
            &[
                [-4962.4, 1015.4],
                [-4968.8, 1007.6],
                [-4945.6, 981.4],
                [-4934.0, 993.2],
                [-4960.2, 1016.6],
            ],
        ),
        Net(
            1.1,
            Mat::Charcoal,
            &[[-4960.0, 1019.6], [-4957.0, 1021.4], [-4945.6, 1012.6]],
        ),
    ],
    set: &[
        Fix(Set::Tennis, [-4953.4, 998.1, 317.0]),
        Fix(Set::Swings(2, C(0x4a4f52)), [-4964.6, 1048.5, 105.0]),
        Fix(
            Set::Tower(C(0xd9ae3c), C(0x2f6a50), C(0x2f6a50)),
            [-4953.0, 1049.2, 45.0],
        ),
        Fix(
            Set::Tower(C(0x8f9a94), C(0xb9bcbc), C(0x4a4f52)),
            [-4952.4, 1035.4, 100.0],
        ),
        Fix(
            Set::Tower(C(0x5a5048), C(0x5a5048), C(0x2f6a50)),
            [-4952.0, 1039.6, 10.0],
        ),
        Fix(Set::Dome(0.95, C(0x3c8068)), [-4946.0, 1029.7, 0.0]),
        Fix(Set::Dome(0.95, C(0x3c8068)), [-4942.2, 1017.5, 0.0]),
        Fix(Set::Bars(3.0, C(0x4a7a68)), [-4934.4, 1016.8, 40.0]),
        Fix(Set::Dome(1.5, C(0x5a7a70)), [-4930.4, 1011.6, 0.0]),
        Fix(Set::Swings(1, C(0x9aa09c)), [-4923.0, 1006.2, 55.0]),
        Fix(Set::Swings(2, C(0xd9ae3c)), [-4902.0, 1058.8, -19.0]),
        Fix(Set::Rider(C(0x2f6a50)), [-4894.4, 1052.6, 30.0]),
        Fix(Set::Rider(C(0xa8543a)), [-4896.0, 1036.0, 300.0]),
        Fix(Set::Rider(C(0xc8952f)), [-4892.0, 1038.0, 60.0]),
        Fix(Set::Rider(C(0x3c8068)), [-4897.2, 1041.0, 200.0]),
        Fix(Set::Bars(2.4, C(0xd9dad4)), [-4892.0, 1043.8, 75.0]),
        Fix(Set::Bench, [-4941.0, 1002.2, 137.0]),
        Fix(Set::Bench, [-4951.8, 1011.2, 137.0]),
        Fix(Set::Bench, [-4936.2, 1021.1, 0.0]),
        Fix(Set::Bench, [-4969.0, 1031.0, 157.0]),
        Fix(Set::Bench, [-4958.8, 1032.2, 322.0]),
        Fix(Set::Bench, [-4939.4, 1030.4, 60.0]),
        Fix(Set::Bench, [-4930.6, 1040.4, 35.0]),
        Fix(Set::Bench, [-4944.2, 1043.8, 90.0]),
        Fix(Set::Bench, [-4971.4, 1052.6, 240.0]),
        Fix(Set::Bench, [-4909.0, 1053.7, 80.0]),
        Fix(Set::Table, [-4970.2, 1019.4, 0.0]),
        Fix(Set::Bin, [-4929.9, 1032.4, 0.0]),
        Fix(Set::Sign(2.4, 0.9, "HENRY BURNS PARK"), [-5003.0, 1064.6, 344.0]),
    ],
    walk: ([-4940.0, 1036.0], [-4940.0, 1025.0], 56.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-4940.0, 1025.0), true);

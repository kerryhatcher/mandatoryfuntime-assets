//! The site of the Bibb Mill on Coliseum Drive, cleared for the planned East Bank: the slabs of the mill, the lots and walls of the
//! offices that came down in 2026, and the ground where visitors of the Coliseum park since October 2026.
//!
//! Sources are in `notes/bibb-mill-site.md` in the research cache.

use std::sync::LazyLock;

use glam::{IVec2, Vec2};

use super::st_joseph_church::shapes::{Ink::C, block};
use crate::{
    city::{
        Mat, Scene,
        world::{
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Bibb Mill site, 200 and 240 Clinton Street",
    evidence: &[
        Evidence {
            what: "Slabs, lots, foundations and lawns",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "The terraces and the lines of their walls",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019 and 2020)",
        },
        Evidence {
            what: "The offices on the corner are gone",
            known: Known::Seen,
            from: "The county's page and photo of April 2026, and its parking map of October 2026",
        },
        Evidence {
            what: "What is left where the offices stood, and how high the walls stand over the upper ground",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(571.0, -1066.0),
        Vec2::new(565.0, -1015.0),
        Vec2::new(773.4, -823.9),
    ],
    ..Parcel::EMPTY
};

/// The slabs of the mill, and the strips of their joints.
const SLABS: [[f32; 4]; 7] = [
    [652.4, -1001.0, 667.4, -943.0],
    [667.9, -1001.0, 698.8, -943.0],
    [650.6, -942.5, 713.0, -889.4],
    [640.9, -888.9, 713.0, -878.2],
    [713.4, -969.4, 755.0, -910.6],
    [713.4, -910.2, 750.6, -878.2],
    [756.8, -937.0, 760.6, -918.0],
];
/// Older and darker concrete: the western bays of the mill, aprons, the drive of the offices, and foundations.
const WORN: [[f32; 4]; 9] = [
    [636.8, -1001.0, 652.0, -943.0],
    [641.0, -942.0, 650.2, -889.4],
    [698.9, -946.4, 713.2, -942.4],
    [542.0, -951.0, 604.0, -946.0],
    [604.0, -983.0, 631.8, -945.0],
    [543.2, -897.4, 549.0, -882.0],
    [550.4, -895.0, 555.0, -881.2],
    [559.4, -835.6, 571.8, -763.5],
    [547.2, -841.0, 555.6, -761.0],
];
/// Asphalt: the lots of the offices, the lot beside them, and the one in the south.
const LOTS: [&[[f32; 2]]; 5] = [
    &[
        [599.4, -1080.0],
        [624.6, -1080.0],
        [624.6, -984.0],
        [604.0, -983.6],
        [598.0, -957.0],
        [578.0, -952.2],
        [578.0, -1048.0],
        [599.4, -1048.0],
    ],
    &[[532.6, -1075.0], [540.6, -1075.0], [540.6, -1027.5], [532.6, -1027.5]],
    &[[635.4, -1081.0], [664.6, -1081.0], [664.6, -1013.6], [635.4, -1013.6]],
    &[
        [572.6, -810.4],
        [610.0, -811.0],
        [622.0, -803.0],
        [658.0, -799.0],
        [658.4, -770.0],
        [630.0, -752.0],
        [624.0, -733.0],
        [572.6, -733.0],
    ],
    &[[549.0, -761.0], [572.6, -763.0], [572.6, -733.0], [552.0, -740.0]],
];
/// Bare ground: where the offices stood, and worn patches of the lawns.
const BARE: [[f32; 4]; 6] = [
    [545.3, -1080.6, 599.0, -1048.6],
    [550.6, -1048.6, 580.0, -966.0],
    [556.0, -884.0, 573.0, -862.0],
    [660.0, -875.6, 681.0, -864.0],
    [574.0, -850.0, 626.0, -834.0],
    [755.6, -968.0, 764.0, -874.0],
];
const LAWNS: [&[[f32; 2]]; 4] = [
    &[
        [541.6, -944.6],
        [631.8, -942.6],
        [640.6, -930.0],
        [640.6, -862.4],
        [556.0, -862.4],
        [542.0, -871.0],
    ],
    &[
        [640.6, -877.6],
        [772.0, -877.6],
        [770.0, -866.0],
        [764.0, -862.4],
        [640.6, -862.4],
    ],
    &[
        [699.4, -1005.0],
        [772.0, -1005.0],
        [772.0, -877.6],
        [755.4, -877.6],
        [755.4, -970.0],
        [699.4, -970.0],
    ],
    &[
        [556.0, -851.0],
        [664.0, -851.2],
        [662.0, -844.0],
        [662.4, -775.0],
        [658.6, -799.4],
        [571.8, -811.0],
        [571.8, -840.0],
        [547.0, -842.0],
    ],
];
/// The lines of the bays: from x, z along the row, how many, how far apart, how long, and whether the row runs along x.
const ROWS: [([f32; 2], usize, f32, f32, bool); 5] = [
    ([586.6, -1040.4], 10, 2.7, 10.8, true),
    ([579.4, -1022.6], 13, 2.7, 13.2, true),
    ([616.8, -1078.0], 30, 2.7, 5.4, false),
    ([584.0, -983.6], 6, 2.7, 10.6, true),
    ([533.0, -1074.0], 17, 2.7, 5.2, false),
];
/// The walls between the terraces.
const WALLS: [&[[f32; 2]]; 3] = [
    &[[633.0, -990.0], [633.0, -944.0], [622.0, -943.6]],
    &[[600.0, -943.8], [571.0, -944.2]],
    &[[580.6, -1014.6], [614.0, -1014.6]],
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for wall in WALLS {
        for w in wall.windows(2) {
            let line: Vec<Vec2> = w.iter().map(|&p| p.into()).collect();
            for (a, b) in outdoors::pieces(&line, 3.0) {
                let side = (b - a).normalize().perp() * 1.4;
                let ground = [a, b, (a + b) / 2.0]
                    .into_iter()
                    .flat_map(|p| [p, p + side, p - side])
                    .map(map::ground);
                let (low, high) = ground.fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
                m.solid(Mat::Concrete, wound(Model::band(a, b, 0.3)), low - 0.5, high + 0.45);
            }
        }
    }
    m
});

static DETAIL: Detail = Detail {
    at: Vec2::new(690.0, -920.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        MODEL.draw(s);
        rubble(s);
    },
    ground: paint,
};

/// Lumps of the old foundations, low enough to step over.
fn rubble(s: &mut Scene) {
    for (i, [x, z]) in [
        [544.6, -894.0],
        [546.8, -889.6],
        [544.9, -885.2],
        [551.8, -893.0],
        [553.6, -887.6],
        [551.6, -883.4],
        [547.6, -884.0],
    ]
    .into_iter()
    .enumerate()
    {
        let way = Vec2::from_angle(i as f32 * 1.7);
        let y = map::ground(Vec2::new(x, z));
        block(
            s,
            C(0xa29a8c),
            glam::Vec3::new(x, y + 0.08, z),
            glam::Vec3::new(way.x, 0.0, way.y),
            glam::Vec3::new(1.1, 0.3, 0.7),
        );
    }
}

fn paint(s: &mut Scene, tile: IVec2) {
    for lawn in LAWNS {
        s.lay(tile, Mat::Lawn, &wound(lawn.to_vec()), 2);
    }
    for lot in LOTS {
        s.lay(tile, Mat::Asphalt, &wound(lot.to_vec()), 3);
    }
    for plan in BARE {
        s.lay(tile, Mat::Dirt, &outdoors::rect(plan), 4);
    }
    // Weeds and earth show in the joints between the slabs.
    s.lay(tile, Mat::Dirt, &outdoors::rect([636.6, -1001.4, 699.0, -942.0]), 4);
    s.lay(tile, Mat::Dirt, &outdoors::rect([650.2, -943.0, 755.2, -878.0]), 4);
    for plan in WORN {
        s.lay(tile, Mat::Stone, &outdoors::rect(plan), 5);
    }
    for plan in SLABS {
        s.lay(tile, Mat::Concrete, &outdoors::rect(plan), 5);
    }
    // Joints across the largest slabs.
    for z in [-929.0, -916.0, -903.0] {
        s.lay_path(tile, Mat::Stone, &[Vec2::new(650.6, z), Vec2::new(713.0, z)], 0.12, 6);
    }
    for x in [682.8, 734.4] {
        let ends = if x > 700.0 { [-969.4, -878.2] } else { [-1001.0, -943.0] };
        s.lay_path(
            tile,
            Mat::Dirt,
            &[Vec2::new(x, ends[0]), Vec2::new(x, ends[1])],
            0.12,
            6,
        );
    }
    for ([x, z], count, gap, long, along) in ROWS {
        for i in 0..=count {
            let d = i as f32 * gap;
            let ends = if along {
                [Vec2::new(x + d, z), Vec2::new(x + d, z + long)]
            } else {
                [Vec2::new(x, z + d), Vec2::new(x + long, z + d)]
            };
            s.lay_path(tile, Mat::WhitePaint, &ends, 0.1, 5);
        }
        if along {
            // Two rows, head to head.
            s.lay_path(
                tile,
                Mat::WhitePaint,
                &[
                    Vec2::new(x, z + long / 2.0),
                    Vec2::new(x + count as f32 * gap, z + long / 2.0),
                ],
                0.1,
                6,
            );
        }
    }
}

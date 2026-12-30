//! The Funeral Mound of Ocmulgee Mounds, where the leaders of the town were laid to rest from about the year 900 on, and the
//! parking lot in front of it. The railway cut away a part of the mound in 1874.
//!
//! The ground is the map's own, which is fine here. Sources are in `docs/research/ocmulgee-mounds.md`.

use glam::{IVec2, Vec2, Vec3, vec2, vec3};

use super::{
    ellamae_league_house::beam,
    ocmulgee_earth_lodge::tuft,
    ocmulgee_visitor_center::board,
    st_joseph_church::shapes::{Ink::C, *},
};
use crate::{
    batch::contains,
    city::{
        world::{
            kit::Model,
            outdoors::{self, pieces},
            parcel::*,
            runs::Dice,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Funeral Mound, Ocmulgee Mounds National Historical Park",
    evidence: &[
        Evidence {
            what: "The shape and the height of the mound and the ground, and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The parking lot with its round islands and its lines, the fences and the tall grass",
            known: Known::Measured,
            from: "The county's aerial photo of 2025",
        },
        Evidence {
            what: "The height and the make of the fences, and what the four square slabs in the islands are",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1212.0, -1115.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        built(s);
        grass(s);
    },
    ground: paint,
};

const LOT: &[[f32; 2]] = &[
    [1148.5, -1070.0],
    [1150.0, -1078.0],
    [1154.0, -1083.4],
    [1160.0, -1085.4],
    [1168.0, -1085.4],
    [1190.0, -1081.6],
    [1206.0, -1078.0],
    [1211.5, -1072.0],
    [1216.0, -1063.0],
    [1224.0, -1056.0],
    [1238.0, -1051.2],
    [1252.0, -1050.6],
    [1252.0, -1040.4],
    [1232.0, -1044.6],
    [1222.0, -1043.0],
    [1212.0, -1036.0],
    [1203.0, -1031.2],
    [1192.0, -1031.0],
    [1160.0, -1036.8],
    [1151.0, -1039.6],
    [1147.0, -1046.0],
    [1146.6, -1055.0],
];
const ISLANDS: [Vec2; 4] = [
    Vec2::new(1161.7, -1072.1),
    Vec2::new(1202.2, -1065.0),
    Vec2::new(1158.2, -1051.0),
    Vec2::new(1198.6, -1043.9),
];
const RAILS: [&[Vec2]; 3] = [
    &[Vec2::new(1154.0, -1085.6), Vec2::new(1166.0, -1088.6)],
    &[
        Vec2::new(1178.6, -1088.2),
        Vec2::new(1211.0, -1081.3),
        Vec2::new(1236.0, -1055.2),
    ],
    &[
        Vec2::new(1186.6, -1107.0),
        Vec2::new(1204.0, -1120.0),
        Vec2::new(1221.6, -1134.2),
    ],
];
/// The lines of the stalls: the two ends of the first, how many there are, over all four rows.
const LINES: [([f32; 4], usize); 4] = [
    ([1177.8, -1077.0, 1176.9, -1071.6], 7),
    ([1180.5, -1068.6, 1179.7, -1063.2], 9),
    ([1178.7, -1057.0, 1177.9, -1051.7], 9),
    ([1176.7, -1047.6, 1175.9, -1042.3], 9),
];
const BOARD: Vec2 = Vec2::new(1272.4, -1087.0);
const SIGN: Vec2 = Vec2::new(1171.4, -1087.0);

fn rails() -> Vec<(Vec2, Vec2)> {
    RAILS.iter().flat_map(|line| pieces(line, 2.6)).collect()
}

fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, LOT, 5);
    s.lay(
        tile,
        Mat::Concrete,
        &[
            [1171.0, -1085.6],
            [1177.4, -1084.6],
            [1178.0, -1088.4],
            [1171.6, -1089.2],
        ],
        6,
    );
    for p in ISLANDS {
        s.lay(tile, Mat::Concrete, &outdoors::round(p, 6.5, 28), 6);
        s.lay(tile, Mat::Lawn, &outdoors::round(p, 6.35, 28), 7);
        s.lay(tile, Mat::RedPaver, &turned(p, 1.55), 8);
    }
    for pair in ISLANDS.chunks(2) {
        s.lay(
            tile,
            Mat::Concrete,
            &Model::band(pair[0] + vec2(6.2, 1.1), pair[1] - vec2(6.2, 1.1), 1.7),
            6,
        );
        s.lay(
            tile,
            Mat::Lawn,
            &Model::band(pair[0] + vec2(6.2, 1.1), pair[1] - vec2(6.2, 1.1), 1.4),
            7,
        );
    }
    let mut line = |a: Vec2, b: Vec2| s.lay(tile, Mat::WhitePaint, &Model::band(a, b, 0.11), 6);
    for ([a, b, c, d], count) in LINES {
        for i in 0..count {
            let along = vec2(2.76, 0.48) * i as f32;
            line(vec2(a, b) + along, vec2(c, d) + along);
        }
    }
    // The aisle between the two stalls for the disabled, and their signs on the ground.
    let (a, b, wide) = (vec2(1172.7, -1077.9), vec2(1171.9, -1072.5), vec2(1.9, 0.33));
    for (p, q) in [(a, b), (a + wide, b + wide), (a, a + wide), (b, b + wide)]
        .into_iter()
        .chain((0..5).map(|i| {
            let k = i as f32 / 5.0;
            (a.lerp(b, k), a.lerp(b, k + 0.2) + wide)
        }))
    {
        line(p, q);
    }
    for p in [vec2(1170.6, -1076.6), vec2(1176.2, -1075.9)] {
        s.lay(tile, Mat::BlueCloth, &turned(p, 0.6), 6);
        s.lay(
            tile,
            Mat::WhitePaint,
            &outdoors::round(p + vec2(0.0, 0.12), 0.27, 12),
            7,
        );
        s.lay(
            tile,
            Mat::BlueCloth,
            &outdoors::round(p + vec2(0.05, 0.12), 0.19, 12),
            8,
        );
        s.lay(
            tile,
            Mat::WhitePaint,
            &Model::band(p + vec2(0.0, -0.42), p + vec2(0.05, 0.1), 0.12),
            9,
        );
    }
    // The yellow lines and the arrows where the road comes in.
    for o in [-0.12, 0.12] {
        s.lay_path(
            tile,
            Mat::YellowPaint,
            &[vec2(1234.2, -1047.8 + o), vec2(1250.0, -1045.3 + o)],
            0.1,
            6,
        );
    }
}

/// A square slab that lies as the lot does.
fn turned(p: Vec2, half: f32) -> Vec<[f32; 2]> {
    let (a, b) = (vec2(0.985, 0.171) * half, vec2(-0.171, 0.985) * half);
    [p - a - b, p + a - b, p + a + b, p - a + b]
        .map(|p| p.to_array())
        .to_vec()
}

fn built(s: &mut Scene) {
    for p in ISLANDS {
        // A low block of brick with a tablet on it.
        let y = map::ground(p);
        block(
            s,
            C(0x8a4f3d),
            vec3(p.x, y + 0.2, p.y),
            vec3(0.985, 0.0, 0.171),
            vec3(1.5, 0.6, 1.5),
        );
        block(
            s,
            C(0x3a332c),
            vec3(p.x, y + 0.52, p.y),
            vec3(0.985, 0.0, 0.171),
            vec3(1.2, 0.05, 1.2),
        );
    }
    for (a, b) in rails() {
        let [p, q] = [a, b].map(|p| vec3(p.x, map::ground(p), p.y));
        beam(s, C(0x76695a), p - Vec3::Y * 0.2, p + Vec3::Y * 1.0, [0.14, 0.14]);
        beam(s, C(0x76695a), q - Vec3::Y * 0.2, q + Vec3::Y * 0.98, [0.13, 0.13]);
        for y in [0.4, 0.82] {
            beam(s, C(0x86796a), p + Vec3::Y * y, q + Vec3::Y * y, [0.05, 0.14]);
        }
    }
    board(s, BOARD, vec2(-0.8, -0.6));
    let p = vec3(SIGN.x, map::ground(SIGN), SIGN.y);
    beam(s, C(0x8f9396), p, p + Vec3::Y * 2.0, [0.05, 0.05]);
    let f = Face::new(p, Vec3::new(0.171, 0.0, 0.985).normalize());
    slab(s, C(0x2a5a9c), f, [-0.15, 0.15], [1.55, 2.0], [0.03, 0.045]);
    slab(s, C(0xf0f0ec), f, [-0.07, 0.07], [1.66, 1.88], [0.045, 0.05]);
}

/// The meadow over the mound, with its tufts, and the grass path that is mown through it.
fn grass(s: &mut Scene) {
    const FIELD: &[[f32; 2]] = &[
        [1184.0, -1100.0],
        [1211.0, -1084.0],
        [1240.0, -1054.0],
        [1281.0, -1050.0],
        [1281.0, -1160.0],
        [1256.0, -1146.0],
        [1226.0, -1137.0],
        [1205.0, -1120.0],
    ];
    let mown = [
        vec2(1282.0, -1093.0),
        vec2(1274.0, -1086.0),
        vec2(1272.7, -1079.8),
        vec2(1282.0, -1062.0),
    ];
    let mut dice = Dice(1874);
    for i in 0..40 {
        for j in 0..45 {
            let p = vec2(
                1183.0 + 2.5 * (i as f32 + dice.roll()),
                -1160.0 + 2.5 * (j as f32 + dice.roll()),
            );
            let (high, turn) = (0.35 + 0.4 * dice.roll(), dice.roll() * 3.0);
            if contains(FIELD, p)
                && outdoors::from_line(p, &mown) > 2.2
                && !TREES.iter().any(|[x, z, r, _]| p.distance(vec2(*x, *z)) < *r)
            {
                tuft(
                    s,
                    p,
                    high,
                    turn,
                    [C(0x8a7d4e), C(0x5f6e3a), C(0x4f6433), C(0x8f7a52)][(i * 5 + j * 3) % 4],
                );
            }
        }
    }
}

/// The trees over 4.5 m high in the lidar survey: place, radius of the crown and height.
#[rustfmt::skip]
pub const TREES: [[f32; 4]; 110] = [
    [1246.2, -1154.3, 6.0, 27.9], [1264.4, -1165.3, 5.7, 26.5], [1241.5, -1147.9, 6.0, 25.4], [1249.3, -1161.4, 5.7, 28.8], [1259.1, -1159.0, 4.7, 25.6], [1240.1, -1161.6, 5.3, 29.2],
    [1274.0, -1167.3, 4.2, 25.3], [1250.9, -1146.2, 5.1, 24.4], [1256.9, -1152.2, 5.5, 24.2], [1265.4, -1155.5, 5.0, 24.2], [1224.7, -1144.8, 5.8, 24.1], [1183.1, -1164.8, 5.6, 26.9],
    [1165.2, -1104.3, 5.9, 25.8], [1156.9, -1145.6, 6.0, 26.5], [1243.8, -1167.6, 4.3, 26.4], [1235.9, -1153.9, 4.2, 26.4], [1207.9, -1130.8, 6.0, 23.4], [1234.4, -1147.6, 5.4, 23.8],
    [1214.2, -1136.9, 5.8, 23.6], [1170.6, -1097.9, 6.1, 23.8], [1165.1, -1157.0, 5.8, 26.2], [1168.0, -1149.5, 5.6, 25.9], [1248.8, -1140.6, 5.6, 22.1], [1152.1, -1092.0, 6.1, 24.6],
    [1217.8, -1152.0, 5.7, 24.6], [1272.0, -1159.9, 4.4, 22.4], [1192.2, -1163.5, 5.4, 25.1], [1174.8, -1106.1, 5.1, 23.7], [1230.5, -1155.7, 5.1, 24.1], [1173.8, -1155.6, 4.7, 24.6],
    [1156.6, -1085.8, 6.1, 22.5], [1278.5, -1165.6, 3.5, 22.1], [1220.7, -1138.2, 5.1, 21.8], [1147.1, -1088.2, 6.2, 23.6], [1176.6, -1111.6, 5.9, 23.0], [1204.9, -1139.8, 5.1, 23.2],
    [1159.2, -1139.7, 5.9, 24.4], [1215.6, -1143.6, 3.1, 22.2], [1231.9, -1163.5, 5.6, 24.1], [1240.7, -1142.3, 3.1, 20.1], [1198.0, -1128.1, 5.8, 22.2], [1224.6, -1158.5, 5.1, 24.0],
    [1150.3, -1080.9, 4.3, 21.6], [1277.0, -1161.5, 3.0, 20.9], [1226.4, -1151.3, 4.5, 22.1], [1145.8, -1080.4, 3.6, 21.8], [1197.5, -1168.4, 3.5, 23.4], [1162.9, -1093.8, 5.0, 20.9],
    [1178.0, -1157.5, 5.6, 23.2], [1272.3, -1152.8, 3.7, 20.0], [1180.8, -1102.1, 5.4, 19.6], [1257.1, -1144.4, 2.3, 19.2], [1230.6, -1138.5, 5.3, 19.2], [1171.2, -1163.8, 4.3, 22.8],
    [1256.9, -1169.1, 2.5, 22.6], [1149.0, -1099.5, 4.4, 21.7], [1209.0, -1146.2, 4.6, 21.5], [1170.0, -1113.6, 4.7, 21.3], [1218.0, -1157.3, 7.2, 21.5], [1157.7, -1099.9, 3.9, 20.7],
    [1194.4, -1119.7, 5.7, 18.6], [1187.2, -1120.7, 5.7, 20.1], [1146.7, -1130.4, 4.1, 21.4], [1155.9, -1103.8, 4.0, 20.6], [1147.5, -1137.7, 4.1, 21.1], [1204.5, -1123.1, 3.3, 17.8],
    [1147.9, -1074.0, 4.4, 18.6], [1173.9, -1093.7, 4.1, 17.9], [1215.3, -1129.4, 2.0, 16.5], [1237.2, -1167.2, 3.1, 20.7], [1149.0, -1148.5, 5.0, 19.8], [1155.1, -1153.8, 4.5, 19.9],
    [1151.9, -1140.2, 5.1, 19.4], [1204.0, -1147.2, 4.6, 19.1], [1177.3, -1097.0, 2.5, 16.0], [1176.4, -1150.2, 3.0, 18.8], [1277.5, -1154.8, 3.5, 16.3], [1196.0, -1134.9, 5.5, 18.0],
    [1208.6, -1151.4, 3.3, 18.3], [1152.8, -1075.3, 3.1, 16.1], [1176.5, -1119.9, 5.6, 17.9], [1232.3, -1144.1, 1.7, 15.4], [1150.5, -1102.8, 3.5, 17.5], [1188.9, -1130.0, 4.2, 17.0],
    [1163.3, -1085.4, 2.3, 14.9], [1224.9, -1166.1, 5.2, 17.4], [1192.1, -1113.6, 2.6, 13.6], [1166.9, -1166.6, 4.8, 16.3], [1155.7, -1135.7, 1.5, 17.0], [1150.8, -1157.6, 3.6, 14.9],
    [1221.4, -1158.2, 3.4, 16.2], [1147.5, -1160.9, 2.2, 12.2], [1180.1, -1124.6, 4.2, 15.2], [1175.8, -1168.7, 3.3, 15.7], [1231.5, -1168.9, 2.9, 15.4], [1170.4, -1120.1, 2.2, 14.9],
    [1154.8, -1160.4, 3.3, 13.1], [1186.0, -1158.8, 2.1, 14.9], [1188.5, -1112.9, 2.8, 11.9], [1145.8, -1102.8, 1.5, 14.2], [1184.0, -1113.8, 3.0, 12.9], [1158.1, -1162.2, 3.3, 11.4],
    [1219.9, -1161.4, 1.6, 14.0], [1151.5, -1163.4, 3.3, 10.0], [1150.7, -1069.7, 2.4, 11.0], [1186.7, -1109.5, 2.3, 9.9], [1184.3, -1107.9, 2.0, 9.0], [1163.4, -1111.0, 2.2, 7.5],
    [1184.3, -1126.6, 1.5, 5.9], [1184.4, -1128.3, 2.0, 4.8],
];

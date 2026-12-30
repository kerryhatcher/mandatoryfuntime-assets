//! The eastern end of Rose Hill Cemetery, which is too far from the rest to be one model with it: see `rose_hill_cemetery`.

use glam::Vec2;

use crate::city::world::{graves, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Rose Hill Cemetery, east end",
    evidence: &[
        Evidence {
            what: "The places, sizes and tones of the stones",
            known: Known::Measured,
            from: "The county's aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "The trees with their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_1_2018, flown to February 2020",
        },
        Evidence {
            what: "The shapes of the stones, by their outline, and their heights under trees",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-700.0, -640.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| all_stones().for_each(|stone| stone.draw(s)),
    ground: |_, _| {},
};

const CORNER: Vec2 = Vec2::new(-1379.75, -945.19);
const STONES: usize = 97;
const TREE_COUNT: usize = 111;
static BYTES: &[u8; STONES * graves::STONE + TREE_COUNT * graves::TREE] = include_bytes!("rose-hill-cemetery-east.bin");

fn all_stones() -> impl Iterator<Item = graves::Stone> {
    graves::stones(BYTES, CORNER, STONES)
}

#[test]
fn stones_and_trees_stand_off_the_drives_and_near_enough() {
    let home = map::tile_of(DETAIL.at);
    let places = all_stones()
        .map(|stone| (stone.at, -0.2))
        .chain(TREES.iter().map(|tree| (vec2(tree[0], tree[1]), 0.2)));
    let wrong: Vec<_> = places
        .filter(|&(p, margin)| map::on_way(p, margin) || (map::tile_of(p) - home).abs().max_element() > 1)
        .map(|(p, _)| p)
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

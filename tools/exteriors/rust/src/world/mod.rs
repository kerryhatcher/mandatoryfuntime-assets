//! Real places: a folder for each parcel, for the plaza, and for the streets between them. What is here was
//! modelled from photos, surveys and records. Everything else in the city is drawn from the map in `data/`.
//!
//! These are part of `city.rs`, so they can use its materials and its ways of drawing.

pub mod art;
#[path = "../../../../../shared/architecture/campus.rs"]
pub mod campus;
#[path = "../../../../../shared/architecture/shapes.rs"]
pub mod shapes;

#[path = "../../../../../shared/architecture/facade.rs"]
pub mod facade;

#[path = "../../../../../shared/architecture/home/mod.rs"]
pub mod home;

#[path = "../../../../../shared/landscape/graves.rs"]
pub mod graves;
#[path = "../../../../../shared/architecture/house.rs"]
pub mod house;

#[path = "../../../../../shared/architecture/kit.rs"]
pub mod kit;
#[path = "../../../../../shared/architecture/masonry.rs"]
pub mod masonry;

#[path = "../../../../../shared/architecture/firehouse.rs"]
pub mod firehouse;
pub mod furniture;
#[path = "../../../../../shared/landscape/lot.rs"]
pub mod lot;
#[path = "../../../../../shared/furniture/outdoor_seats.rs"]
pub mod outdoor_seats;
#[path = "../../../../../shared/furniture/park_equipment.rs"]
pub mod park_equipment;
#[path = "../../../../../shared/furniture/play_frame.rs"]
pub mod play_frame;
#[path = "../../../../../shared/landscape/outdoors.rs"]
pub mod outdoors;
pub mod outlines;
pub mod parcel;
#[path = "../../../../../shared/landscape/park.rs"]
pub mod park;
#[path = "../../../../../shared/landscape/poplar_parks.rs"]
pub mod poplar_parks;
// Measured lengths such as 3.14 m and 6.28 m are no circles.
#[allow(clippy::approx_constant)]
pub mod parcels;
pub mod pavements;
pub mod roadbeds;
#[path = "../../../../../shared/architecture/row.rs"]
pub mod row;
#[path = "../../../../../shared/architecture/runs.rs"]
pub mod runs;
#[path = "../../../../../shared/architecture/skin.rs"]
pub mod skin;
pub mod trackbeds;

#[path = "../../../../../shared/landscape/yard.rs"]
pub mod yard;
#[path = "../../../../../shared/utilities/survey_equipment.rs"]
pub mod survey_equipment;
use std::sync::LazyLock;

use glam::{IVec2, Vec2};

use super::{Building, bounds};
use crate::{
    batch::{contains, triangulate},
    map::{self, Kind, MAP, MapBuilding},
};
use parcel::{Detail, StreetFront};

/// Apply the site grading rules in survey order. Road and rail beds precede local corrections.
pub fn levelled(p: Vec2, natural: f32) -> f32 {
    let natural = pavements::level(p, natural);
    let natural = parcels::college_st_556::level(p, natural);
    let natural = parcels::five_star_stadium::level(p, natural);
    let natural = parcels::terminal_station::level(p, natural);
    let natural = parcels::orthogeorgia_park::level(p, natural);
    let natural = parcels::sikes_field::level(p, natural);
    let natural = parcels::mercer_tennis_center::level(p, natural);
    let natural = parcels::mercer_university_center::level(p, natural);
    let natural = parcels::mercer_practice_fields::level(p, natural);
    let natural = parcels::amerson_playground::level(p, natural);
    let natural = parcels::walnut_street_parking::level(p, natural);
    let natural = trackbeds::level(p, natural);
    let natural = roadbeds::level(p, natural);
    let natural = parcels::cotton_ave_420::level(p, natural);
    let natural = parcels::roberts_academy::level(p, natural);
    let natural = parcels::rosa_parks_square::level(p, natural);
    let natural = parcels::dt_walton_way_535::level(p, natural);
    let natural = parcels::porter_house::level(p, natural);
    let natural = parcels::levitt_house::level(p, natural);
    let natural = parcels::lustron_house::level(p, natural);
    let natural = parcels::villa_albicini::level(p, natural);
    let natural = parcels::ellamae_league_house::level(p, natural);
    let natural = parcels::joseph_league_house::level(p, natural);
    let natural = parcels::collins_odom_strickland_house::level(p, natural);
    let natural = parcels::cowles_cottage::level(p, natural);
    let natural = parcels::solomon_smith_martin_house::level(p, natural);
    let natural = parcels::munroe_goolsby_house::level(p, natural);
    let natural = parcels::walter_holt_house::level(p, natural);
    let natural = parcels::al_miller_schools::level(p, natural);
    let natural = parcels::georgia_industrial_home::level(p, natural);
    let natural = parcels::cherokee_brick::level(p, natural);
    let natural = parcels::railroad_overpass::level(p, natural);
    let natural = parcels::fort_hawkins::level(p, natural);
    let natural = parcels::ocmulgee_visitor_center::level(p, natural);
    let natural = parcels::ocmulgee_earth_lodge::level(p, natural);
    let natural = parcels::ocmulgee_temple_mounds::level(p, natural);
    let natural = parcels::ocmulgee_dunlap_house::level(p, natural);
    let natural = parcels::ocmulgee_southeast_mound::level(p, natural);
    let natural = parcels::ocmulgee_mcdougal_mound::level(p, natural);
    let natural = parcels::ocmulgee_lamar_mounds::level(p, natural);
    let natural = parcels::ocmulgee_cornfield_mound::level(p, natural);
    let natural = parcels::ocmulgee_trading_post::level(p, natural);
    let natural = parcels::bowden_golf_course::level(p, natural);
    natural
}

pub fn patches() -> impl Iterator<Item = &'static map::Patch> {
    static PATCHED: &[&map::Patch] = &[
        &parcels::ocmulgee_cornfield_mound::PATCH,
        &parcels::highland_hills_grounds::PATCH,
        &parcels::ocmulgee_trading_post::PATCH,
        &parcels::fire_station_3::PATCH,
        &parcels::fire_station_22::PATCH,
        &parcels::fire_training_center::PATCH,
    ];
    PATCHED.iter().copied().chain(&parcels::bowden_golf_course::PATCHES)
}

pub(in crate::city) fn buildings() -> impl Iterator<Item = &'static Building<'static>> {
    parcels::ALL.iter().flat_map(|parcel| parcel.buildings.iter().copied())
}

/// The street fronts seen in the county's photos.
pub fn fronts() -> impl Iterator<Item = &'static StreetFront> {
    parcels::ALL.iter().flat_map(|parcel| parcel.fronts)
}
pub fn details() -> impl Iterator<Item = &'static Detail> {
    parcels::ALL.iter().filter_map(|parcel| parcel.detail)
}

/// The models whose home is a tile: those of the buildings in it, and those on open ground there.
pub fn details_in(tile: IVec2) -> impl Iterator<Item = &'static Detail> {
    let built = MAP.tile(tile).buildings.iter().filter_map(detail_of);
    built.chain(details().filter(move |detail| detail.open_ground && map::tile_of(detail.at) == tile))
}

/// The rooms below the ground: the outline and floor of each.
pub fn cellars() -> &'static [(Vec<[f32; 2]>, f32)] {
    static CELLARS: LazyLock<Vec<(Vec<[f32; 2]>, f32)>> =
        LazyLock::new(|| details().flat_map(|detail| (detail.cellars)()).collect());
    &CELLARS
}

/// The model that takes the place of a building on the map, if there is one. A tower has none of its own:
/// see `is_replaced`.
pub fn detail_of(building: &MapBuilding) -> Option<&'static Detail> {
    let area = bounds(&building.outline);
    details().find(|detail| {
        !detail.open_ground
            && building.kind != Kind::Tower
            && in_box(&area, detail.at)
            && contains(&building.outline, detail.at)
    })
}

/// Whether a place is in a box. It is asked before `contains`, which takes longer.
fn in_box(&[x0, z0, x1, z1]: &[f32; 4], p: Vec2) -> bool {
    p.x >= x0 && p.x <= x1 && p.y >= z0 && p.y <= z1
}

/// Whether a building on the map is one of the further ones that a model of several buildings takes the place of.
fn is_also_replaced(building: &MapBuilding) -> bool {
    let area = bounds(&building.outline);
    building.kind != Kind::Tower
        && parcels::ALL
            .iter()
            .flat_map(|parcel| parcel.also)
            .any(|&at| in_box(&area, at) && contains(&building.outline, at))
}

/// The buildings on the map that a model takes the place of.
fn replaced() -> impl Iterator<Item = &'static MapBuilding> {
    static REPLACED: LazyLock<Vec<&MapBuilding>> = LazyLock::new(|| {
        MAP.buildings()
            .filter(|b| detail_of(b).is_some() || is_also_replaced(b))
            .collect()
    });
    REPLACED.iter().copied()
}

/// A place that is surely inside an outline, whatever its shape.
fn place_inside(outline: &[[f32; 2]]) -> Vec2 {
    let [a, b, c] = triangulate(outline)[0].map(|i| Vec2::from(outline[i]));
    (a + b + c) / 3.0
}

/// Whether `tower` stands on `building`. The map has the raised parts of a large roof as buildings of their own.
fn goes_with(tower: &MapBuilding, building: &MapBuilding) -> bool {
    tower.kind == Kind::Tower && contains(&building.outline, place_inside(&tower.outline))
}

/// Whether a model takes the place of a building on the map, or of the one under it. A building drawn by hand
/// takes the place of the map's building that it stands on.
pub fn is_replaced(building: &MapBuilding) -> bool {
    detail_of(building).is_some()
        || is_also_replaced(building)
        || replaced().any(|b| goes_with(building, b))
        || buildings().any(|b| contains(b.outline, place_inside(&building.outline)))
}

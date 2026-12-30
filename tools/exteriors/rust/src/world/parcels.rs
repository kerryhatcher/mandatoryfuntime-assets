//! Each recipe lives with the parcel it describes.
use super::parcel::Parcel;
macro_rules! recipes {
    ($($name:ident => $path:literal,)*) => {
        $(#[path = $path] pub mod $name;)*
        pub static ALL: &[&Parcel] = &[$(&$name::PARCEL),*];
        pub static NAMES: &[&str] = &[$(stringify!($name)),*];
    };
}

recipes! {
    christ_episcopal_church => "../../../../../parcels/us/ga/bibb/site-christ-episcopal-church/geometry/mod.rs",
    macon_railway_substation => "../../../../../parcels/us/ga/bibb/site-macon-railway-substation/geometry/mod.rs",
    sidney_lanier_cottage => "../../../../../parcels/us/ga/bibb/Q074-0516/geometry/mod.rs",
    college_st_685 => "../../../../../parcels/us/ga/bibb/Q073-0324/geometry/mod.rs",
    mule_barn_and_florist => "../../../../../parcels/us/ga/bibb/R073-0241/geometry/mod.rs",
    the_vault => "../../../../../parcels/us/ga/bibb/R073-0234/geometry/mod.rs",
    highland_hills_grounds => "../../../../../parcels/us/ga/bibb/site-highland-hills-grounds/geometry/mod.rs",
    st_joseph_church => "../../../../../parcels/us/ga/bibb/Q074-0489/geometry/mod.rs",
    rosa_parks_square => "../../../../../parcels/us/ga/bibb/site-rosa-parks-square/geometry/mod.rs",
    terminal_station => "../../../../../parcels/us/ga/bibb/R073-0399/geometry/mod.rs",
    five_star_stadium => "../../../../../parcels/us/ga/bibb/site-five-star-stadium/geometry/mod.rs",
    orthogeorgia_park => "../../../../../parcels/us/ga/bibb/site-orthogeorgia-park/geometry/mod.rs",
    sikes_field => "../../../../../parcels/us/ga/bibb/site-sikes-field/geometry/mod.rs",
    mercer_tennis_center => "../../../../../parcels/us/ga/bibb/site-mercer-tennis-center/geometry/mod.rs",
    mercer_university_center => "../../../../../parcels/us/ga/bibb/site-mercer-university-center/geometry/mod.rs",
    mercer_practice_fields => "../../../../../parcels/us/ga/bibb/site-mercer-practice-fields/geometry/mod.rs",
    amerson_playground => "../../../../../parcels/us/ga/bibb/site-amerson-playground/geometry/mod.rs",
    walnut_street_parking => "../../../../../parcels/us/ga/bibb/site-walnut-street-parking/geometry/mod.rs",
    fire_station_3 => "../../../../../parcels/us/ga/bibb/site-fire-station-3/geometry/mod.rs",
    fire_station_22 => "../../../../../parcels/us/ga/bibb/W070-0061/geometry/mod.rs",
    fire_training_center => "../../../../../parcels/us/ga/bibb/O120-0100/geometry/mod.rs",
    cherry_st_596 => "../../../../../parcels/us/ga/bibb/R073-0360/geometry/mod.rs",
    first_presbyterian_church => "../../../../../parcels/us/ga/bibb/Q074-0171/geometry/mod.rs",
    dt_walton_way_535 => "../../../../../parcels/us/ga/bibb/site-dt-walton-way-535/geometry/mod.rs",
    porter_house => "../../../../../parcels/us/ga/bibb/L054-0063/geometry/mod.rs",
    levitt_house => "../../../../../parcels/us/ga/bibb/N062-0065/geometry/mod.rs",
    lustron_house => "../../../../../parcels/us/ga/bibb/N072-0368/geometry/mod.rs",
    villa_albicini => "../../../../../parcels/us/ga/bibb/L054-0024/geometry/mod.rs",
    ellamae_league_house => "../../../../../parcels/us/ga/bibb/Q062-0010/geometry/mod.rs",
    joseph_league_house => "../../../../../parcels/us/ga/bibb/Q054-0034/geometry/mod.rs",
    collins_odom_strickland_house => "../../../../../parcels/us/ga/bibb/Q083-0756/geometry/mod.rs",
    cowles_cottage => "../../../../../parcels/us/ga/bibb/M053-0030/geometry/mod.rs",
    solomon_smith_martin_house => "../../../../../parcels/us/ga/bibb/O072-0132/geometry/mod.rs",
    munroe_goolsby_house => "../../../../../parcels/us/ga/bibb/P071-0390/geometry/mod.rs",
    walter_holt_house => "../../../../../parcels/us/ga/bibb/N063-0113/geometry/mod.rs",
    al_miller_schools => "../../../../../parcels/us/ga/bibb/P081-0027/geometry/mod.rs",
    georgia_industrial_home => "../../../../../parcels/us/ga/bibb/L072-0006/geometry/mod.rs",
    cherokee_brick => "../../../../../parcels/us/ga/bibb/Q094-0001/geometry/mod.rs",
    railroad_overpass => "../../../../../parcels/us/ga/bibb/S072-0172/geometry/mod.rs",
    fort_hawkins => "../../../../../parcels/us/ga/bibb/S071-0657/geometry/mod.rs",
    ocmulgee_visitor_center => "../../../../../parcels/us/ga/bibb/site-ocmulgee-visitor-center/geometry/mod.rs",
    ocmulgee_earth_lodge => "../../../../../parcels/us/ga/bibb/site-ocmulgee-earth-lodge/geometry/mod.rs",
    ocmulgee_temple_mounds => "../../../../../parcels/us/ga/bibb/site-ocmulgee-temple-mounds/geometry/mod.rs",
    ocmulgee_dunlap_house => "../../../../../parcels/us/ga/bibb/site-ocmulgee-dunlap-house/geometry/mod.rs",
    ocmulgee_southeast_mound => "../../../../../parcels/us/ga/bibb/site-ocmulgee-southeast-mound/geometry/mod.rs",
    ocmulgee_mcdougal_mound => "../../../../../parcels/us/ga/bibb/site-ocmulgee-mcdougal-mound/geometry/mod.rs",
    ocmulgee_lamar_mounds => "../../../../../parcels/us/ga/bibb/site-ocmulgee-lamar-mounds/geometry/mod.rs",
    ocmulgee_cornfield_mound => "../../../../../parcels/us/ga/bibb/site-ocmulgee-cornfield-mound/geometry/mod.rs",
    ocmulgee_trading_post => "../../../../../parcels/us/ga/bibb/site-ocmulgee-trading-post/geometry/mod.rs",
    bowden_golf_course => "../../../../../parcels/us/ga/bibb/site-bowden-golf-course/geometry/mod.rs",
    roberts_academy => "../../../../../parcels/us/ga/bibb/site-roberts-academy/geometry/mod.rs",
    cotton_ave_420 => "../../../../../parcels/us/ga/bibb/Q074-0385/geometry/mod.rs",
}

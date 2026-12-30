//! The main floor behind the rotunda: the corridor and the rest rooms, the waiting room, the lobby at the terrace, the museum hall, the
//! theater, the shop and the offices, with the two stairs down.

use super::*;

/// Where the inner walls end, over the ceilings.
const TOP: f32 = 12.03;
const HIGH: f32 = 13.4;

pub fn runs() -> Vec<Run> {
    let inner = |a, b| Wall2::inner(a, b, MAIN, TOP);
    let tall = |a, b| Wall2 {
        thick: 0.2,
        ..Wall2::inner(a, b, MAIN, HIGH)
    };
    vec![
        inner([-22.1, 1.6], [-7.42, 1.6])
            .door(-20.9, MAIN, "ocmulgee_supply", "Supply closet door")
            .door(-18.95, MAIN, "ocmulgee_electric", "Closet door")
            .door(-17.4, MAIN, "ocmulgee_men", "Men's restroom door")
            .door(-13.4, MAIN, "ocmulgee_janitor", "Janitor's closet door")
            .door(-9.0, MAIN, "ocmulgee_women", "Women's restroom door")
            .run(),
        inner([-19.75, 1.74], [-19.75, 3.5]).run(),
        inner([-18.11, 1.74], [-18.11, 7.05]).run(),
        inner([-14.1, 1.74], [-14.1, 7.05]).run(),
        inner([-12.56, 1.74], [-12.56, 7.05]).run(),
        inner([-7.3, 1.74], [-7.3, 7.05]).run(),
        inner([-14.05, -1.5], [-19.85, -1.5])
            .door(-18.83, MAIN, "ocmulgee_stairs", "Stairs door")
            .run(),
        inner([-19.85, -1.64], [-19.85, -7.05]).run(),
        inner([-17.81, -6.91], [-17.81, -1.64]).run(),
        inner([-19.71, -7.05], [-17.81, -7.05]).run(),
        inner([-15.65, -7.05], [-15.65, -12.25])
            .open(-9.7, 1.95, MAIN, 2.15)
            .window(-8.35, 0.7, MAIN + 0.9, 1)
            .window(-11.05, 0.7, MAIN + 0.9, 1)
            .run(),
        inner([-14.05, -12.25], [-22.1, -12.25])
            .door(-21.2, MAIN, "ocmulgee_offices", "Office door")
            .run(),
        tall([-22.1, -13.0], [-22.1, 3.15])
            .open(-9.4, 1.9, MAIN, 2.15)
            .open(0.05, 2.1, MAIN, 2.3)
            .run(),
        tall([-22.3, -6.25], [-37.05, -6.25]).run(),
        tall([-33.65, -12.12], [-33.65, -6.45])
            .door(-11.2, MAIN, "ocmulgee_control", "Control room door")
            .run(),
        inner([-19.9, -23.0], [-19.9, -12.39])
            .door(-15.3, MAIN, "ocmulgee_office_east", "Office door")
            .run(),
        inner([-22.15, -18.11], [-22.15, -13.0])
            .open(-14.05, 1.3, MAIN, 2.12)
            .run(),
        inner([-22.29, -16.2], [-26.0, -16.2]).run(),
        inner([-26.0, -18.25], [-20.05, -18.25])
            .door(-24.6, MAIN, "ocmulgee_office_toilet", "Toilet door")
            .door(-21.1, MAIN, "ocmulgee_office_west", "Office door")
            .run(),
    ]
}

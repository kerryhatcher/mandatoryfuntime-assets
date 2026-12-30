//! The floor of the staff: stores under the terrace, the rangers' offices, a library, the machines, the garage, and the halls between
//! them.

use super::*;

const TOP: f32 = SPLIT - 0.01;
const CLAY: Ink = C(0xc08a5c);

pub fn runs() -> Vec<Run> {
    let wall = |a, b| Wall2::inner(a, b, LOW, TOP);
    let clay = |a, b| Wall2 {
        sides: [within(CLAY, LOW); 2],
        ..Wall2::inner(a, b, LOW, TOP)
    };
    vec![
        // Between the halls and the offices.
        Wall2 {
            thick: 0.2,
            ..wall([-19.8, -23.0], [-19.8, 7.05])
        }
        .door(-15.6, LOW, "ocmulgee_low_office", "Office door")
        .door(-11.4, LOW, "ocmulgee_low_office_north", "Office door")
        .open(-8.35, 1.5, LOW, 2.1)
        .open(0.17, 1.5, LOW, 2.1)
        .run(),
        wall([-19.8, -14.15], [-14.05, -14.15]).run(),
        wall([-19.8, -19.05], [-14.05, -19.05])
            .door(-17.0, LOW, "ocmulgee_chief", "Superintendent's door")
            .run(),
        wall([-19.8, -9.35], [-14.05, -9.35]).run(),
        wall([-13.56, -9.4], [-13.56, -7.2])
            .door(-8.3, LOW, "ocmulgee_rangers", "Rangers' office door")
            .run(),
        wall([-17.81, -7.2], [-7.4, -7.2])
            .door(-15.6, LOW, "ocmulgee_library_south", "Library door")
            .run(),
        wall([-17.81, -7.2], [-17.81, -1.24]).run(),
        wall([-7.6, -1.1], [-19.8, -1.1])
            .door(-9.5, LOW, "ocmulgee_library", "Library door")
            .run(),
        wall([-19.8, 1.45], [-7.6, 1.45])
            .door(-17.6, LOW, "ocmulgee_break", "Break room door")
            .door(-11.0, LOW, "ocmulgee_machines", "Mechanical room door")
            .run(),
        clay([-14.16, 1.59], [-14.16, 7.05]).run(),
        wall([-7.6, 7.05], [-7.6, -7.2]).open(0.17, 1.3, LOW, 2.1).run(),
        wall([-2.6, -7.3], [-2.6, -12.95])
            .door(-10.0, LOW, "ocmulgee_graphics", "Graphics room door")
            .run(),
        wall([3.05, -7.6], [3.05, -12.0])
            .door(-9.9, LOW, "ocmulgee_store_south", "Artifact storage door")
            .run(),
        wall([3.3, 7.35], [3.3, 11.95]).run(),
        // The halls, the garage and what is between them.
        Wall2 {
            thick: 0.16,
            ..wall([-22.15, -13.0], [-22.15, 3.15])
        }
        .open(-7.95, 1.4, LOW, 2.1)
        .door(-4.6, LOW, "ocmulgee_store", "Storage door")
        .door(0.4, LOW, "ocmulgee_middle", "Office door")
        .run(),
        wall([-22.29, -16.2], [-26.0, -16.2]).run(),
        wall([-26.0, -19.05], [-20.0, -19.05])
            .door(-21.2, LOW, "ocmulgee_archeology", "Archeology office door")
            .run(),
        wall([-36.95, -6.5], [-22.31, -6.5])
            .door(-31.7, LOW, "ocmulgee_garage", "Garage door")
            .door(-35.0, LOW, "ocmulgee_fire", "Fire cache door")
            .run(),
        wall([-22.31, -9.3], [-36.2, -9.3])
            .door(-23.6, LOW, "ocmulgee_staff_women", "Staff restroom door")
            .door(-30.4, LOW, "ocmulgee_staff_men", "Staff restroom door")
            .run(),
        wall([-33.0, -9.3], [-33.0, -6.64]).run(),
        wall([-28.66, -12.95], [-28.66, -9.44]).run(),
        wall([-30.55, -1.7], [-22.31, -1.7]).run(),
        wall([-30.69, 3.1], [-30.69, -6.5])
            .door(0.4, LOW, "ocmulgee_middle_west", "Office door")
            .door(-4.2, LOW, "ocmulgee_store_west", "Storage door")
            .run(),
        clay([-29.85, 13.15], [-19.75, 13.15])
            .door(-24.0, LOW, "ocmulgee_records", "Storage door")
            .run(),
    ]
}

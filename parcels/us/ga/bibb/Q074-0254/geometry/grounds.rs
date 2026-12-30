//! What is round the house: a green garden behind the house with a brick yard at its side, and trees.

use crate::city::{Mat, world::home::*};

/// In a frame that is square to the map: `u` is x and `v` is -z. Trees and the lot are on the map itself.
pub static GROUNDS: Home = Home {
    at: [0.0, 0.0, 0.0],
    floor: 35.45,
    yard: Yard {
        paved: &[(
            Mat::RedPaver,
            &[[-876.6, -231.6], [-872.6, -230.4], [-870.8, -236.0], [-874.8, -237.6]],
        )],
        paths: &[],
        hedges: &[],
        fences: &[],
        lot: &[
            [-862.5, 259.5],
            [-875.1, 213.3],
            [-901.1, 231.7],
            [-885.6, 259.3],
            [-892.6, 261.7],
            [-890.6, 266.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

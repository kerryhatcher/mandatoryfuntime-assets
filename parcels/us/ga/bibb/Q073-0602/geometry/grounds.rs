//! What is round the house: a swimming pool with a brick edge, brick walks over the lawn, a drive behind the house, and trees.

use crate::city::{Mat, world::home::*};

/// In a frame that is square to the map: `u` is x and `v` is -z. Trees and the lot are on the map itself.
pub static GROUNDS: Home = Home {
    at: [0.0, 0.0, 0.0],
    floor: 40.44,
    yard: Yard {
        paved: &[
            (
                Mat::RedPaver,
                &[
                    [-924.6, -178.0],
                    [-916.4, -177.8],
                    [-915.4, -191.6],
                    [-919.4, -192.0],
                    [-926.2, -187.8],
                ],
            ),
            (
                Mat::Concrete,
                &[[-957.0, -177.8], [-920.6, -168.8], [-919.2, -174.6], [-956.0, -182.6]],
            ),
        ],
        beds: &[],
        paths: &[
            (
                Mat::RedPaver,
                &[
                    [-956.0, -218.4],
                    [-944.0, -213.6],
                    [-932.0, -210.2],
                    [-920.0, -208.0],
                    [-912.0, -205.6],
                ],
                1.5,
            ),
            (Mat::Concrete, &[[-931.6, -201.4], [-930.6, -210.0]], 1.5),
        ],
        hedges: &[],
        fences: &[],
        lot: &[[-918.4, 167.2], [-970.0, 181.1], [-952.9, 242.3], [-905.4, 209.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

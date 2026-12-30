//! What is round the house: a tennis court, a paved yard behind the house, a brick walk, lawn and trees.

use crate::city::{Mat, world::home::*};

/// In a frame that is square to the map: `u` is x and `v` is -z. Trees and the lot are on the map itself.
pub static GROUNDS: Home = Home {
    at: [0.0, 0.0, 0.0],
    floor: 40.15,
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[[-906.0, -135.0], [-882.0, -130.6], [-879.4, -139.2], [-903.2, -146.2]],
            ),
            (
                Mat::Asphalt,
                &[
                    [-914.0, -148.6],
                    [-886.0, -147.0],
                    [-884.6, -156.4],
                    [-898.0, -159.6],
                    [-914.0, -158.4],
                ],
            ),
        ],
        paths: &[
            (
                Mat::RedPaver,
                &[[-888.6, -182.6], [-886.2, -192.0], [-884.2, -199.6]],
                1.6,
            ),
            (Mat::WhitePaint, &[[-903.75, -135.97], [-883.61, -132.01]], 0.06),
            (Mat::WhitePaint, &[[-883.61, -132.01], [-881.61, -138.7]], 0.06),
            (Mat::WhitePaint, &[[-881.61, -138.7], [-901.63, -144.32]], 0.06),
            (Mat::WhitePaint, &[[-901.63, -144.32], [-903.75, -135.97]], 0.06),
            (Mat::WhitePaint, &[[-893.68, -133.99], [-891.62, -141.51]], 0.06),
            (Mat::WhitePaint, &[[-898.72, -134.98], [-896.62, -142.91]], 0.06),
            (Mat::WhitePaint, &[[-888.64, -133.0], [-886.62, -140.1]], 0.06),
        ],
        hedges: &[],
        fences: &[
            (&[[-906.6, -134.2], [-881.6, -129.8]], 2.6, Fence::Mesh),
            (&[[-878.6, -139.4], [-903.0, -147.0]], 2.6, Fence::Mesh),
        ],
        lot: &[
            [-919.2, 121.6],
            [-926.4, 123.8],
            [-920.3, 145.7],
            [-924.7, 146.8],
            [-905.4, 209.5],
            [-862.0, 179.4],
            [-878.4, 124.4],
            [-911.0, 133.4],
            [-912.4, 128.6],
            [-915.5, 129.4],
            [-917.2, 128.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

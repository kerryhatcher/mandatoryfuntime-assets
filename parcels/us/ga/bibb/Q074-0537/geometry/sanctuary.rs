//! The gallery is documented. Its depth, stairs and all seating positions are inferred.
use super::*;

pub(super) static INSIDE: Envelope = Envelope {
    name: "forsyth_st_887",
    trim: C(0xece3cf),
    storeys: &[[0.0, 3.67], [3.94, 8.6]],
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 6.51, 6.25],
        },
        Section {
            level: 0,
            plan: [6.51, 1.98, 16.46, 6.25],
        },
        Section {
            level: 0,
            plan: [1.0, 6.25, 19.62, 29.2],
        },
        Section {
            level: 1,
            plan: [6.51, 1.98, 16.46, 6.25],
        },
        Section {
            level: 1,
            plan: [1.0, 6.25, 19.62, 29.2],
        },
    ],
};

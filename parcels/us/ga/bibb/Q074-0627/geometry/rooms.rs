//! Lobby, foyer, stairs, gallery and lounge, and all walls that are felt.

use super::*;

/// The openings of the hall's door and the lounge's: half their widths.
const HALL_DOOR: f32 = 1.2;
const LOUNGE_DOOR: f32 = 0.9;

pub fn doors() -> [Door; 6] {
    let leaf = |id, label, u: f32, y: f32, v: f32, way: f32, inward: f32, width: f32, mat, panes| Door {
        id,
        label,
        hinge: SITE.p3(u, y, v),
        along: SITE.0.u * way,
        into: SITE.0.v * inward,
        width,
        height: 2.2,
        mat,
        panes,
        open: false,
    };
    [
        leaf(
            "shrine_w",
            "Shrine temple",
            MIDDLE - 0.775,
            LOBBY,
            0.2,
            1.0,
            1.0,
            0.77,
            Mat::PaintGrey,
            1,
        ),
        leaf(
            "shrine_e",
            "Shrine temple",
            MIDDLE + 0.775,
            LOBBY,
            0.2,
            -1.0,
            1.0,
            0.77,
            Mat::PaintGrey,
            1,
        ),
        leaf(
            "shrine_hall_w",
            "The hall",
            MIDDLE - HALL_DOOR + 0.035,
            HALL,
            17.5,
            1.0,
            1.0,
            HALL_DOOR - 0.04,
            Mat::Maroon,
            0,
        ),
        leaf(
            "shrine_hall_e",
            "The hall",
            MIDDLE + HALL_DOOR - 0.035,
            HALL,
            17.5,
            -1.0,
            1.0,
            HALL_DOOR - 0.04,
            Mat::Maroon,
            0,
        ),
        leaf(
            "shrine_lounge_w",
            "Lounge",
            MIDDLE - LOUNGE_DOOR + 0.035,
            GALLERY,
            14.3,
            1.0,
            -1.0,
            LOUNGE_DOOR - 0.04,
            Mat::BrownShingle,
            0,
        ),
        leaf(
            "shrine_lounge_e",
            "Lounge",
            MIDDLE + LOUNGE_DOOR - 0.035,
            GALLERY,
            14.3,
            -1.0,
            -1.0,
            LOUNGE_DOOR - 0.04,
            Mat::BrownShingle,
            0,
        ),
    ]
}

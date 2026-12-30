//! Every building of the plant and of the mine: where it is, its roof, its walls and its openings. All sizes and roofs are measured.

use super::{shed::*, *};

const DOOR: Ink = C(0x6d7278);
const PANE: Ink = C(0x2c343d);
const SHUT: Ink = C(0x8d8f8c);
const BLUE: Ink = C(0x4d5f73);

/// The floors of Plants 1 and 2 and of Plant 3.
pub const LOW: f32 = -1.7;
pub const THIRD: f32 = -2.5;
/// The floor of the garage.
pub const YARD: f32 = -1.62;

#[rustfmt::skip]
pub static SHEDS: [Shed; 58] = [
    // Plants 1 and 2: three broad gables side by side, the hall at the north and what leans on them.
    Shed { r: [34.5, 5.0, 108.5, 30.0], roof: &[[5.0, 6.6], [17.5, 7.65], [30.0, 6.7]], open: true, brick: -0.6, walls: [true, false, false, false], inks: WHITE, holes: &[(FRONT, [80.5, 86.0], [LOW, 2.4])],
        marks: &[(FRONT, [38.0, 41.0], [2.4, 3.6], PANE), (FRONT, [46.0, 49.0], [2.4, 3.6], PANE)], ..PLAIN },
    Shed { r: [-15.5, 30.0, 108.5, 64.0], roof: &[[30.0, 6.7], [47.0, 8.75], [64.0, 6.5]], open: true, brick: 2.2, walls: [false, false, true, false], holes: &[(LEFT, [38.0, 42.5], [LOW, 2.6])],
        marks: &[(LEFT, [46.0, 49.0], [0.4, 1.6], PANE), (LEFT, [53.0, 56.0], [0.4, 1.6], PANE)], ..PLAIN },
    Shed { r: [-14.5, 64.0, 108.5, 106.0], roof: &[[64.0, 6.5], [81.0, 8.6], [106.0, 5.75]], open: true, brick: 2.2, walls: [false, true, true, true], inks: RUST,
        holes: &[(LEFT, [95.0, 101.0], [LOW, 2.9]), (BACK, [-8.0, -4.0], [LOW, 1.4]), (BACK, [22.0, 27.0], [LOW, 1.4]), (BACK, [33.0, 108.5], [LOW, 5.75]), (RIGHT, [64.0, 80.5], [LOW, 6.4]), (RIGHT, [95.0, 101.0], [LOW, 2.9])],
        marks: &[(LEFT, [70.0, 73.0], [0.4, 1.6], PANE), (LEFT, [77.0, 80.0], [0.4, 1.6], PANE)], ..PLAIN },
    Shed { r: [33.0, 106.0, 108.5, 135.5], roof: &[[106.0, 5.75], [120.5, 6.85], [135.5, 5.8]], open: true, brick: 0.4, walls: [false, true, true, true], inks: RUST,
        holes: &[(LEFT, [108.0, 113.0], [LOW, 1.9]), (BACK, [52.0, 57.0], [LOW, 2.6]), (RIGHT, [112.0, 117.0], [LOW, 2.6])], marks: &[(BACK, [66.0, 69.5], [LOW, 1.6], DOOR), (BACK, [84.0, 87.5], [LOW, 1.6], DOOR)], ..PLAIN },
    Shed { r: [-14.5, 106.0, 33.0, 119.5], roof: &[[106.0, 3.7], [119.5, 2.3]], open: true, brick: -0.4, walls: [false, true, true, false], holes: &[(LEFT, [109.0, 113.0], [LOW, 1.4])], ..PLAIN },
    // The old end of the plant, whose brick walls stand inside the steel.
    Shed { r: [-7.0, -2.0, 34.5, 30.0], roof: &[[-2.0, 8.5], [14.0, 13.7], [30.0, 8.6]], open: true, brick: 5.2, inks: Inks { brick: OLD, ..WHITE },
        holes: &[(BACK, [-1.0, 0.6], [LOW, 1.0]), (BACK, [6.0, 10.0], [LOW, 1.7]), (BACK, [20.0, 22.0], [LOW, 1.0]), (LEFT, [19.0, 21.4], [LOW, 0.9]), (RIGHT, [12.0, 19.0], [LOW, 3.4])],
        marks: &[(FRONT, [2.0, 4.0], [5.6, 7.0], PANE), (LEFT, [8.0, 10.0], [5.6, 7.4], PANE), (LEFT, [17.0, 19.0], [5.6, 7.4], PANE)], ..PLAIN },
    Shed { r: [-15.5, 14.0, -7.0, 30.0], roof: &[[14.0, 3.0], [30.0, 5.0]], open: true, brick: 2.4, walls: [true, false, true, false], inks: DARK, ..PLAIN },
    // The two tall halls at the east.
    Shed { r: [108.5, 5.0, 146.5, 42.0], roof: &[[5.0, 8.3], [23.5, 9.8], [42.0, 8.3]], open: true, foot: -4.4, brick: 0.2, inks: TAUPE,
        holes: &[(LEFT, [5.0, 42.0], [LOW, 6.6]), (RIGHT, [12.0, 17.0], [LOW, 3.0]), (RIGHT, [28.0, 33.0], [LOW, 3.0]), (BACK, [108.5, 141.0], [LOW, 8.2])], ..PLAIN },
    Shed { r: [108.5, 42.0, 141.0, 80.5], roof: &[[42.0, 8.7], [61.0, 10.3], [80.5, 8.7]], open: true, foot: -4.4, brick: 0.2, walls: [false, true, true, true], inks: TAUPE,
        holes: &[(LEFT, [42.0, 80.5], [LOW, 6.4]), (RIGHT, [50.0, 55.0], [LOW, 3.0]), (RIGHT, [66.0, 71.0], [LOW, 3.0]), (BACK, [121.0, 126.0], [LOW, 3.0])], ..PLAIN },
    // The wing towards the car park, its tower and the open dock.
    Shed { r: [0.0, -12.0, 24.5, -2.0], roof: &[[-12.0, 3.9], [-2.0, 4.7]], foot: -1.0, brick: 3.2, inks: DARK, marks: &[(FRONT, [2.5, 3.6], [0.9, 3.0], DOOR), (FRONT, [6.0, 8.0], [1.9, 3.0], PANE)], ..PLAIN },
    Shed { r: [13.0, -21.5, 24.5, -14.0], roof: &[[-21.5, 9.4], [-14.0, 9.4]], foot: -1.0, brick: 1.0, inks: TAUPE, marks: &[(FRONT, [16.0, 19.0], [0.9, 3.6], DOOR)], ..PLAIN },
    Shed { r: [24.5, -44.0, 34.5, -2.0], along: false, roof: &[[24.5, 4.4], [34.5, 4.95]], brick: 3.0, inks: TAUPE,
        marks: &[(RIGHT, [-41.0, -37.0], [-1.6, 1.8], DOOR), (RIGHT, [-33.0, -31.9], [-1.6, 0.6], DOOR), (RIGHT, [-29.0, -26.0], [0.2, 1.6], PANE), (LEFT, [-38.0, -35.0], [2.2, 3.6], PANE), (LEFT, [-31.0, -28.0], [2.2, 3.6], PANE)], ..PLAIN },
    Shed { r: [34.5, -19.5, 79.5, -0.5], roof: &[[-19.5, 4.6], [-10.0, 5.25], [-0.5, 4.6]], open: true, brick: -9.0, walls: [true, true, false, true], inks: TAUPE,
        holes: &[(FRONT, [35.0, 43.0], [LOW, 2.6]), (FRONT, [43.4, 51.8], [LOW, 2.6]), (FRONT, [52.2, 60.6], [LOW, 2.6]), (FRONT, [61.0, 69.4], [LOW, 2.6]), (FRONT, [69.8, 78.9], [LOW, 2.6]), (RIGHT, [-15.0, -8.0], [LOW, 2.6])], ..PLAIN },
    Shed { r: [87.5, -6.0, 108.5, 2.0], roof: &[[-6.0, 3.3], [2.0, 3.8]], brick: -9.0, inks: TAUPE, marks: &[(FRONT, [90.0, 95.0], [-2.1, 1.4], DOOR)], ..PLAIN },
    // The dust house, and the roof of the vent.
    Shed { r: [-12.0, 122.0, -1.0, 139.5], roof: &[[122.0, 10.95], [139.5, 10.95]], brick: -1.2, inks: WHITE, marks: &[(LEFT, [128.0, 132.0], [-2.1, 1.8], DOOR)], ..PLAIN },
    Shed { r: [22.8, 84.8, 27.8, 89.8], roof: &[[84.8, 17.0], [89.8, 18.2]], foot: 7.4, brick: -9.0, inks: WHITE, marks: &[(FRONT, [23.4, 27.2], [13.2, 16.2], PANE), (LEFT, [85.4, 89.2], [13.2, 16.2], PANE)], ..PLAIN },
    // Plant 3: a hall under a barrel between two slopes, a high shed behind it, and the long wing of the kilns.
    Shed { site: 1, r: [3.0, 2.0, 48.0, 19.5], roof: &[[2.0, 5.0], [19.5, 6.0]], open: true, foot: -4.5, brick: 3.4, walls: [true, false, true, false], ..PLAIN },
    Shed { site: 1, r: [3.0, 19.5, 48.0, 33.5], roof: &[[19.5, 7.3], [21.5, 8.1], [24.0, 8.75], [26.5, 8.95], [29.0, 8.75], [31.5, 8.1], [33.5, 7.3]], open: true, foot: -4.5, brick: 3.4, walls: [true, true, true, true],
        holes: &[(FRONT, [3.0, 48.0], [THIRD, 5.95]), (BACK, [3.0, 48.0], [THIRD, 5.9]), (RIGHT, [19.5, 33.5], [THIRD, 7.2])],
        marks: &[(FRONT, [5.0, 14.0], [6.4, 7.1], PANE), (FRONT, [18.0, 27.0], [6.4, 7.1], PANE), (FRONT, [32.0, 41.0], [6.4, 7.1], PANE), (BACK, [5.0, 14.0], [6.4, 7.1], PANE), (BACK, [18.0, 27.0], [6.4, 7.1], PANE), (BACK, [32.0, 41.0], [6.4, 7.1], PANE)], ..PLAIN },
    Shed { site: 1, r: [3.0, 33.5, 48.0, 50.5], roof: &[[33.5, 5.95], [50.5, 5.0]], open: true, foot: -4.5, brick: 3.4, walls: [false, true, true, false], holes: &[(BACK, [38.0, 43.0], [THIRD, 1.8])], ..PLAIN },
    Shed { site: 1, r: [48.0, 2.0, 97.0, 51.5], along: false, roof: &[[48.0, 8.6], [97.0, 4.9]], open: true, foot: -4.5, brick: 2.0, inks: WHITE,
        holes: &[(LEFT, [2.0, 19.5], [THIRD, 4.9]), (LEFT, [19.5, 33.5], [THIRD, 7.2]), (LEFT, [33.5, 50.5], [THIRD, 4.9]), (BACK, [51.0, 96.5], [THIRD, 3.5]), (RIGHT, [7.0, 45.0], [THIRD, 4.8]), (FRONT, [80.0, 85.0], [THIRD, 1.6])],
        marks: &[(FRONT, [53.0, 57.0], [-0.4, 1.4], PANE), (FRONT, [62.0, 66.0], [-0.4, 1.4], PANE), (FRONT, [71.0, 75.0], [-0.4, 1.4], PANE)], ..PLAIN },
    Shed { site: 1, r: [97.0, 7.0, 118.0, 45.0], along: false, roof: &[[97.0, 4.9], [118.0, 2.0]], open: true, foot: -5.5, brick: -9.0, walls: [true, true, false, true], inks: TAUPE,
        marks: &[(RIGHT, [12.0, 16.0], [-2.5, 0.9], DOOR), (RIGHT, [21.0, 25.0], [-2.5, 0.9], DOOR), (RIGHT, [30.0, 34.0], [-2.5, 0.9], DOOR)], ..PLAIN },
    Shed { site: 1, r: [51.0, 51.5, 74.0, 137.0], along: false, roof: &[[51.0, 3.6], [74.0, 5.5]], open: true, foot: -4.5, brick: 2.6, walls: [false, true, true, false],
        holes: &[(LEFT, [92.0, 98.0], [THIRD, 1.6]), (LEFT, [104.0, 110.0], [THIRD, 1.6]), (LEFT, [116.0, 122.0], [THIRD, 1.6])],
        marks: &[(LEFT, [125.0, 126.6], [-0.6, 1.2], PANE), (LEFT, [129.0, 130.6], [-0.6, 1.2], PANE), (LEFT, [133.0, 134.6], [-0.6, 1.2], PANE)], ..PLAIN },
    Shed { site: 1, r: [74.0, 51.5, 85.5, 137.0], along: false, roof: &[[74.0, 7.0], [76.0, 7.5], [79.7, 7.85], [83.5, 7.5], [85.5, 7.0]], open: true, foot: -4.5, brick: 2.6,
        holes: &[(FRONT, [74.0, 85.5], [THIRD, 5.5]), (BACK, [77.5, 82.5], [THIRD, 1.4]), (LEFT, [51.5, 137.0], [THIRD, 5.4]), (RIGHT, [51.5, 137.0], [THIRD, 5.5])],
        marks: &[(LEFT, [60.0, 75.0], [5.9, 6.6], PANE), (LEFT, [85.0, 100.0], [5.9, 6.6], PANE), (LEFT, [110.0, 125.0], [5.9, 6.6], PANE), (RIGHT, [60.0, 75.0], [5.9, 6.6], PANE), (RIGHT, [85.0, 100.0], [5.9, 6.6], PANE), (RIGHT, [110.0, 125.0], [5.9, 6.6], PANE)], ..PLAIN },
    Shed { site: 1, r: [85.5, 51.5, 96.5, 137.0], along: false, roof: &[[85.5, 5.6], [96.5, 4.7]], open: true, foot: -4.5, brick: 2.6, walls: [false, true, false, true], holes: &[(RIGHT, [100.0, 105.0], [THIRD, 1.6]), (RIGHT, [118.0, 123.0], [THIRD, 1.6])], ..PLAIN },
    Shed { site: 1, r: [53.0, 137.0, 100.0, 152.0], roof: &[[137.0, 4.0], [152.0, 2.3]], open: true, foot: 1.6, brick: -9.0, walls: [false, true, true, true], inks: DARK, holes: &[], ..PLAIN },
    Shed { site: 1, r: [47.0, 52.0, 51.0, 89.0], along: false, roof: &[[47.0, 1.2], [51.0, 1.7]], foot: -3.4, brick: -9.0, inks: RUST, marks: &[(LEFT, [58.0, 62.0], [-2.5, 0.4], DOOR), (LEFT, [68.0, 72.0], [-2.5, 0.4], DOOR), (LEFT, [80.0, 84.0], [-2.5, 0.4], DOOR)], ..PLAIN },
    Shed { site: 1, r: [3.0, -9.0, 27.0, 2.0], roof: &[[-9.0, 2.6], [2.0, 3.8]], foot: -4.0, brick: 0.4, marks: &[(FRONT, [5.0, 6.2], [-1.0, 1.1], DOOR), (FRONT, [9.0, 13.0], [0.6, 1.6], PANE)], ..PLAIN },
    Shed { site: 1, r: [27.0, -5.0, 38.0, 2.0], roof: &[[-5.0, 3.3], [2.0, 3.9]], foot: -4.0, brick: 0.4, marks: &[(FRONT, [30.0, 34.0], [-2.4, 1.0], DOOR)], ..PLAIN },
    Shed { site: 1, r: [19.0, -8.9, 24.0, 1.0], roof: &[[-9.0, 6.4], [1.0, 6.8]], foot: 2.2, brick: -9.0, inks: WHITE, ..PLAIN },
    Shed { site: 1, r: [-2.5, 2.0, 3.0, 15.0], along: false, roof: &[[-2.5, 8.6], [3.0, 9.0]], foot: -3.0, brick: -9.0, inks: DARK, marks: &[(LEFT, [6.0, 9.0], [0.0, 2.6], DOOR)], ..PLAIN },
    Shed { site: 1, r: [97.0, 2.5, 105.0, 7.0], roof: &[[2.5, 1.0], [7.0, 1.7]], foot: -4.8, brick: -9.0, ..PLAIN },
    // The shops and stores west of it.
    Shed { site: 1, r: [36.0, 102.0, 44.5, 132.0], along: false, roof: &[[36.0, 2.5], [40.25, 3.35], [44.5, 2.5]], open: true, foot: -4.0, brick: -9.0, holes: &[(FRONT, [37.4, 43.1], [THIRD, 1.5])],
        marks: &[(LEFT, [108.0, 111.0], [-0.6, 0.8], PANE), (LEFT, [118.0, 121.0], [-0.6, 0.8], PANE), (FRONT, [39.6, 40.9], [2.0, 2.9], PANE)], ..PLAIN },
    Shed { site: 1, r: [5.0, 54.0, 35.0, 79.0], roof: &[[54.0, 0.7], [70.0, 1.7], [79.0, 2.1]], foot: -4.0, brick: -9.0, inks: TAUPE, marks: &[(RIGHT, [58.0, 62.0], [-2.5, 0.4], DOOR), (RIGHT, [68.0, 72.0], [-2.5, 0.8], DOOR)], ..PLAIN },
    Shed { site: 1, r: [13.5, 79.0, 35.0, 92.0], roof: &[[79.0, 4.9], [92.0, 3.4]], foot: -4.0, brick: -9.0, inks: TAUPE, marks: &[(RIGHT, [83.0, 88.0], [-2.5, 1.8], DOOR)], ..PLAIN },
    // Where clay is stored: a roof that comes down to a low wall, a tower and what leans on it.
    Shed { site: 2, r: [-69.0, -1.2, 0.0, 22.0], roof: &[[-1.2, -2.4], [4.9, 8.0], [10.4, 10.4], [15.9, 8.0], [22.0, -2.4]], eaves: 0.02, foot: -6.5, brick: -2.0, marks: &[(RIGHT, [9.4, 11.4], [7.2, 8.8], PANE), (LEFT, [9.4, 11.4], [7.2, 8.8], PANE)], ..PLAIN },
    Shed { site: 2, r: [0.0, 2.5, 6.4, 18.2], along: false, roof: &[[0.0, 3.8], [6.4, -0.6]], eaves: 0.0, foot: -4.0, brick: -1.4, marks: &[(RIGHT, [8.6, 12.0], [-2.7, -0.8], DOOR)], ..PLAIN },
    Shed { site: 2, r: [-76.5, 3.0, -69.0, 17.5], roof: &[[3.0, 6.3], [17.5, 7.4]], foot: -6.8, brick: 5.0, inks: TAUPE, marks: &[(LEFT, [13.5, 14.7], [-4.8, -2.7], DOOR), (LEFT, [5.0, 7.0], [1.0, 2.4], PANE)], ..PLAIN },
    Shed { site: 2, r: [-45.0, -4.6, -30.0, -1.2], roof: &[[-4.6, 2.2], [-1.2, 2.7]], foot: -5.5, brick: -9.0, inks: TAUPE, marks: &[(FRONT, [-42.0, -33.0], [-4.1, 0.6], DOOR)], ..PLAIN },
    Shed { site: 2, r: [-29.0, 22.0, -20.0, 29.0], roof: &[[22.0, 1.9], [29.0, 1.5]], foot: -4.8, brick: -9.0, marks: &[(BACK, [-27.0, -23.5], [-3.2, 0.2], DOOR)], ..PLAIN },
    // The machine that grinds the clay, open on every side, and the halls round it.
    Shed { site: 5, r: [0.0, -42.0, 49.5, 0.0], along: false, roof: &[[0.0, 4.1], [26.0, 6.05], [49.5, 3.95]], open: true, foot: 2.6, brick: -9.0, walls: [false, true, true, true], inks: TAUPE, ..PLAIN },
    Shed { site: 5, r: [1.5, -75.0, 9.0, -42.0], along: false, roof: &[[1.5, 4.0], [9.0, 4.65]], open: true, foot: 2.6, brick: -9.0, walls: [true, false, true, false], inks: TAUPE, ..PLAIN },
    Shed { site: 5, r: [9.0, -86.0, 39.5, -42.0], along: false, roof: &[[9.0, 4.65], [26.0, 6.05], [39.5, 4.8]], open: true, foot: 2.6, brick: -9.0, walls: [true, false, true, true], inks: TAUPE, holes: &[(LEFT, [-75.0, -42.0], [2.6, 4.6])], ..PLAIN },
    Shed { site: 5, r: [39.5, -86.0, 49.5, -65.0], along: false, roof: &[[39.5, 4.75], [49.5, 4.1]], open: true, foot: 2.6, brick: -9.0, walls: [true, true, false, true], inks: TAUPE, ..PLAIN },
    Shed { site: 4, r: [2.0, 15.5, 50.0, 27.5], roof: &[[15.5, 2.8], [21.5, 3.05], [27.5, 2.8]], foot: -7.5, brick: -1.5, inks: TAUPE, marks: &[(BACK, [8.0, 12.0], [-6.2, -2.8], DOOR)], ..PLAIN },
    Shed { site: 4, r: [2.0, 3.0, 50.0, 15.5], roof: &[[3.0, 1.6], [9.0, 4.3], [15.5, 2.2]], foot: -7.5, brick: -2.4, inks: WHITE, marks: &[(FRONT, [6.0, 11.0], [-4.8, 0.8], PANE), (FRONT, [13.0, 18.0], [-4.8, 0.8], PANE), (FRONT, [20.0, 25.0], [-4.8, 0.8], PANE), (FRONT, [27.0, 32.0], [-4.8, 0.8], PANE)], ..PLAIN },
    Shed { site: 4, r: [20.5, 9.0, 28.0, 22.0], along: false, roof: &[[20.5, 4.5], [28.0, 4.9]], foot: 2.0, brick: -9.0, ..PLAIN },
    Shed { site: 4, r: [50.0, 5.0, 59.0, 28.0], roof: &[[5.0, 3.6], [28.0, 3.9]], foot: -6.5, brick: -9.0, inks: TAUPE, marks: &[(FRONT, [52.0, 57.0], [-4.2, 0.6], DOOR)], ..PLAIN },
    Shed { site: 4, r: [25.0, 27.5, 30.6, 35.0], roof: &[[27.5, 1.6], [35.0, 1.6]], foot: -7.5, brick: -9.0, inks: TAUPE, ..PLAIN },
    // The great store for clay, longer since the survey: its new part is only in the photo of 2025.
    Shed { site: 6, r: [-3.0, 0.0, 65.0, 47.0], roof: &[[0.0, 3.3], [24.0, 5.3], [47.0, 3.4]], foot: -13.0, brick: -9.0, inks: TAUPE, marks: &[(LEFT, [8.0, 14.0], [-5.2, 0.6], DOOR), (LEFT, [32.0, 38.0], [-5.6, 0.6], DOOR)], ..PLAIN },
    Shed { site: 6, r: [-3.0, 47.0, 51.5, 70.0], roof: &[[47.0, 4.6], [58.0, 5.3], [70.0, 4.4]], foot: -15.0, brick: -9.0, inks: TAUPE, ..PLAIN },
    // Two more shops.
    Shed { site: 7, r: [-3.0, 6.0, 22.0, 24.0], roof: &[[6.0, 0.8], [13.0, 2.2], [24.0, 0.7]], foot: -4.6, brick: -1.2, marks: &[(LEFT, [14.0, 18.0], [-2.6, 0.4], DOOR), (FRONT, [16.5, 20.0], [-2.3, 0.3], DOOR)], ..PLAIN },
    Shed { site: 7, r: [35.0, -6.0, 51.0, 31.0], along: false, roof: &[[35.0, 3.9], [43.5, 4.6], [51.0, 4.0]], foot: -6.0, brick: -9.0, inks: TAUPE, marks: &[(BACK, [40.0, 46.0], [-5.0, 0.2], DOOR), (FRONT, [40.0, 45.0], [-2.3, 1.8], DOOR)], ..PLAIN },
    Shed { site: 7, r: [51.0, -5.5, 63.5, 5.0], roof: &[[-5.5, 2.0], [5.0, 1.3]], foot: -5.8, brick: -9.0, marks: &[(RIGHT, [-3.0, 1.0], [-4.4, -0.8], DOOR)], ..PLAIN },
    // South of the plant.
    Shed { site: 8, r: [0.0, -25.0, 12.5, -2.0], along: false, roof: &[[0.0, 5.2], [6.3, 5.5], [12.5, 5.2]], foot: -4.8, brick: -9.0, inks: TAUPE, marks: &[(LEFT, [-8.0, -4.0], [-2.7, 1.6], DOOR)], ..PLAIN },
    Shed { site: 8, r: [15.0, -10.0, 40.0, 0.0], roof: &[[-10.0, 4.2], [0.0, 3.4]], foot: -6.5, brick: -9.0, inks: TAUPE, ..PLAIN },
    Shed { site: 8, r: [15.0, -25.0, 57.0, -10.0], roof: &[[-25.0, 4.5], [-17.5, 4.95], [-10.0, 4.4]], foot: -6.5, brick: -9.0, inks: WHITE, ..PLAIN },
    Shed { site: 8, r: [57.0, -25.0, 64.0, -10.0], roof: &[[-25.0, 6.4], [-10.0, 6.4]], foot: -6.8, brick: -9.0, inks: WHITE, ..PLAIN },
    Shed { site: 8, r: [15.0, -36.0, 52.0, -25.0], roof: &[[-36.0, 2.1], [-25.0, 3.0]], foot: -5.6, brick: -9.0, inks: TAUPE,
        marks: &[(FRONT, [17.0, 22.0], [-3.4, 0.6], PANE), (FRONT, [24.0, 29.0], [-3.5, 0.6], PANE), (FRONT, [31.0, 36.0], [-3.7, 0.6], PANE), (FRONT, [38.0, 43.0], [-3.9, 0.6], PANE), (FRONT, [45.0, 50.0], [-4.0, 0.6], PANE)], ..PLAIN },
];

/// The office over the garage, the shed where cars were loaded and the brickyard shed.
#[rustfmt::skip]
pub static SMALL: [Shed; 6] = [
    Shed { site: 3, r: [0.0, 1.5, 30.0, 15.5], roof: &[[1.5, 4.95], [15.5, 4.95]], foot: -2.6, brick: 9.0, inks: FLAT,
        marks: &[(FRONT, [5.0, 7.4], [1.8, 3.4], PANE), (FRONT, [9.2, 11.6], [1.8, 3.4], PANE), (FRONT, [13.4, 15.8], [1.8, 3.4], PANE), (FRONT, [22.0, 23.1], [-0.9, 1.3], BLUE), (FRONT, [5.0, 6.6], [-1.0, 0.2], PANE), (FRONT, [13.4, 15.0], [-0.8, 0.2], PANE),
            (RIGHT, [5.0, 7.0], [1.8, 3.4], PANE), (RIGHT, [10.4, 11.5], [0.3, 2.4], BLUE), (BACK, [4.0, 6.4], [1.8, 3.4], PANE), (BACK, [11.0, 13.4], [1.8, 3.4], PANE), (BACK, [19.0, 21.4], [1.8, 3.4], PANE)], ..PLAIN },
    Shed { site: 3, r: [-11.5, 10.0, 0.0, 18.5], roof: &[[10.0, 4.65], [18.5, 4.65]], foot: -2.6, brick: 9.0, inks: FLAT, marks: &[(FRONT, [-9.0, -6.6], [1.8, 3.2], PANE), (FRONT, [-4.4, -2.0], [1.8, 3.2], PANE), (FRONT, [-9.6, -2.0], [-1.7, 0.6], SHUT), (BACK, [-8.0, -5.6], [1.8, 3.2], PANE)], ..PLAIN },
    Shed { site: 3, r: [-43.0, 14.0, -11.5, 20.5], roof: &[[14.0, 1.35], [20.5, 1.45]], open: true, eaves: 0.0, foot: -2.6, brick: 9.0, inks: FLAT,
        holes: &[(FRONT, [-42.3, -39.1], [YARD, 0.75]), (FRONT, [-38.4, -35.2], [YARD, 0.75]), (FRONT, [-34.5, -31.3], [YARD, 0.75]), (FRONT, [-30.6, -27.4], [YARD, 0.75]), (FRONT, [-26.7, -23.5], [YARD, 0.75]), (FRONT, [-22.8, -19.6], [YARD, 0.75]), (FRONT, [-18.9, -15.7], [YARD, 0.75]), (FRONT, [-15.0, -12.0], [YARD, 0.75])], ..PLAIN },
    Shed { site: 9, r: [0.0, 0.0, 9.0, 11.0], along: false, roof: &[[0.0, 0.9], [4.5, 2.1], [9.0, 0.9]], open: true, foot: 0.7, brick: -9.0, ..PLAIN },
    Shed { site: 10, r: [0.0, 0.0, 10.0, 7.5], roof: &[[0.0, 0.7], [3.75, 1.7], [7.5, 0.7]], open: true, foot: 0.5, brick: -9.0, inks: TAUPE, ..PLAIN },
    Shed { site: 10, r: [-6.0, 1.0, 0.0, 6.0], roof: &[[1.0, 0.2], [6.0, 0.8]], open: true, foot: 0.0, brick: -9.0, walls: [true, true, true, false], ..PLAIN },
];
const FLAT: Inks = Inks {
    brick: C(0x7a4a3c),
    steel: [C(0x7a4a3c), C(0x7a4a3c)],
    roof: [C(0x8f8c86), C(0x8a8781)],
};
/// The ground in the mine shop.
pub const MINE: f32 = -17.1;

/// The two sheds of the clay mine.
#[rustfmt::skip]
pub static MINES: [Shed; 4] = [
    Shed { site: 11, r: [2.5, 4.5, 28.5, 21.5], roof: &[[4.5, -13.1], [10.0, -11.5], [21.5, -13.7]], open: true, foot: -18.4, brick: -16.4, walls: [false, true, true, false], inks: Inks { brick: C(0xa8a59c), steel: RED.steel, roof: RED.roof }, holes: &[(LEFT, [4.6, 8.0], [MINE, -14.6])], ..PLAIN },
    Shed { site: 11, r: [2.5, 0.0, 28.5, 4.5], roof: &[[0.0, -13.5], [4.5, -13.1]], open: true, foot: -13.7, brick: -19.0, walls: [true, false, true, true], ..PLAIN },
    Shed { site: 11, r: [-2.0, 0.0, 2.5, 17.0], along: false, roof: &[[-2.0, -14.5], [2.5, -13.7]], foot: -18.4, brick: -19.0, inks: TAUPE, marks: &[(FRONT, [-0.8, 1.2], [-17.4, -15.3], DOOR)], ..PLAIN },
    Shed { site: 12, r: [0.3, 0.4, 4.6, 10.9], along: false, roof: &[[0.3, -17.1], [2.45, -16.1], [4.6, -17.1]], foot: -20.6, brick: -19.0, inks: Inks { brick: C(0x8d8a80), steel: [C(0x9c978a), C(0x8f8a7e)], roof: [C(0x7d5a4e), C(0x715046)] }, marks: &[(FRONT, [1.5, 3.4], [-19.4, -17.4], DOOR)], ..PLAIN },
];

/// The buildings of the plant.
pub fn all() -> impl Iterator<Item = &'static Shed> {
    SHEDS.iter().chain(&SMALL)
}

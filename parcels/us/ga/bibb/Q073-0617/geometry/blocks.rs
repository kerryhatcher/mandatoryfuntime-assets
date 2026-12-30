//! Each building, deck and bridge. A later block takes the place of an earlier one where they share a wall.

use std::borrow::Cow;

use super::*;

const BRICK: Ink = C(0x9a5a44);
const SAND: Ink = C(0xc9b79c);
const PALE: Ink = C(0xc4c1b8);
const CONCRETE: Ink = C(0xaaa69c);
const WHITE: Ink = M(Mat::Trim);
const BAND: Ink = C(0x66727f);

const fn rows(first: f32, storey: f32, wide: f32, high: f32, every: f32) -> Look {
    Look::Rows(Rows {
        first,
        storey,
        wide,
        high,
        every,
        frame: WHITE,
        ledge: None,
    })
}

const WARD: Look = rows(3.0, 4.2, 1.5, 1.7, 3.6);
const OFFICE: Look = rows(2.6, 4.0, 2.4, 1.7, 4.2);
const RIBBON: Look = rows(2.8, 4.2, 9.0, 1.5, 9.0);
/// Its lowest row is higher over its foot, which the slope of First Street hides.
const LUCE: Look = rows(6.0, 4.2, 1.5, 1.7, 3.6);
const BRIDGE: Look = rows(0.9, 9.0, 9.0, 1.7, 9.0);
const PLAIN: Look = Look::Blank;
const DECK: Look = Look::Deck {
    first: 3.4,
    storey: 3.1,
};

const fn b(plan: &'static [[f32; 2]], foot: f32, top: f32, wall: Ink, look: Look) -> Block {
    Block {
        plan: Cow::Borrowed(plan),
        foot,
        top,
        wall,
        look,
    }
}

/// The outer line of the curved front of the Luce Tower, from its north end.
pub const CURVE: [[f32; 2]; 10] = [
    [-183.0, 774.0],
    [-184.6, 784.0],
    [-187.6, 794.0],
    [-191.8, 804.0],
    [-197.0, 813.5],
    [-203.4, 822.5],
    [-211.0, 831.0],
    [-220.0, 838.5],
    [-230.0, 845.0],
    [-240.5, 849.6],
];
pub const LUCE_FOOT: f32 = 12.0;
pub const LUCE_TOP: f32 = 47.0;
/// The hall with small windows over the emergency room, on its columns.
pub const SURGERY: [f32; 4] = [-400.7, 696.4, -333.5, 726.0];
pub const SURGERY_FOOT: f32 = 31.0;
pub const SURGERY_TOP: f32 = 52.6;
/// The wavy glass at the north-west of the Children's Hospital.
pub const WAVE: [[f32; 2]; 13] = [
    [-471.0, 701.2],
    [-481.0, 701.2],
    [-484.2, 702.4],
    [-486.2, 704.8],
    [-486.8, 708.0],
    [-486.0, 713.0],
    [-485.2, 719.0],
    [-485.4, 726.0],
    [-487.0, 733.0],
    [-489.0, 740.0],
    [-489.4, 746.0],
    [-483.6, 746.0],
    [-471.0, 746.0],
];
pub const CHILDREN_TOP: f32 = 43.2;

/// A place in each other building on the map that stood here.
#[rustfmt::skip]
pub static ALSO: [Vec2; 12] = [
    Vec2::new(-554.4, 732.9), Vec2::new(-387.6, 888.0), Vec2::new(-304.7, 905.0), Vec2::new(-367.6, 837.8), Vec2::new(-286.7, 982.8), Vec2::new(-203.6, 723.8), Vec2::new(-635.1, 749.7), Vec2::new(-584.0, 791.7), Vec2::new(-539.7, 857.0), Vec2::new(-24.4, 932.0), Vec2::new(-282.2, 617.6), Vec2::new(-371.0, 612.6),
];

pub static BLOCKS: [Block; 102] = [
    // Children's Hospital.
    b(square!(-463.0, 702.0, -419.5, 742.0), 18.0, 36.2, BRICK, WARD),
    b(square!(-463.0, 742.0, -427.0, 774.0), 18.0, 34.1, BRICK, WARD),
    b(square!(-485.0, 746.0, -463.0, 771.2), 18.0, 43.2, BRICK, WARD),
    b(square!(-463.0, 727.0, -452.0, 757.0), 18.0, 43.2, BRICK, WARD),
    b(square!(-448.3, 711.6, -425.3, 727.0), 36.0, 41.0, PALE, PLAIN),
    b(square!(-436.0, 695.2, -419.5, 702.0), 18.0, 36.2, BRICK, WARD),
    b(
        &WAVE,
        18.0,
        CHILDREN_TOP,
        BAND,
        Look::Glass {
            storey: 4.2,
            band: BAND,
        },
    ),
    b(square!(-471.0, 698.4, -460.8, 727.0), 18.0, 47.4, PALE, PLAIN),
    b(square!(-469.4, 755.5, -452.0, 774.5), 18.0, 47.4, PALE, PLAIN),
    // Surgery Center: the emergency room at the corner below, a dark storey behind columns, and the five floors over them.
    b(square!(-405.0, 697.2, -341.0, 724.0), 13.5, 26.7, PALE, PLAIN),
    b(square!(-341.0, 712.5, -319.8, 724.0), 13.5, 26.7, PALE, PLAIN),
    b(
        square!(-413.3, 724.0, -319.8, 746.6),
        13.5,
        26.7,
        PALE,
        rows(4.6, 4.2, 1.6, 1.6, 6.4),
    ),
    // The corner that hangs over the drive to the emergency room, and the bay of glass that swings out beside it.
    b(square!(-341.0, 697.2, -319.8, 712.5), 18.9, 26.7, PALE, PLAIN),
    b(
        &[
            [-357.0, 697.2],
            [-350.0, 696.2],
            [-343.0, 693.6],
            [-338.0, 692.0],
            [-333.5, 691.8],
            [-333.2, 697.2],
        ],
        19.3,
        25.5,
        BAND,
        Look::Glass {
            storey: 4.6,
            band: BAND,
        },
    ),
    b(
        square!(-397.5, 700.5, -336.5, 723.0),
        26.6,
        SURGERY_FOOT,
        C(0x4a4c50),
        PLAIN,
    ),
    b(
        square!(-400.7, 696.4, -333.5, 726.0),
        SURGERY_FOOT,
        SURGERY_TOP,
        SAND,
        PLAIN,
    ),
    b(square!(-398.5, 732.8, -372.0, 739.5), 26.6, 32.0, M(Mat::Steel), PLAIN),
    b(
        square!(-352.6, 726.0, -348.6, 766.0),
        26.6,
        35.6,
        SAND,
        rows(5.0, 9.0, 1.4, 1.6, 4.0),
    ),
    // The Medical Center and what is between it and Pine Street.
    b(square!(-381.5, 746.6, -358.8, 772.0), 15.0, 25.2, CONCRETE, PLAIN),
    b(square!(-409.0, 747.0, -381.5, 772.0), 15.0, 23.0, CONCRETE, PLAIN),
    b(square!(-411.0, 772.0, -358.8, 796.0), 15.0, 29.2, CONCRETE, RIBBON),
    b(square!(-358.8, 747.0, -339.5, 796.0), 13.5, 32.2, SAND, WARD),
    b(square!(-339.5, 745.5, -312.4, 763.5), 13.5, 24.9, CONCRETE, PLAIN),
    b(square!(-324.3, 763.5, -312.4, 794.0), 13.5, 32.2, SAND, WARD),
    b(square!(-312.4, 763.5, -286.6, 794.0), 13.5, 28.4, CONCRETE, PLAIN),
    b(square!(-303.0, 757.4, -289.8, 769.0), 13.5, 30.2, CONCRETE, PLAIN),
    b(square!(-410.5, 796.0, -366.5, 807.0), 15.0, 32.3, SAND, WARD),
    b(square!(-366.5, 796.0, -291.0, 810.2), 13.5, 52.3, SAND, WARD),
    b(square!(-333.2, 810.2, -318.9, 838.6), 13.5, 52.3, SAND, WARD),
    b(square!(-338.4, 767.5, -324.3, 796.0), 13.5, 52.3, SAND, WARD),
    b(square!(-338.4, 757.5, -329.2, 767.5), 13.5, 56.2, SAND, PLAIN),
    b(square!(-338.4, 796.4, -324.3, 807.8), 52.2, 57.1, SAND, PLAIN),
    b(square!(-333.0, 838.6, -319.0, 846.0), 13.5, 32.2, SAND, WARD),
    b(square!(-349.5, 813.0, -335.4, 836.0), 13.5, 20.3, CONCRETE, OFFICE),
    b(square!(-379.0, 810.2, -334.0, 813.4), 13.5, 28.5, SAND, WARD),
    b(
        &[[-318.9, 811.6], [-298.6, 811.6], [-289.0, 824.4], [-318.9, 824.4]],
        13.5,
        22.4,
        BAND,
        Look::Glass {
            storey: 4.2,
            band: BAND,
        },
    ),
    b(square!(-318.0, 824.4, -275.0, 855.4), 13.0, 29.4, PALE, RIBBON),
    b(square!(-275.0, 830.8, -266.2, 848.6), 12.0, 29.4, PALE, PLAIN),
    // Medical Office Building, and the clinic between it and the Orange Deck.
    b(square!(-319.3, 710.2, -290.5, 757.4), 12.5, 38.0, SAND, RIBBON),
    b(square!(-310.4, 721.6, -299.4, 746.0), 37.9, 42.7, PALE, PLAIN),
    b(square!(-290.5, 713.0, -268.0, 738.0), 11.0, 17.3, CONCRETE, OFFICE),
    b(square!(-290.5, 738.0, -279.0, 770.0), 11.0, 24.9, CONCRETE, OFFICE),
    b(square!(-286.6, 770.0, -273.0, 796.0), 11.0, 24.9, CONCRETE, PLAIN),
    b(square!(-279.0, 738.0, -263.0, 749.6), 10.0, 24.9, CONCRETE, OFFICE),
    b(square!(-263.0, 707.0, -247.8, 760.0), 9.5, 24.9, CONCRETE, OFFICE),
    // East Tower.
    b(square!(-291.0, 796.0, -272.6, 806.0), 12.0, 39.0, SAND, WARD),
    b(square!(-272.6, 808.8, -256.8, 834.0), 11.0, 39.8, SAND, WARD),
    b(square!(-272.6, 770.0, -256.8, 798.2), 11.0, 43.9, SAND, WARD),
    b(square!(-272.6, 798.2, -256.8, 808.8), 11.0, 48.3, SAND, PLAIN),
    b(square!(-256.8, 794.2, -235.3, 811.0), 11.0, 39.8, SAND, WARD),
    b(square!(-256.8, 779.8, -236.5, 794.2), 11.0, 18.3, CONCRETE, PLAIN),
    b(square!(-266.0, 765.6, -233.0, 770.0), 20.6, 24.9, PALE, BRIDGE),
    // Luce Tower.
    b(
        &[
            [-223.0, 752.4],
            [-240.0, 783.4],
            [-235.3, 792.0],
            [-214.0, 792.0],
            [-199.0, 766.6],
        ],
        9.0,
        32.3,
        BRICK,
        LUCE,
    ),
    b(
        &[
            [-183.0, 774.0],
            [-184.6, 784.0],
            [-187.6, 794.0],
            [-191.8, 804.0],
            [-197.0, 813.5],
            [-203.4, 822.5],
            [-211.0, 831.0],
            [-220.0, 838.5],
            [-230.0, 845.0],
            [-240.5, 849.6],
            [-243.2, 846.0],
            [-242.4, 836.0],
            [-233.6, 829.0],
            [-226.6, 818.4],
            [-226.6, 811.8],
            [-235.3, 811.0],
            [-235.3, 792.0],
            [-214.0, 792.0],
            [-199.0, 766.6],
            [-189.0, 767.6],
        ],
        9.0,
        LUCE_TOP,
        SAND,
        LUCE,
    ),
    b(
        &[[-226.6, 812.0], [-235.3, 812.0], [-240.4, 829.4], [-234.6, 829.4]],
        9.0,
        32.3,
        BRICK,
        LUCE,
    ),
    b(square!(-189.0, 767.6, -178.6, 774.6), 9.0, 50.6, SAND, PLAIN),
    b(square!(-229.0, 791.5, -219.4, 802.4), 46.9, 55.1, SAND, PLAIN),
    b(
        &[[-204.5, 798.8], [-209.0, 807.0], [-203.5, 811.0], [-198.0, 804.6]],
        46.9,
        50.9,
        SAND,
        PLAIN,
    ),
    b(
        &[[-216.0, 804.4], [-218.0, 811.4], [-206.5, 818.6], [-204.4, 813.8]],
        46.9,
        49.6,
        SAND,
        PLAIN,
    ),
    // Orange Deck.
    b(square!(-234.6, 700.8, -174.8, 740.0), 8.0, 30.5, CONCRETE, DECK),
    b(square!(-234.6, 700.8, -226.8, 707.4), 8.0, 34.7, CONCRETE, PLAIN),
    b(square!(-184.3, 732.6, -174.8, 742.3), 8.0, 37.0, CONCRETE, PLAIN),
    b(square!(-203.0, 740.0, -190.0, 762.0), 8.0, 20.0, CONCRETE, PLAIN),
    b(
        &[[-176.2, 742.3], [-181.4, 742.3], [-190.6, 767.6], [-185.6, 767.6]],
        9.0,
        17.3,
        PALE,
        OFFICE,
    ),
    // West Tower.
    b(square!(-424.5, 774.0, -420.0, 797.0), 27.4, 32.7, PALE, BRIDGE),
    b(square!(-428.0, 792.0, -410.5, 808.0), 15.5, 36.3, SAND, WARD),
    b(square!(-438.4, 783.0, -423.2, 808.0), 15.5, 32.7, SAND, WARD),
    b(square!(-437.2, 808.0, -386.5, 834.2), 15.5, 32.7, SAND, WARD),
    b(square!(-430.5, 816.4, -397.0, 828.6), 32.6, 36.6, PALE, PLAIN),
    b(square!(-430.5, 834.2, -392.4, 849.0), 15.5, 25.2, SAND, OFFICE),
    b(
        &[
            [-376.6, 814.8],
            [-376.6, 848.2],
            [-344.2, 848.2],
            [-344.2, 836.2],
            [-364.8, 836.2],
            [-364.8, 814.8],
        ],
        15.0,
        25.3,
        BRICK,
        OFFICE,
    ),
    b(square!(-386.2, 807.0, -380.2, 874.6), 24.6, 29.0, PALE, BRIDGE),
    // Peyton Anderson Health Education Center.
    b(square!(-446.4, 786.8, -438.4, 799.6), 18.0, 25.3, BRICK, PLAIN),
    b(square!(-485.6, 788.4, -446.4, 828.6), 18.5, 37.8, BRICK, OFFICE),
    b(square!(-479.0, 797.4, -453.5, 820.6), 37.7, 42.2, PALE, PLAIN),
    b(
        &[[-461.6, 828.6], [-446.4, 842.4], [-446.4, 828.6]],
        18.5,
        33.5,
        BAND,
        Look::Glass {
            storey: 4.2,
            band: BAND,
        },
    ),
    // Green Deck.
    b(
        &[
            [-440.6, 873.0],
            [-440.6, 931.0],
            [-407.0, 931.0],
            [-407.0, 943.8],
            [-342.4, 943.8],
            [-342.4, 873.0],
        ],
        15.5,
        35.2,
        CONCRETE,
        DECK,
    ),
    b(square!(-349.0, 872.4, -342.0, 879.4), 15.5, 37.4, CONCRETE, PLAIN),
    // Red Deck, and its bridge to the emergency room.
    b(square!(-315.2, 606.6, -249.8, 666.2), 8.5, 28.0, CONCRETE, DECK),
    b(square!(-320.0, 657.6, -313.0, 666.4), 8.5, 31.0, CONCRETE, PLAIN),
    b(square!(-321.6, 666.4, -317.2, 697.2), 20.9, 25.2, PALE, BRIDGE),
    // Center for Ambulatory Services, Lanier Building and the Yellow Deck, askew behind Spring Street.
    b(
        &[
            [-531.8, 695.9],
            [-566.9, 707.2],
            [-566.9, 713.4],
            [-593.4, 721.7],
            [-589.2, 735.0],
            [-580.5, 760.2],
            [-577.0, 764.0],
            [-551.4, 756.5],
            [-553.2, 750.8],
            [-517.3, 739.6],
        ],
        20.0,
        40.7,
        BRICK,
        OFFICE,
    ),
    b(
        &[[-589.2, 735.0], [-599.4, 738.3], [-595.8, 749.9], [-584.8, 746.5]],
        24.0,
        32.1,
        BRICK,
        PLAIN,
    ),
    b(
        &[[-548.6, 721.5], [-566.0, 726.8], [-564.6, 731.0], [-547.2, 725.8]],
        40.6,
        43.1,
        PALE,
        PLAIN,
    ),
    b(
        &[[-606.1, 783.6], [-651.4, 799.8], [-668.1, 753.2], [-623.4, 736.7]],
        24.5,
        41.5,
        BRICK,
        OFFICE,
    ),
    b(
        &[[-606.9, 756.5], [-612.2, 741.7], [-620.0, 744.6], [-615.0, 759.0]],
        24.5,
        31.9,
        BRICK,
        PLAIN,
    ),
    b(
        &[[-625.0, 777.6], [-623.2, 786.0], [-637.0, 790.6], [-640.0, 781.8]],
        41.4,
        46.5,
        PALE,
        PLAIN,
    ),
    b(
        &[
            [-517.3, 787.2],
            [-528.7, 752.7],
            [-592.9, 774.7],
            [-598.2, 774.7],
            [-595.2, 784.0],
            [-647.0, 801.2],
            [-633.8, 841.6],
            [-624.2, 838.4],
            [-625.8, 833.5],
            [-591.7, 822.3],
            [-595.0, 812.1],
            [-526.5, 789.5],
        ],
        22.0,
        36.0,
        CONCRETE,
        DECK,
    ),
    b(
        &[[-519.4, 780.6], [-528.0, 783.4], [-526.2, 789.4], [-517.6, 786.8]],
        22.0,
        40.2,
        BRICK,
        PLAIN,
    ),
    b(
        &[
            [-519.8, 744.0],
            [-523.4, 744.0],
            [-522.4, 757.0],
            [-519.0, 772.0],
            [-517.6, 783.0],
            [-513.8, 783.0],
            [-515.4, 771.0],
            [-519.0, 756.0],
        ],
        29.6,
        33.8,
        WHITE,
        BRIDGE,
    ),
    b(
        &[
            [-517.6, 783.0],
            [-517.6, 787.6],
            [-485.6, 798.6],
            [-485.6, 794.2],
            [-512.0, 785.0],
            [-513.8, 783.0],
        ],
        29.0,
        33.0,
        PALE,
        BRIDGE,
    ),
    // Lofts at Navicent.
    b(
        &[
            [-515.7, 860.5],
            [-592.7, 862.4],
            [-591.7, 843.1],
            [-534.5, 840.0],
            [-535.5, 804.5],
            [-516.9, 804.0],
        ],
        22.0,
        44.8,
        BRICK,
        rows(3.4, 3.3, 1.5, 1.8, 3.2),
    ),
    // Ambulances across Pine Street. The wound care building has its own parcel at 818 Forsyth.
    b(
        square!(-380.0, 611.6, -362.7, 636.6),
        14.0,
        19.9,
        BRICK,
        rows(2.4, 9.0, 1.4, 1.4, 4.0),
    ),
    // Human Resources, and the Purple Deck behind it.
    b(square!(-313.5, 881.6, -265.7, 896.0), 11.5, 24.1, BRICK, OFFICE),
    b(square!(-313.7, 896.0, -301.3, 917.5), 14.5, 20.6, BRICK, PLAIN),
    b(
        square!(-292.0, 896.0, -265.4, 932.8),
        13.5,
        20.9,
        BRICK,
        rows(3.4, 9.0, 2.0, 1.5, 4.0),
    ),
    b(square!(-319.7, 943.8, -252.2, 1023.4), 9.5, 29.6, CONCRETE, DECK),
    b(square!(-319.7, 943.8, -306.4, 949.6), 9.5, 34.7, CONCRETE, PLAIN),
    // Peyton Anderson Cancer Center, 682 Hemlock Street and the Blue Deck.
    b(
        &[
            [-132.0, 875.0],
            [-132.0, 945.6],
            [-88.4, 945.6],
            [-88.4, 920.4],
            [-65.4, 920.4],
            [-65.4, 879.4],
            [-112.6, 879.4],
            [-112.6, 875.0],
        ],
        7.0,
        27.6,
        BRICK,
        OFFICE,
    ),
    b(square!(-99.4, 884.0, -72.4, 898.8), 27.5, 31.3, PALE, PLAIN),
    b(square!(-88.4, 920.4, -65.4, 931.6), 7.5, 14.6, BRICK, PLAIN),
    b(square!(-57.4, 875.0, 7.6, 943.0), 5.0, 14.5, CONCRETE, DECK),
];

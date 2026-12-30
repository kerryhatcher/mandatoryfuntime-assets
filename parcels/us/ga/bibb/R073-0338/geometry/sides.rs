//! The other sides, and the roofs.

use super::*;

pub fn draw(s: &mut Scene) {
    // Poplar Street: three windows over one shop.
    let f = SITE.left(0.0);
    let windows = [-2.4, -5.15, -7.9].map(|u| Gap::new(u, 0.57, [0.24, 2.6], 0.0));
    storeys(
        s,
        f,
        [-BACK, 0.0],
        3.95,
        &windows,
        &[Gap::new(-5.15, 2.4, [FOOT + 0.02, -2.1], 0.0)],
    );
    let coat = Coat {
        post: NAVY,
        frame: NAVY,
        field: NAVY,
        line: C(0x272a47),
        rim: NAVY,
        glass: C(0x46545c),
    };
    shopfront(
        s,
        f,
        [-7.55, -0.14],
        Levels {
            foot: -5.6,
            sill: -4.8,
            bar: -2.85,
            head: -2.1,
        },
        coat,
        &[
            (Bay::Glass, 1.8, -0.14),
            (Bay::Door, 1.2, -0.14),
            (Bay::Glass, 1.8, -0.14),
        ],
    );
    slab(s, BRICK, f, [-BACK, 0.0], [3.95, 4.09], [-0.3, 0.06]);
    slab(s, DARK_BRICK, f, [-BACK - 0.1, 0.1], [4.09, 4.37], [-0.34, 0.13]);
    // The back of the part under the green roof.
    let sashes = |at: &[f32]| -> Vec<Gap> {
        [[-4.0, -2.2], [0.3, 2.3]]
            .iter()
            .flat_map(|&y| at.iter().map(move |&u| Gap::new(-u, 0.5, y, 0.0)))
            .collect()
    };
    let wall = |s: &mut Scene, f: Face, u: [f32; 2], top: f32, windows: &[Gap]| {
        brickwork(s, BRICK, f, u, [FOOT, top], 0.3, windows);
        for w in windows {
            glazed(
                s,
                f,
                w,
                0.12,
                Sash {
                    frame: WHITE,
                    glass: GLASS,
                    panes: [1, 2],
                    blind: Some((CURTAIN, 0.6)),
                },
            );
            sill(s, DARK_BRICK, f, w);
        }
    };
    wall(
        s,
        SITE.behind(BACK),
        [-TALL, -0.31],
        4.2,
        &sashes(&[3.0, 8.0, 13.0, 18.0, 23.0, 28.0, 33.0]),
    );
    // The north part: its south, west and north walls.
    wall(s, SITE.left(TALL), [0.31 - WEST, -BACK], 3.55, &[]);
    wall(
        s,
        SITE.behind(WEST),
        [-END, -TALL],
        3.55,
        &sashes(&[39.0, 44.0, 49.0, 54.0, 59.0]),
    );
    wall(s, SITE.right(END), [0.31, WEST - 0.31], 3.55, &[]);
    for f_u in [(SITE.left(TALL), [-WEST, -BACK]), (SITE.behind(WEST), [-END, -TALL])] {
        slab(s, DARK_BRICK, f_u.0, f_u.1, [3.55, 3.68], [-0.34, 0.05]);
    }
    let f = SITE.right(END);
    slab(s, BRICK, f, [0.3, WEST], [3.55, 4.05], [-0.3, 0.0]);
    slab(s, DARK_BRICK, f, [0.35, WEST - 0.35], [4.05, 4.15], [-0.34, 0.05]);
    // The wall where the green roof ends.
    prism(
        s,
        BRICK,
        SITE.right(TALL),
        &[
            [0.31, 3.5],
            [BACK - 0.02, 3.5],
            [BACK - 0.02, 4.3],
            [5.2, 5.25],
            [0.31, 4.35],
        ],
        [-0.2, 0.0],
    );
    roofs(s);
}

fn roofs(s: &mut Scene) {
    SITE.hip(
        s,
        TIN,
        [-0.05, 0.36, TALL - 0.02, BACK + 0.3],
        [5.4, 5.15, TALL - 0.02, 5.25],
        [4.25, 5.25],
    );
    // Its seams, down both slopes.
    for i in 0..58 {
        let u = 6.0 + 0.5 * i as f32;
        if u < TALL - 0.2 {
            let (seam, w) = (C(0x59645d), 0.04);
            SITE.slope(
                s,
                [seam; 2],
                &[[u, 5.27, 5.15], [u + w, 5.27, 5.15], [u + w, 4.28, 0.4], [u, 4.28, 0.4]],
            );
            SITE.slope(
                s,
                [seam; 2],
                &[
                    [u, 5.27, 5.25],
                    [u + w, 5.27, 5.25],
                    [u + w, 4.28, BACK + 0.28],
                    [u, 4.28, BACK + 0.28],
                ],
            );
        }
    }
    let gravel = C(0x9b9a95);
    SITE.slope(
        s,
        [gravel; 2],
        &[
            [TALL + 0.02, 3.95, 0.28],
            [END - 0.28, 3.95, 0.28],
            [END - 0.28, 3.3, WEST - 0.28],
            [TALL + 0.02, 3.3, WEST - 0.28],
        ],
    );
    for (u, y, v) in [
        ([57.0, 59.0], [3.4, 4.6], [12.0, 18.6]),
        ([51.0, 53.0], [3.6, 4.5], [5.8, 7.6]),
    ] {
        SITE.cuboid(s, C(0x85898a), u, y, v);
    }
    // A coping across the flat roof, halfway.
    SITE.cuboid(s, C(0xaaa79d), [50.3, 50.7], [3.0, 4.05], [0.3, WEST - 0.3]);
}

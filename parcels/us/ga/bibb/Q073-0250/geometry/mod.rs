// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! 556 College Street: a pool house in pale stucco under a red metal roof, on a wooded lot behind a long swimming pool. Its porch has a row of tall glass doors under an arched window.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0250"],
    address: "556 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco, gable, porch posts, arched window over glass doors, windows of small panes, steps, brick walls, tiled edge of the pool",
            known: Known::Seen,
            from: "Photo in the county assessor's record of 562 College Street",
        },
        Evidence {
            what: "Red roof, pool and its deck, trees",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "That the photo shows this building: its roof, its pool and its size agree",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-821.9, 535.4));

pub static HOME: Home = Home {
    at: [-814.86, 524.81, 164.4],
    floor: 37.60,
    coat: Coat {
        wall: C(0xe2dccb),
        boards: None,
        base: C(0xcfc8b6),
        trim: C(0xf4f2ea),
        shutter: C(0x2a302e),
        roof: C(0xa8383a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([4.4, 1.0, 14.4, 12.6], 2.3, 0.35, Crown::Deep(4.0)),
        Part::new(
            [14.4, 1.0, 16.8, 12.6],
            2.1,
            0.1,
            Crown::Shed(On::Left(0.0), 2.7),
        ),
        Part::new([0.0, 12.6, 5.3, 18.6], 2.1, 0.12, Crown::Flat(0.0)),
        Part::new([6.6, -0.7, 12.2, 4.0], 3.0, 0.35, Crown::Deep(4.3)).on(2.7),
    ],
    walls: &[
        (
            On::Back(12.6),
            &[sash(&[6.73, 9.8, 12.87], 0.42, [0.65, 1.95]).panes([3, 4])],
        ),
        (
            On::Left(4.4),
            &[sash(&[2.45, 5.35, 8.25, 11.15], 0.42, [0.65, 1.95]).panes([3, 4])],
        ),
        (
            On::Back(12.6),
            &[sash(&[15.6], 0.42, [0.65, 1.75]).panes([3, 4])],
        ),
        (
            On::Right(16.8),
            &[sash(&[2.45, 5.35, 8.25, 11.15], 0.42, [0.65, 1.75]).panes([3, 4])],
        ),
        (
            On::Front(12.6),
            &[sash(&[2.1], 0.42, [0.65, 1.75]).panes([3, 4])],
        ),
        (
            On::Back(18.6),
            &[
                hole(Kind::Glazed, &[3.97], 0.45, [0.0, 2.1]),
                sash(&[1.32], 0.42, [0.65, 1.75]).panes([3, 4]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[14.1, 17.1], 0.42, [0.65, 1.75]).panes([3, 4])],
        ),
        (
            On::Right(5.3),
            &[sash(&[14.1, 17.1], 0.42, [0.65, 1.75]).panes([3, 4])],
        ),
        (
            On::Front(1.0),
            &[
                hole(Kind::Fixed([3, 5]), &[8.0], 0.5, [0.05, 2.05]),
                hole(Kind::Fixed([3, 5]), &[9.1], 0.5, [0.05, 2.05]),
                hole(Kind::Glazed, &[10.2], 0.5, [0.05, 2.05]),
                sash(&[13.4], 0.5, [0.4, 2.0]).panes([3, 4]),
                sash(&[5.4], 0.5, [1.2, 1.9]).panes([4, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [6.8, -0.6, 12.0, 1.0],
            y: [-0.06, 2.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[[7.1, -0.3], [11.7, -0.3], [7.1, 0.9], [11.7, 0.9]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.17, 18.6, 4.77, 19.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.97, 19.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        // The 2025 aerial shows the tiled rim inside the concrete walk.
        paved: &[
            (Mat::Concrete, &rect(5.8, -17.9, 12.7, -17.1)),
            (Mat::Concrete, &rect(5.8, -1.1, 12.7, -0.2)),
            (Mat::Concrete, &rect(5.8, -17.1, 6.6, -1.1)),
            (Mat::Concrete, &rect(11.4, -17.1, 12.7, -1.1)),
            (Mat::Stone, &rect(6.6, -17.1, 11.4, -16.9)),
            (Mat::Stone, &rect(6.6, -1.3, 11.4, -1.1)),
            (Mat::Stone, &rect(6.6, -16.9, 6.8, -1.3)),
            (Mat::Stone, &rect(11.2, -16.9, 11.4, -1.3)),
            (Mat::Water, &rect(6.8, -16.9, 11.2, -1.3)),
        ],
        shrubs: &[
            ([17.6, 0.0], 0.5, 1.6, Mat::DarkLeaf),
            ([17.6, -1.1], 0.5, 1.44, Mat::DarkLeaf),
        ],
        trees: &[
            [-833.0, 514.4, 3.0, 15.8],
            [-867.5, 529.0, 6.0, 13.1],
            [-861.5, 518.5, 2.0, 17.0],
            [-848.5, 531.5, 6.0, 12.6],
            [-842.5, 530.0, 7.0, 12.6],
            [-864.0, 524.5, 2.5, 16.6],
            [-842.5, 540.0, 6.5, 10.7],
            [-864.5, 521.0, 2.0, 16.9],
            [-838.5, 519.5, 3.0, 10.0],
            [-824.5, 507.5, 2.5, 10.1],
            [-844.5, 544.0, 3.5, 10.4],
            [-858.5, 522.5, 2.5, 9.3],
            [-858.5, 528.0, 2.5, 7.5],
            [-820.5, 522.0, 2.0, 3.8],
        ],
        lot: &[
            [-824.0, 506.2],
            [-870.3, 519.9],
            [-861.5, 551.7],
            [-815.3, 538.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

const fn rect(a: f32, b: f32, c: f32, d: f32) -> [[f32; 2]; 4] {
    [[a, b], [c, b], [c, d], [a, d]]
}

/// The 2019–20 returns on either long side cluster at 139.9 m above sea level.
/// Level every grid corner feeding the concrete too. A meter square projects at
/// most 1.24 m on either local axis. Yard surfaces are 3 cm above the grid.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if !(-834.0..=-818.0).contains(&p.x) || !(507.0..=530.0).contains(&p.y) {
        return natural;
    }
    let frame = HOME.site().0;
    let delta = p - frame.origin;
    let margin = crate::map::FINE * (frame.u.x.abs() + frame.u.y.abs());
    if (5.8 - margin..=12.7 + margin).contains(&delta.dot(frame.u))
        && (-17.9 - margin..=-0.2 + margin).contains(&delta.dot(frame.v))
    {
        36.87
    } else {
        natural
    }
}

#[test]
fn library_pool_has_one_level_and_no_paving_under_water() {
    let site = HOME.site();
    for i in 0..=21 {
        for j in 0..=77 {
            let u = 6.9 + i as f32 * 0.2;
            let v = -16.8 + j as f32 * 0.2;
            let p = site.at(u, v);
            let mut layers = HOME
                .yard
                .paved
                .iter()
                .filter(|(_, plan)| crate::batch::contains(plan, Vec2::new(u, v)));
            assert!(matches!(layers.next(), Some((Mat::Water, _))) && layers.next().is_none());
            assert!((crate::map::ground(p) + 0.03 - 36.9).abs() < 0.005, "{p:?}");
        }
    }
    // The library parking lot is lower than the coping.
    assert!(crate::map::ground(Vec2::new(-821.0, 512.0)) < 36.0);
}

#[test]
fn library_pool_concrete_meets_the_bank_in_four_straight_lines() {
    let site = HOME.site();
    for (mat, outline) in HOME.yard.paved {
        if !matches!(mat, Mat::Concrete) {
            continue;
        }
        for i in 0..outline.len() {
            let a = Vec2::from(outline[i]);
            let b = Vec2::from(outline[(i + 1) % outline.len()]);
            let steps = (a.distance(b) / 0.05).ceil() as usize;
            for j in 0..=steps {
                let p = a.lerp(b, j as f32 / steps as f32);
                let height = crate::map::ground(site.at(p.x, p.y));
                assert!(
                    (height - 36.87).abs() < 0.005,
                    "concrete at {p} rests on {height}"
                );
            }
        }
    }
}

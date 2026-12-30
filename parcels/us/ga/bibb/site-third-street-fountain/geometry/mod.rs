//! The fountain in the median of 3rd Street, just south of Cherry Street: a round pool with a stone rim, a square
//! pedestal in it, and three scalloped iron bowls, one above another, that spill into it. See
//! `docs/research/third-street-fountain.md`.

use std::f32::consts::TAU;

use glam::{IVec2, Vec2, Vec3};

use crate::{
    batch::Batch,
    city::{
        Mat, Scene,
        world::{outdoors::round, parcel::*},
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "3rd Street median at Cherry Street",
    evidence: &[
        Evidence {
            what: "Place and width of the pool and its rim",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, where a tree hides the west side, to about 0.3 m",
        },
        Evidence {
            what: "Height of the top, 4.8 m",
            known: Known::Measured,
            from: "Lidar survey flown December 2019 to February 2020, from very few returns",
        },
        Evidence {
            what: "Scalloped and fluted iron bowls on a turned stem, a dark square pedestal on a pale blue plinth, and water spilling from the rims",
            known: Known::Seen,
            from: "WGXA's photos of the fountain at Third Street Park with its water dyed pink",
        },
        Evidence {
            what: "Sizes of the two upper bowls and the pedestal, judged against the pool",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The smallest bowl at the top, the rim's profile, and the paved walk round the pool",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: CENTRE,
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (round(CENTRE, 1.05, 10), map::ground(CENTRE) + TOP),
            (round(CENTRE, RIM, 20), map::ground(CENTRE) + 0.56),
        ]
    },

    contents: draw,
    ground: paint,
};

pub const CENTRE: Vec2 = Vec2::new(196.0, 171.2);
/// The outer edge of the pool's rim.
pub const RIM: f32 = 3.3;
/// How far out the paved walk reaches.
const WALK: f32 = 4.4;
/// The top of the iron.
const TOP: f32 = 4.8;
const WATER: f32 = 0.36;

const STONE: u32 = 0xBDB197;
const BLUE_PAINT: u32 = 0x9DB9CC;
const POOL: u32 = 0x5E93A8;
const IRON: u32 = 0x3B2F2A;
const LIP: u32 = 0x74795F;
const FALLING: u32 = 0xC6DAE2;
const FOAM: u32 = 0xE4EEF1;

/// A bowl: the height of its rim, how deep it is, how wide, and the number of its scallops.
const BOWLS: [(f32, f32, f32, usize); 3] = [(2.6, 0.55, 1.05, 16), (4.0, 0.45, 0.68, 12), (4.65, 0.2, 0.36, 10)];

/// A surface of revolution about the middle. Each point of the profile is a height above the ground and a radius,
/// and the surface faces to the right of the way that the profile runs.
fn turned(b: &mut Batch, base: f32, profile: &[(f32, f32)], sides: usize) {
    for pair in profile.windows(2) {
        let [(y0, r0), (y1, r1)] = [pair[0], pair[1]];
        for i in 0..sides {
            let corner = |i: usize, r: f32, y: f32| {
                let a = i as f32 / sides as f32 * TAU;
                Vec3::new(CENTRE.x + r * a.cos(), base + y, CENTRE.y + r * a.sin())
            };
            let mid = (i as f32 + 0.5) / sides as f32 * TAU;
            let normal = (Vec3::new(mid.cos(), 0.0, mid.sin()) * (y1 - y0) + Vec3::Y * (r0 - r1)).normalize_or_zero();
            b.quad(
                [
                    corner(i, r0, y0),
                    corner(i + 1, r0, y0),
                    corner(i + 1, r1, y1),
                    corner(i, r1, y1),
                ],
                normal,
            );
        }
    }
}

fn out(i: f32, count: usize, radius: f32) -> Vec2 {
    CENTRE + Vec2::from_angle(i / count as f32 * TAU) * radius
}

/// A thin bar from `a` to `b`.
fn bar(s: &mut Scene, rgb: u32, a: Vec3, b: Vec3, thick: f32) {
    let along = (b - a).normalize_or(Vec3::Y);
    let aside = along.any_orthonormal_vector();
    s.tinted(rgb, |batch| {
        batch.tilted_block(
            (a + b) / 2.0,
            along,
            aside,
            Vec3::new(a.distance(b) + thick * 0.3, thick, thick),
        )
    });
}

fn rim_profile() -> [(f32, f32); 7] {
    [
        (-0.6, RIM - 0.05),
        (0.38, RIM - 0.05),
        (0.42, RIM + 0.06),
        (0.52, RIM + 0.06),
        (0.56, RIM - 0.02),
        (0.56, RIM - 0.4),
        (0.0, RIM - 0.4),
    ]
}

/// The underside of a bowl, its lip, and the inside down to the water.
fn bowl_profile((rim, deep, wide, _): (f32, f32, f32, usize)) -> [(f32, f32); 7] {
    let low = rim - deep;
    [
        (low, 0.16),
        (low + deep * 0.2, wide * 0.42),
        (low + deep * 0.5, wide * 0.68),
        (rim - deep * 0.12, wide * 0.9),
        (rim, wide),
        (rim + 0.04, wide - 0.05),
        (rim - 0.1, wide - 0.14),
    ]
}

fn draw(s: &mut Scene) {
    let base = map::ground(CENTRE);
    let up = |p: Vec2, y: f32| Vec3::new(p.x, base + y, p.y);
    s.tinted(STONE, |b| turned(b, base, &rim_profile(), 40));
    s.tinted(POOL, |b| b.sheet(&round(CENTRE, RIM - 0.4, 40), base + WATER, true));

    // The plinth and the pedestal stand square in the pool.
    let square = |s: &mut Scene, rgb: u32, wide: f32, low: f32, high: f32| {
        s.tinted(rgb, |b| {
            b.block(
                up(CENTRE, (low + high) / 2.0),
                Vec3::X,
                Vec3::new(wide, high - low, wide),
            )
        });
    };
    square(s, BLUE_PAINT, 1.35, 0.0, 0.52);
    square(s, IRON, 1.05, 0.52, 0.6);
    square(s, IRON, 0.76, 0.6, 1.16);
    square(s, IRON, 0.92, 1.16, 1.26);
    for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let corner = CENTRE + Vec2::new(x, z);
        let at = |far: f32, y: f32| up(CENTRE.lerp(corner, far), y);
        // A bolt at each corner of the plate, and a leaf on each corner of the pedestal.
        s.mat(Mat::Metal).tuft(at(0.45, 0.62), Vec3::splat(0.04));
        bar(s, IRON, at(0.34, 1.26), at(0.4, 1.52), 0.09);
        s.tinted(IRON, |b| b.tuft(at(0.42, 1.55), Vec3::new(0.08, 0.07, 0.08)));
    }

    // The stem, turned in swells and collars.
    s.tinted(IRON, |b| {
        turned(
            b,
            base,
            &[
                (1.26, 0.32),
                (1.38, 0.2),
                (1.66, 0.28),
                (1.86, 0.17),
                (1.98, 0.21),
                (2.05, 0.16),
            ],
            16,
        );
        turned(
            b,
            base,
            &[
                (2.5, 0.26),
                (2.66, 0.2),
                (3.1, 0.1),
                (3.2, 0.16),
                (3.28, 0.1),
                (3.34, 0.13),
                (3.55, 0.12),
            ],
            14,
        );
        turned(
            b,
            base,
            &[(3.95, 0.14), (4.08, 0.08), (4.3, 0.06), (4.38, 0.1), (4.46, 0.09)],
            10,
        );
        turned(b, base, &[(4.6, 0.07), (4.74, 0.06), (TOP, 0.02)], 8);
    });

    for (number, bowl) in BOWLS.into_iter().enumerate() {
        let (rim, _, wide, count) = bowl;
        let profile = bowl_profile(bowl);
        s.tinted(IRON, |b| turned(b, base, &profile, count * 2));
        s.tinted(LIP, |b| {
            turned(
                b,
                base,
                &[
                    (rim - 0.04, wide + 0.005),
                    (rim + 0.015, wide + 0.02),
                    (rim + 0.05, wide - 0.05),
                ],
                count * 2,
            )
        });
        s.tinted(POOL, |b| {
            b.sheet(&round(CENTRE, wide - 0.11, count * 2), base + rim - 0.04, true)
        });
        for i in 0..count {
            // Scallops round the lip, and a flute under each.
            let lobe = out(i as f32, count, wide - 0.01);
            s.tinted(LIP, |b| {
                b.tuft(up(lobe, rim - 0.015), Vec3::new(wide * 0.11, 0.045, wide * 0.11))
            });
            for pair in profile[..4].windows(2) {
                let at = |(y, r): (f32, f32)| up(out(i as f32, count, r + 0.012), y);
                bar(s, IRON, at(pair[0]), at(pair[1]), wide * 0.07);
            }
            // Water drips from between the scallops to what is below.
            let (below, spread) = if number == 0 {
                (WATER, 0.3)
            } else {
                (BOWLS[number - 1].0 - 0.03, 0.12)
            };
            let from = out(i as f32 + 0.5, count, wide + 0.015);
            let to = out(i as f32 + 0.5, count, wide + spread);
            let at = |t: f32| up(from.lerp(to, t), rim - (rim - below) * t * t);
            for k in 0..4 {
                bar(s, FALLING, at(k as f32 / 4.0 + 0.02), at((k as f32 + 0.8) / 4.0), 0.022);
            }
            s.tinted(FOAM, |b| b.tuft(up(to, below + 0.01), Vec3::new(0.09, 0.035, 0.09)));
        }
    }

    // The froth at the top.
    for i in 0..14 {
        let turn = i as f32 * 2.4;
        let far = 0.02 + 0.006 * i as f32;
        let at = up(CENTRE + Vec2::from_angle(turn) * far, TOP + 0.34 - 0.022 * i as f32);
        s.tinted(FOAM, |b| b.tuft(at, Vec3::splat(0.05 + 0.004 * i as f32)));
    }
}

fn paint(s: &mut Scene, tile: IVec2) {
    s.paint_in(tile, Mat::Concrete, &round(CENTRE, WALK, 32), 6);
}

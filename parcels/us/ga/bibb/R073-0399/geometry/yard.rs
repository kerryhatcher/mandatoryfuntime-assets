//! The tracks behind the station and the three platforms between them, as in the heyday: eight through tracks on level fill,
//! low platforms of concrete, and over each a "butterfly" shed, a shallow V of a roof on one row of steel posts.
//!
//! Places are from the track plan in the Railway Age Gazette of 30 March 1917 and hold to about a metre: the openings in the
//! deck over Poplar Street, which are still there, agree. Tracks 7 and 8 are from captions of 1951 and 1958. Tracks 4, 7 and 8
//! go on over Poplar Street, and the others, which have no bridge today, end before it.
//!
//! How long and wide the sheds were is measured from a map and not from the ground. It draws only the roofs, so that the
//! platforms ended with them at the street is inferred. The map: Sanborn Map Company, Insurance Maps of Macon, Georgia, 1924, volume 1, sheets 63 and 65 (Digital Library of Georgia),
//! at 50 feet to the inch and to about a metre. It shows the three sheds as built, "steel frames, wood roofs", and no fourth.

use std::ops::Range;

use super::*;

/// The height of the ground at the tracks, as the survey has it from -2.3 to -3.0, and of the platforms' floors.
pub(super) const TRACKS_AT: f32 = -2.6;
pub(super) const PLATFORM_AT: f32 = TRACKS_AT + 0.4;
/// The middles of the platforms along x, and half their width.
pub(super) const PLATFORMS: [f32; 3] = [618.5, 631.2, 644.1];
pub(super) const HALF: f32 = 2.8;
/// Where they begin and end: in the north by the track plan of 1917, in the south with the sheds.
pub(super) const ENDS: [Range<f32>; 3] = [-32.0..SHED.end, -32.0..SHED.end, -20.0..SHED.end];
/// Where the sheds begin and end and the reach of each wing, by the map of 1924. How far apart their posts are is a guess.
const SHED: Range<f32> = 6.0..316.0;
const WING: f32 = 3.35;
const BAY: f32 = 6.0;
/// The undersides of the roof over the platform: in the middle, and at the edges.
const LOW: f32 = 3.7;
const HIGH: f32 = 4.3;

/// Where the eight through tracks cross the passage, west to east. The tracks themselves, and how they join those of today to the
/// north and the south, are in `data/track-fixes.txt`.
const TRACKS: [f32; 8] = [614.2, 622.6, 627.2, 635.4, 640.0, 648.2, 652.5, 661.1];

/// The fill that is level, and over how many metres it runs out into the ground round it.
const LEVEL: [[f32; 4]; 2] = [[607.6, -40.0, 655.0, 306.0], [655.0, 40.0, 663.5, 306.0]];
const RUN_OUT: f32 = 6.0;

/// The ground of the yard. The survey of 2018 has it within half a metre of this, with ruts and banks of later years, and the
/// east side falls off where track 8 lay.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let away = |[x0, z0, x1, z1]: [f32; 4]| p.distance(p.clamp(Vec2::new(x0, z0), Vec2::new(x1, z1)));
    let t = (away(LEVEL[0]).min(away(LEVEL[1])) / RUN_OUT).min(1.0);
    TRACKS_AT + (natural - TRACKS_AT) * t * t * (3.0 - 2.0 * t)
}

/// The floor of a platform, round the openings of its two stairs.
fn decks(i: usize) -> Vec<[f32; 4]> {
    let x = PLATFORMS[i];
    let [north, south] = platform::stairs(x);
    let (a, b) = (x - HALF, x + HALF);
    let mut decks = vec![
        [a, ENDS[i].start, b, north[1]],
        [a, north[3], b, south[1]],
        [a, south[3], b, ENDS[i].end],
    ];
    for [x0, z0, x1, z1] in [north, south] {
        decks.extend([[a, z0, x0, z1], [x1, z0, b, z1]]);
    }
    decks
}

/// Where the posts of a shed stand along z. There is none in the openings of the stairs.
fn posts() -> impl Iterator<Item = f32> {
    let bays = |to: f32| ((to - MIDDLE).abs() - 1.0) / BAY;
    let (north, south) = (bays(SHED.start) as i32, bays(SHED.end) as i32);
    let holes = platform::stairs(0.0);
    (-north..=south)
        .map(|k| MIDDLE + k as f32 * BAY)
        .filter(move |z| holes.iter().all(|h| *z < h[1] - 0.4 || *z > h[3] + 0.4))
}

/// The enamel shades under a shed, one in every bay, on each side in turn: how far aside of its middle, how high over the platform, and where along it.
fn shades() -> impl Iterator<Item = Vec3> {
    posts()
        .enumerate()
        .map(|(k, z)| Vec3::new(if k % 2 == 0 { 1.7 } else { -1.7 }, LOW - 0.05, z + BAY / 2.0))
}

impl Scene {
    pub(super) fn station_yard(&mut self) {
        for i in 0..PLATFORMS.len() {
            for plan in decks(i) {
                self.fill(Mat::Concrete, plan, TRACKS_AT - 0.1, PLATFORM_AT);
            }
            // South of the level fill the ground falls away a little under the platform's end.
            self.fill(
                Mat::Concrete,
                [PLATFORMS[i] - HALF, 304.0, PLATFORMS[i] + HALF, ENDS[i].end],
                TRACKS_AT - 0.6,
                TRACKS_AT - 0.1,
            );
            self.station_shed(PLATFORMS[i]);
        }
        self.station_tracks_over_passage();
    }

    /// A butterfly shed: the V of its roof, one row of posts, and from each post curved brackets along and across.
    fn station_shed(&mut self, x: f32) {
        let p = |aside: f32, y: f32, z: f32| Vec3::new(x + aside, PLATFORM_AT + y, z);
        let (z0, z1) = (SHED.start, SHED.end);
        for side in [-1.0, 1.0] {
            let wing = side * WING;
            // Boards below, dark roofing above, and a deeper edge.
            let under = [p(0.0, LOW, z0), p(wing, HIGH, z0), p(wing, HIGH, z1), p(0.0, LOW, z1)];
            self.mat(Mat::Bark).quad(under, Vec3::NEG_Y);
            self.mat(Mat::Roof).quad(under.map(|q| q + Vec3::Y * 0.14), Vec3::Y);
            self.fill(
                Mat::Charcoal,
                [
                    (x + wing).min(x + wing - side * 0.06),
                    z0,
                    (x + wing).max(x + wing - side * 0.06),
                    z1,
                ],
                PLATFORM_AT + HIGH - 0.12,
                PLATFORM_AT + HIGH + 0.2,
            );
            // The dark triangle at each end.
            for (z, out) in [(z0, Vec3::NEG_Z), (z1, Vec3::Z)] {
                self.mat(Mat::Charcoal)
                    .triangle([p(0.0, LOW, z), p(wing, HIGH, z), p(wing, HIGH + 0.2, z)], out);
                self.mat(Mat::Charcoal)
                    .triangle([p(0.0, LOW, z), p(wing, HIGH + 0.2, z), p(0.0, LOW + 0.2, z)], out);
            }
        }
        for z in [z0, z1] {
            let out = if z == z0 { Vec3::NEG_Z } else { Vec3::Z };
            self.letters(
                Mat::Trim,
                "CAUTION",
                p(0.0, LOW + 0.1, z) + out * 0.02,
                Vec3::Y.cross(out),
                out,
                0.02,
            );
        }
        self.fill(
            Mat::Metal,
            [x - 0.09, z0, x + 0.09, z1],
            PLATFORM_AT + LOW - 0.22,
            PLATFORM_AT + LOW,
        );
        for z in posts() {
            self.fill(
                Mat::Concrete,
                [x - 0.3, z - 0.3, x + 0.3, z + 0.3],
                PLATFORM_AT,
                PLATFORM_AT + 0.06,
            );
            self.fill(
                Mat::Metal,
                [x - 0.12, z - 0.12, x + 0.12, z + 0.12],
                PLATFORM_AT + 0.06,
                PLATFORM_AT + LOW - 0.22,
            );
            for way in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
                // A quarter of an arch: along the platform it meets that of the next post.
                let (reach, top) = if way.x == 0.0 {
                    (BAY / 2.0, LOW - 0.25)
                } else {
                    (WING * 0.85, LOW + (HIGH - LOW) * 0.85 - 0.08)
                };
                let bend = |k: usize| {
                    let (sin, cos) = (k as f32 * PI / 8.0).sin_cos();
                    p(0.0, 1.9 + (top - 1.9) * sin, z) + way * (0.1 + (reach - 0.1) * (1.0 - cos))
                };
                for k in 0..4 {
                    self.rod(Mat::Metal, bend(k), bend(k + 1), 0.1);
                }
            }
        }
        for shade in shades() {
            let at = p(shade.x, shade.y, shade.z);
            self.mat(Mat::Ivy).tuft(at, Vec3::new(0.24, 0.07, 0.24));
            self.mat(Mat::SignGlow)
                .tuft(at - Vec3::Y * 0.06, Vec3::new(0.12, 0.07, 0.12));
        }
    }

    /// Over the passage the ground is cut away, and the map's tracks with it. Here is its roof, with ballast and tracks.
    fn station_tracks_over_passage(&mut self) {
        let [x0, z0, x1, z1] = platform::PASSAGE;
        let mut from = x0;
        for x in PLATFORMS.into_iter().chain([f32::MAX]) {
            let to = (x - HALF).min(x1);
            if to > from {
                self.fill(Mat::Dirt, [from, z0, to, z1], TRACKS_AT - 0.3, TRACKS_AT);
            }
            from = x + HALF;
        }
        for x in TRACKS.into_iter().filter(|x| *x < x1) {
            for i in 0..((z1 - z0) / 0.9) as i32 {
                let z = z0 + 0.3 + i as f32 * 0.9;
                self.fill(
                    Mat::Bark,
                    [x - 1.25, z, x + 1.25, z + 0.25],
                    TRACKS_AT,
                    TRACKS_AT + 0.015,
                );
            }
            for aside in [-0.72, 0.72] {
                self.fill(
                    Mat::Steel,
                    [x + aside - 0.045, z0, x + aside + 0.045, z1],
                    TRACKS_AT,
                    TRACKS_AT + 0.03,
                );
            }
        }
    }
}

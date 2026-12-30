//! Where the roads of the map meet. Each road is only a line with a width, so this finds where
//! one must leave off its paint for another that crosses it, and where their kerbs make a corner
//! that is rounded off. The traced streets of downtown have their junctions drawn by hand.

use std::f32::consts::{PI, TAU};

use glam::{IVec2, Vec2};
use std::collections::HashMap;

use crate::{
    batch::contains,
    map::{Road, distance_to_line},
};

/// The radius of a kerb round a corner.
const RADIUS: f32 = 4.0;
/// The pavement on each side of a road, as `city.rs` draws it.
const PAVEMENT: f32 = 2.2;
/// Two roads this far off each other's line cross, and are not one road going on.
const ACROSS: f32 = 0.5;
/// The side of the squares that the stretches are kept by.
const SQUARE: f32 = 25.0;

#[derive(Clone, Copy)]
struct Stretch {
    a: Vec2,
    b: Vec2,
    half: f32,
    marked: bool,
    sidewalks: bool,
}

impl Stretch {
    fn way(&self) -> Vec2 {
        (self.b - self.a).normalize_or_zero()
    }
}

/// The straight stretches of the roads in one part of town.
pub struct Junctions {
    all: Vec<Stretch>,
    squares: HashMap<IVec2, Vec<usize>>,
}

/// A corner between two roads: the asphalt that rounds it off, and the pavement behind that.
pub struct Corner {
    /// The middle of the curve, and its radius. The pavement is on the side of the middle.
    pub centre: Vec2,
    pub radius: f32,
    /// Where the middles of the two roads cross.
    pub at: Vec2,
    pub asphalt: Vec<[f32; 2]>,
    pub walk: Option<Vec<[f32; 2]>>,
}

/// How far along the line through `p` going `u` the line through `q` going `v` crosses it.
fn meet(p: Vec2, u: Vec2, q: Vec2, v: Vec2) -> f32 {
    (q - p).perp_dot(v) / u.perp_dot(v)
}

fn squares(low: Vec2, high: Vec2) -> impl Iterator<Item = IVec2> {
    let (low, high) = ((low / SQUARE).floor().as_ivec2(), (high / SQUARE).floor().as_ivec2());
    (low.y..=high.y).flat_map(move |j| (low.x..=high.x).map(move |i| IVec2::new(i, j)))
}

impl Corner {
    /// Whether the asphalt of the corner and something with this outline cover the same ground.
    pub fn hits(&self, outline: &[[f32; 2]]) -> bool {
        self.asphalt.iter().any(|&p| contains(outline, p.into()))
            || outline.iter().any(|&p| contains(&self.asphalt, p.into()))
    }
}

impl Junctions {
    pub fn new<'a>(roads: impl Iterator<Item = &'a Road>) -> Self {
        let mut this = Self {
            all: Vec::new(),
            squares: HashMap::default(),
        };
        for road in roads {
            for pair in road.points.windows(2) {
                let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
                let marked = road.lanes != Default::default();
                for square in squares(a.min(b), a.max(b)) {
                    this.squares.entry(square).or_default().push(this.all.len());
                }
                this.all.push(Stretch {
                    a,
                    b,
                    half: road.width / 2.0,
                    marked,
                    sidewalks: road.sidewalks,
                });
            }
        }
        this
    }

    /// The stretches that may come within `margin` of the box from `low` to `high`, each once.
    fn near(&self, low: Vec2, high: Vec2, margin: f32) -> Vec<Stretch> {
        let mut found: Vec<usize> = squares(low - margin, high + margin)
            .filter_map(|square| self.squares.get(&square))
            .flatten()
            .copied()
            .collect();
        found.sort_unstable();
        found.dedup();
        found.into_iter().map(|i| self.all[i]).collect()
    }

    /// The road that runs about `way` closest by `p`, if one passes it.
    fn passing(&self, p: Vec2, way: Vec2, marked: bool) -> Option<Stretch> {
        let off = |s: &Stretch| distance_to_line(p, s.a, s.b);
        let along = self
            .near(p, p, 3.0)
            .into_iter()
            .filter(|s| (s.marked || !marked) && s.way().perp_dot(way).abs() < ACROSS && off(s) < 3.0);
        along.min_by(|a, b| off(a).total_cmp(&off(b)))
    }

    /// The parts of the line from `from` to `to`, along a road `width` wide, that are not on the
    /// asphalt of a marked road that goes across it. A road that only ends on this one does not.
    pub fn clear(&self, from: Vec2, to: Vec2, width: f32) -> Vec<(Vec2, Vec2)> {
        let (way, length) = ((to - from).normalize_or_zero(), from.distance(to));
        let across: Vec<Stretch> = self
            .near(from.min(to), from.max(to), 15.0)
            .into_iter()
            .filter(|s| s.marked && s.way().perp_dot(way).abs() > ACROSS)
            .filter(|s| {
                let x = from + way * meet(from, way, s.a, s.way());
                let beyond = s.way() * (width / 2.0 + 3.0);
                distance_to_line(x, from, to) < 2.0 * s.half + width
                    && [beyond, -beyond]
                        .into_iter()
                        .all(|to| self.passing(x + to, s.way(), true).is_some())
            })
            .collect();
        if across.is_empty() {
            return vec![(from, to)];
        }
        let steps = (length / 0.25).ceil().max(1.0) as usize;
        let at = |i: usize| from.lerp(to, i as f32 / steps as f32);
        let mut parts: Vec<(Vec2, Vec2)> = Vec::new();
        let mut open = false;
        for i in 0..steps {
            let middle = (at(i) + at(i + 1)) / 2.0;
            let seen = !across.iter().any(|s| distance_to_line(middle, s.a, s.b) < s.half);
            match parts.last_mut() {
                Some(last) if seen && open => last.1 = at(i + 1),
                _ if seen => parts.push((at(i), at(i + 1))),
                _ => (),
            }
            open = seen;
        }
        parts
    }

    /// The corners where streets meet. Ways with no pavement on either side are left square.
    /// Only those whose roads cross at a place that `wanted` takes are worked out.
    pub fn corners(&self, wanted: impl Fn(Vec2) -> bool) -> Vec<Corner> {
        let mut corners: Vec<Corner> = Vec::new();
        // The crossings seen so far, by the squares they are in.
        let mut done: HashMap<IVec2, Vec<Vec2>> = HashMap::default();
        for (n, a) in self.all.iter().enumerate() {
            for i in squares(a.a.min(a.b) - 1.0, a.a.max(a.b) + 1.0)
                .filter_map(|square| self.squares.get(&square))
                .flatten()
                .copied()
                .filter(|&i| i > n)
            {
                let b = self.all[i];
                let (da, db) = (a.way(), b.way());
                if !(a.sidewalks || b.sidewalks) || da.perp_dot(db).abs() <= ACROSS {
                    continue;
                }
                let (along_a, along_b) = (meet(a.a, da, b.a, db), meet(b.a, db, a.a, da));
                // Simplifying the lines may have pulled a road that ends on another just short of it.
                let on = |t: f32, s: &Stretch| (-0.5..=s.a.distance(s.b) + 0.5).contains(&t);
                let at = a.a + da * along_a;
                if !on(along_a, a)
                    || !on(along_b, &b)
                    || !wanted(at)
                    || squares(at - 1.5, at + 1.5)
                        .filter_map(|square| done.get(&square))
                        .flatten()
                        .any(|p| p.distance(at) < 1.5)
                {
                    continue;
                }
                done.entry((at / SQUARE).floor().as_ivec2()).or_default().push(at);
                let sine = da.perp_dot(db).abs();
                for (u, v) in [(da, db), (da, -db), (-da, db), (-da, -db)] {
                    // Each way out of the junction may be its own road, with its own width.
                    let (Some(out_a), Some(out_b)) = (
                        self.passing(at + u * (b.half / sine + RADIUS), u, false),
                        self.passing(at + v * (a.half / sine + RADIUS), v, false),
                    ) else {
                        continue;
                    };
                    let (asphalt, centre) = fillet(at, (u, out_a.half), (v, out_b.half), RADIUS);
                    let walk = (out_a.sidewalks && out_b.sidewalks).then(|| {
                        fillet(
                            at,
                            (u, out_a.half + PAVEMENT),
                            (v, out_b.half + PAVEMENT),
                            RADIUS - PAVEMENT,
                        )
                        .0
                    });
                    corners.push(Corner {
                        centre,
                        radius: RADIUS,
                        at,
                        asphalt,
                        walk,
                    });
                }
            }
        }
        corners
    }
}

/// What a curve of `radius` adds to the corner between two kerbs: those of the roads that leave
/// `at` going `u` and `v`, each with its half width.
fn fillet(at: Vec2, (u, half_u): (Vec2, f32), (v, half_v): (Vec2, f32), radius: f32) -> (Vec<[f32; 2]>, Vec2) {
    // Each kerb is on the side of its road that faces the other.
    let inward = |way: Vec2, other: Vec2| way.perp() * way.perp().dot(other).signum();
    let (p, q) = (at + inward(u, v) * half_u, at + inward(v, u) * half_v);
    let corner = p + u * meet(p, u, q, v);
    let half = u.angle_to(v).abs() / 2.0;
    let middle = (u + v).normalize();
    let centre = corner + middle * radius / half.sin();
    let tangent = radius / half.tan();
    let (first, last) = (corner + u * tangent - centre, corner + v * tangent - centre);
    let turn = (last.to_angle() - first.to_angle() + PI).rem_euclid(TAU) - PI;
    // The point of the corner reaches a little into the roads, so that no gap shows.
    let mut outline = vec![corner - middle * 0.05];
    outline.extend((0..=6).map(|i| centre + Vec2::from_angle(first.to_angle() + turn * i as f32 / 6.0) * radius));
    // The game draws only outlines with a positive area.
    if (1..outline.len() - 1)
        .map(|i| (outline[i] - outline[0]).perp_dot(outline[i + 1] - outline[0]))
        .sum::<f32>()
        < 0.0
    {
        outline.reverse();
    }
    (outline.into_iter().map(Into::into).collect(), centre)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Lanes;

    fn road(width: f32, marked: bool, points: &[[f32; 2]]) -> Road {
        let lanes = Lanes {
            against: marked as u8,
            along: marked as u8,
            middle: false,
        };
        Road {
            points: points.to_vec(),
            width,
            lanes,
            sidewalks: true,
        }
    }

    fn junctions(roads: &[Road]) -> Junctions {
        Junctions::new(roads.iter())
    }

    /// How much of the line from (-20, z) to (20, z) gets painted.
    fn painted(j: &Junctions, z: f32) -> f32 {
        j.clear(Vec2::new(-20.0, z), Vec2::new(20.0, z), 10.0)
            .iter()
            .map(|(a, b)| a.distance(*b))
            .sum()
    }

    const ALONG_X: [[f32; 2]; 2] = [[-30.0, 0.0], [30.0, 0.0]];

    #[test]
    fn paint_stops_where_a_marked_road_goes_across() {
        let j = junctions(&[
            road(10.0, true, &ALONG_X),
            road(8.0, true, &[[0.0, -30.0], [0.0, 30.0]]),
        ]);
        // The crossing road is 8 m wide.
        assert!((painted(&j, 1.0) - 32.0).abs() < 0.5, "{} m painted", painted(&j, 1.0));
        assert!(
            j.clear(Vec2::new(-20.0, 0.0), Vec2::new(20.0, 0.0), 10.0)
                .iter()
                .all(|(a, b)| a.x.min(b.x).abs() >= 3.8)
        );
    }

    #[test]
    fn a_road_cut_in_pieces_still_goes_across() {
        let pieces = [
            road(8.0, true, &[[0.0, -30.0], [0.0, 0.2]]),
            road(8.0, true, &[[0.0, 0.2], [0.0, 30.0]]),
        ];
        let [a, b] = pieces;
        let j = junctions(&[road(10.0, true, &ALONG_X), a, b]);
        assert!((painted(&j, 0.0) - 32.0).abs() < 0.5, "{} m painted", painted(&j, 0.0));
    }

    #[test]
    fn a_main_road_keeps_its_lines_past_a_side_road() {
        // One that ends here, and one without paint that goes across.
        let stem = junctions(&[road(10.0, true, &ALONG_X), road(8.0, true, &[[0.0, 0.0], [0.0, 30.0]])]);
        let lane = junctions(&[
            road(10.0, true, &ALONG_X),
            road(8.0, false, &[[0.0, -30.0], [0.0, 30.0]]),
        ]);
        assert_eq!(painted(&stem, 0.0), 40.0);
        assert_eq!(painted(&lane, 0.0), 40.0);
        // The road that ends there stops its own paint at the kerb of the main one.
        let own = stem.clear(Vec2::new(0.0, 0.0), Vec2::new(0.0, 20.0), 8.0);
        assert_eq!(own.len(), 1);
        assert!((own[0].0.y - 5.0).abs() < 0.3, "starts at {}", own[0].0.y);
    }

    fn holds(outline: &[[f32; 2]], p: Vec2) -> bool {
        contains(outline, p)
    }

    #[test]
    fn a_crossroads_has_four_rounded_corners() {
        let j = junctions(&[
            road(10.0, true, &ALONG_X),
            road(8.0, true, &[[0.0, -30.0], [0.0, 30.0]]),
        ]);
        let corners = j.corners(|_| true);
        assert_eq!(corners.len(), 4);
        for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            // The kerbs meet 4 m along x and 5 m along z from the middle.
            let near = Vec2::new(sx * 4.5, sz * 5.5);
            let far = Vec2::new(sx * 7.0, sz * 8.0);
            assert!(
                corners.iter().any(|c| holds(&c.asphalt, near)),
                "square corner at {near}"
            );
            assert!(!corners.iter().any(|c| holds(&c.asphalt, far)), "asphalt at {far}");
            assert!(
                corners
                    .iter()
                    .any(|c| c.walk.as_ref().is_some_and(|w| holds(w, Vec2::new(sx * 6.5, sz * 7.5)))),
                "no pavement behind the corner"
            );
        }
        // The game draws only outlines that go one way round.
        for outline in corners
            .iter()
            .flat_map(|c| [Some(&c.asphalt), c.walk.as_ref()])
            .flatten()
        {
            let p: Vec<Vec2> = outline.iter().map(|&p| p.into()).collect();
            assert!(
                (1..p.len() - 1)
                    .map(|i| (p[i] - p[0]).perp_dot(p[i + 1] - p[0]))
                    .sum::<f32>()
                    > 0.0
            );
        }
    }

    #[test]
    fn each_corner_fits_the_road_on_its_own_side() {
        // Two roads that end on the main one from opposite sides, one wider than the other.
        for wider_first in [true, false] {
            let mut sides = vec![
                road(12.0, true, &[[0.0, 0.0], [0.0, 30.0]]),
                road(6.0, true, &[[0.0, -30.0], [0.0, 0.0]]),
            ];
            if !wider_first {
                sides.reverse();
            }
            sides.push(road(10.0, true, &ALONG_X));
            let corners = junctions(&sides).corners(|_| true);
            for near in [
                Vec2::new(6.5, 5.5),
                Vec2::new(-6.5, 5.5),
                Vec2::new(3.5, -5.5),
                Vec2::new(-3.5, -5.5),
            ] {
                assert!(
                    corners.iter().any(|c| holds(&c.asphalt, near)),
                    "square corner at {near}"
                );
            }
        }
    }

    #[test]
    fn a_side_road_has_two_corners_and_a_bend_has_none() {
        let tee = junctions(&[road(10.0, true, &ALONG_X), road(8.0, false, &[[0.0, 0.0], [0.0, 30.0]])]);
        assert_eq!(tee.corners(|_| true).len(), 2);
        assert!(
            tee.corners(|_| true)
                .iter()
                .all(|c| c.asphalt.iter().all(|p| p[1] > 0.0))
        );
        let bend = junctions(&[
            road(10.0, true, &[[-30.0, 0.0], [0.0, 0.0]]),
            road(10.0, true, &[[0.0, 0.0], [30.0, 4.0]]),
        ]);
        assert!(bend.corners(|_| true).is_empty());
    }
}

//! Railroad surfaces adapted from mandatoryfuntime 4efa1650, src/city.rs.
// Copyright 2026 Kerry Hatcher (MIT).
use super::{network::SurfacePlan, *};
use crate::map::{Bridge, Deck, Lanes, Pier};

const HALF_GAUGE: f32 = 0.72;
const RAIL: f32 = 0.09;
const TIES: (f32, f32) = (0.25, 0.9);
const TIE_WIDTH: f32 = 2.5;

impl Scene {
    fn track(&mut self, plan: &[[f32; 2]]) {
        self.strip(Mat::Dirt, plan, 3.4, -1);
        self.dashes(Mat::Bark, plan, TIES, 0., TIE_WIDTH, 0);
        for side in [-HALF_GAUGE, HALF_GAUGE] {
            self.strip(Mat::Steel, &offset(plan, side), RAIL, 1);
        }
    }

    // Above a passage the sleepers and rails have thickness. The station
    // owns the underlying slab. Its cellar cuts the ordinary ground paint.
    fn passage_track(&mut self, x: f32, [x0, z0, x1, z1]: [f32; 4], y: f32) {
        assert!((x0..x1).contains(&x));
        for i in 0..((z1 - z0) / TIES.1) as i32 {
            let z = z0 + 0.3 + i as f32 * TIES.1;
            self.fill(
                Mat::Bark,
                [x - TIE_WIDTH / 2., z, x + TIE_WIDTH / 2., z + TIES.0],
                y,
                y + 0.015,
            );
        }
        for side in [-HALF_GAUGE, HALF_GAUGE] {
            self.fill(
                Mat::Steel,
                [x + side - RAIL / 2., z0, x + side + RAIL / 2., z1],
                y,
                y + 0.03,
            );
        }
    }

    fn rail_deck(&mut self, bridge: &Bridge, supported: bool) {
        let half = bridge.width / 2.;
        if !supported {
            self.band(Mat::Dirt, bridge, (-half, half), (-0.4, 0.), |_| true);
            for side in [-half, half] {
                self.band(Mat::Steel, bridge, (side - 0.12, side + 0.12), (-1.3, 0.7), |i| {
                    let p = bridge.line[i].midpoint(bridge.line[i + 1]);
                    p.y - map::ground(p.xz()) > 1.2
                });
            }
        } else {
            // Poplar has a complete supporting deck in the bus station.
            // Only the wearing course follows the surveyed track profile.
            self.band(Mat::Dirt, bridge, (-half, half), (-0.05, 0.), |_| true);
        }
        self.deck_dashes(Mat::Bark, bridge, TIES, 0., TIE_WIDTH, 0.02);
        for side in [-HALF_GAUGE, HALF_GAUGE] {
            self.band(
                Mat::Steel,
                bridge,
                (side - RAIL / 2., side + RAIL / 2.),
                (0., 0.1),
                |_| true,
            );
        }
    }
}

fn draw(scene: &mut Scene, recipe: &serde_json::Value) {
    let xyz: Vec<[f32; 3]> = serde_json::from_value(recipe["xyz"].clone()).expect("rail XYZ");
    assert!(xyz.len() >= 2);
    if let Some(width) = recipe["width"].as_f64() {
        let width = width as f32;
        let line: Vec<_> = xyz.into_iter().map(|[x, y, z]| vec3(x, y + GROUND_Y, z)).collect();
        let (lo, hi) = line
            .iter()
            .fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p.xz()), b.max(p.xz())));
        let bridge = Bridge {
            deck: Deck::Rail,
            line,
            width,
            bounds: [lo - width, hi + width],
            lanes: Lanes {
                against: 0,
                along: 0,
                middle: false,
            },
        };
        scene.rail_deck(&bridge, recipe["supported"].as_bool().expect("deck ownership"));
        let piers: Vec<[f32; 5]> = serde_json::from_value(recipe["piers"].clone()).expect("bridge piers");
        for [width, heading, x, y, z] in piers {
            scene.bridge_pier(&Pier {
                width,
                heading,
                top: vec3(x, y + GROUND_Y, z),
            });
        }
    } else {
        // Surveyed Y is already part of trackbeds::level and parcel grading.
        let plan: Vec<_> = xyz.into_iter().map(|[x, _, z]| [x, z]).collect();
        scene.track(&plan);
        if recipe["passage"] == true {
            let (roof, y) = parcels::terminal_station::yard::passage_top();
            let [x, _] = plan
                .iter()
                .copied()
                .find(|p| (roof[1]..roof[3]).contains(&p[1]))
                .expect("track over passage");
            scene.passage_track(x, roof, y);
        }
    }
}

pub fn extract() {
    network::extract_with(draw);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passage_carries_two_rails_and_twelve_sleepers_above_the_cut() {
        let (roof, y) = parcels::terminal_station::yard::passage_top();
        let mut s = Scene::default();
        s.passage_track(635.4, roof, y);
        assert_eq!(s.mat(Mat::Bark).indices.len(), 12 * 36);
        assert_eq!(s.mat(Mat::Steel).indices.len(), 2 * 36);
        for [x, _, z] in &s.mat(Mat::Steel).positions {
            assert!(((x - 635.4).abs() - 0.72).abs() < 0.046);
            assert!((z - roof[1]).abs().min((z - roof[3]).abs()) < 0.001);
        }
    }

    #[test]
    fn supported_deck_keeps_rail_height_and_omits_girders() {
        let mut s = Scene::default();
        draw(
            &mut s,
            &serde_json::json!({"xyz":[[0,2,0],[0,2,9]],"width":4.6,"supported":true,"piers":[]}),
        );
        assert!(s.mat(Mat::Concrete).positions.is_empty());
        assert_eq!(s.mat(Mat::Bark).indices.len(), 10 * 6);
        assert_eq!(s.mat(Mat::Steel).indices.len(), 2 * 4 * 6);
        for [x, y, _] in &s.mat(Mat::Steel).positions {
            assert!((x.abs() - 0.72).abs() < 0.046);
            assert!((y - 1.95).abs().min((y - 2.05).abs()) < 0.001);
        }
    }
}

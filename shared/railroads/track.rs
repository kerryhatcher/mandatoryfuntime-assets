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
        // Ballast fills the recess in the supporting structure. The bus
        // station already provides the beams and piers under Poplar.
        self.band(Mat::Dirt, bridge, (-half, half), (-0.4, 0.), |_| true);
        if !supported {
            for side in [-half, half] {
                self.band(Mat::Steel, bridge, (side - 0.12, side + 0.12), (-1.3, 0.7), |i| {
                    let p = bridge.line[i].midpoint(bridge.line[i + 1]);
                    p.y - map::ground(p.xz()) > 1.2
                });
            }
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
        let mut line: Vec<_> = xyz.into_iter().map(|[x, y, z]| vec3(x, y + GROUND_Y, z)).collect();
        if let Some(landing) = recipe.get("landing_xz") {
            let [x, z]: [f32; 2] = serde_json::from_value(landing.clone()).expect("bridge landing");
            line.push(vec3(x, map::ground(vec2(x, z)), z));
        }
        let (lo, hi) = line
            .iter()
            .fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p.xz()), b.max(p.xz())));
        let bridge = Bridge {
            deck: Deck::Rail,
            line,
            width,
            bounds: [lo - width, hi + width],
            lanes: Lanes::default(),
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
            // The surveyed bed sits 5 cm below the historic roof. Bring
            // the painted steel up to the tops of the solid rails at the cut.
            for [_, height, z] in &mut scene.mat(Mat::Steel).positions {
                let distance = (*z - roof[1]).abs().min((*z - roof[3]).abs());
                *height += (y + 0.03 - *height) * (1. - distance / 2.).max(0.);
            }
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

    fn pilot(key: &str) -> Scene {
        let tile = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../railroads/us/ga/bibb/network/rails-x0-z0.jsonl");
        let record = std::fs::read_to_string(tile)
            .unwrap()
            .lines()
            .map(|row| serde_json::from_str::<serde_json::Value>(row).unwrap())
            .find(|record| record[0] == key)
            .unwrap();
        let mut s = Scene {
            one_tile: true,
            fine: true,
            ..Scene::default()
        };
        draw(&mut s, &record[1]);
        s
    }

    #[test]
    fn both_rails_reach_the_ground_cut_and_sleepers_clear_the_poplar_roof() {
        let mut bus = Scene {
            one_tile: true,
            fine: true,
            ..Scene::default()
        };
        bus.bus_station_shell();
        let roof = bus
            .mat(Mat::Dirt)
            .positions
            .iter()
            .filter(|[x, _, z]| *x > 634. && (316.0..=340.).contains(z))
            .map(|v| v[1])
            .reduce(f32::max)
            .unwrap();
        for number in [4, 7, 8] {
            let mut bridge = pilot(&format!("rail-poplar-{number}"));
            let mut south = pilot(&format!("rail-terminal-{number}-south"));
            let sleepers = &bridge.mat(Mat::Bark).positions;
            assert!(!sleepers.is_empty() && sleepers.iter().all(|p| p[1] > roof));
            let steel = &bridge.mat(Mat::Steel).positions;
            for [x, _, z] in &south.mat(Mat::Steel).positions {
                if (*z - 340.).abs() < 0.001 {
                    assert!(
                        steel.iter().any(|p| p[2] >= 340. && (p[0] - x).abs() < 0.1),
                        "rail {number} stops short at {x}"
                    );
                }
            }
            assert!(steel.iter().filter(|p| p[2] >= 340.).count() >= 8);
        }
    }

    #[test]
    fn painted_rails_meet_the_solid_passage_rails() {
        let (roof, y) = parcels::terminal_station::yard::passage_top();
        for number in 1..=5 {
            let mut s = pilot(&format!("rail-terminal-{number}"));
            let steel = &s.mat(Mat::Steel).positions;
            for edge in [roof[1], roof[3]] {
                let near: Vec<_> = steel.iter().filter(|p| (p[2] - edge).abs() < 0.002).collect();
                assert!(near.len() > 8);
                assert!(near.iter().all(|p| p[1] >= y - 0.001 && p[1] <= y + 0.031));
            }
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

//! Standalone Macon exterior mesh generator.
#![forbid(unsafe_code)]
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]
mod batch;
mod city;
mod fronts;
mod junctions;
mod map;
mod types;
const GROUND_Y: f32 = -0.05;
fn main() {
    city::layers::extract();
}

//! Commands are validated and applied exclusively on the window thread.
use anyhow::{Result, ensure};
use mft_movement::{Controller, Vec3};
use rmcp::schemars;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::mpsc;
use tokio::sync::oneshot;

pub type Request = (Command, oneshot::Sender<Result<Value>>);
pub type Sender = mpsc::SyncSender<Request>;
pub enum Command {
    State,
    Stop,
    Teleport(Teleport),
    Follow(Path),
}

#[derive(Clone, Copy, Debug, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Travel {
    Walk,
    Fly,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Waypoint {
    x: f32,
    /// Eye altitude in metres. Required for fly. Omit for walk.
    y: Option<f32>,
    z: f32,
    /// Optional final yaw in degrees. Zero faces -Z, positive turns left.
    yaw_deg: Option<f32>,
    /// Optional final pitch in degrees, positive up.
    pitch_deg: Option<f32>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Teleport {
    pub mode: Travel,
    pub target: Waypoint,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Path {
    mode: Travel,
    /// Ordered targets in `get_state` camera space. 1 to 256 entries.
    waypoints: Vec<Waypoint>,
    /// Metres per second. Default 4 walking, 18 flying.
    speed_mps: Option<f32>,
}

impl Waypoint {
    fn check(&self, mode: Travel, offset: Vec3, player: &Controller) -> Result<()> {
        ensure!(
            self.x.abs() <= 100_000. && self.z.abs() <= 100_000.,
            "X and Z must be within ±100000 m"
        );
        ensure!(
            self.pitch_deg.is_none_or(|p| p.to_radians().abs() <= 1.4),
            "Pitch must be within ±80.21 degrees"
        );
        ensure!(self.yaw_deg.is_none_or(f32::is_finite), "Invalid yaw");
        match mode {
            Travel::Walk => ensure!(self.y.is_none(), "Walk uses the floor. Omit y"),
            Travel::Fly => ensure!(
                self.y.is_some_and(|y| (0.04..=player.settings.ceiling
                    + player.settings.eye_height)
                    .contains(&(y + offset.y))),
                "Fly requires eye y between the preview floor and flight ceiling"
            ),
        }
        Ok(())
    }
    fn position(&self, offset: Vec3) -> Vec3 {
        Vec3::new(self.x, self.y.unwrap_or_default(), self.z) + offset
    }
    fn angles(&self, player: &mut Controller) {
        if let Some(yaw) = self.yaw_deg {
            player.yaw = yaw.rem_euclid(360.).to_radians();
        }
        if let Some(pitch) = self.pitch_deg {
            player.pitch = pitch.to_radians();
        }
    }
}

fn place(player: &mut Controller, mode: Travel, mut eye: Vec3, floor: &impl Fn(f32, f32) -> f32) {
    let ground = floor(eye.x, eye.z);
    eye.y = match mode {
        Travel::Walk => ground + player.settings.eye_height,
        Travel::Fly => eye.y.max(ground + 0.04),
    };
    player.feet = eye - Vec3::Y * player.settings.eye_height;
}

impl Teleport {
    pub fn apply(
        self,
        player: &mut Controller,
        offset: Vec3,
        floor: &impl Fn(f32, f32) -> f32,
    ) -> Result<()> {
        self.target.check(self.mode, offset, player)?;
        let eye = self.target.position(offset);
        if matches!(self.mode, Travel::Fly) {
            ensure!(
                eye.y + 0.0001 >= floor(eye.x, eye.z) + 0.04,
                "Requested eye is below the walkable floor"
            );
        }
        player.set_flying(matches!(self.mode, Travel::Fly));
        place(player, self.mode, eye, floor);
        self.target.angles(player);
        Ok(())
    }
}

pub struct Route {
    path: Path,
    offset: Vec3,
    next: usize,
    speed: f32,
    // Keep the commanded line independent of temporary terrain clearance.
    segment_start: Vec3,
    travelled: f64,
}
impl Route {
    pub fn start(
        path: Path,
        player: &mut Controller,
        offset: Vec3,
        floor: &impl Fn(f32, f32) -> f32,
    ) -> Result<Self> {
        ensure!(
            (1..=256).contains(&path.waypoints.len()),
            "Expected 1 to 256 waypoints"
        );
        let (default, max) = match path.mode {
            Travel::Walk => (player.settings.walk, player.settings.run),
            Travel::Fly => (player.settings.fly, player.settings.fly_fast),
        };
        let speed = path.speed_mps.unwrap_or(default);
        ensure!(
            (0.1..=max).contains(&speed),
            "Speed must be 0.1 to {max} m/s"
        );
        for target in &path.waypoints {
            target.check(path.mode, offset, player)?;
        }
        player.set_flying(matches!(path.mode, Travel::Fly));
        place(player, path.mode, player.eye(), floor);
        log::info!(
            "Started {:?} path with {} waypoints at {speed} m/s",
            path.mode,
            path.waypoints.len()
        );
        Ok(Self {
            path,
            offset,
            next: 0,
            speed,
            segment_start: player.eye(),
            travelled: 0.,
        })
    }
    pub fn status(&self) -> Value {
        json!({"mode":format!("{:?}",self.path.mode).to_lowercase(),"reached":self.next,"total":self.path.waypoints.len(),"speed_mps":self.speed})
    }
    pub fn advance(
        &mut self,
        player: &mut Controller,
        dt: f32,
        floor: &impl Fn(f32, f32) -> f32,
    ) -> bool {
        let target = &self.path.waypoints[self.next];
        let mut end = target.position(self.offset);
        if matches!(self.path.mode, Travel::Walk) {
            end.y = self.segment_start.y;
        }
        let delta = end - self.segment_start;
        let distance = delta.length();
        self.travelled += f64::from(self.speed * dt);
        let horizontal = delta.x.hypot(delta.z);
        if horizontal > 0.0001 {
            player.yaw = (-delta.x).atan2(-delta.z);
        }
        if distance > 0.0001 {
            player.pitch = delta.y.atan2(horizontal).clamp(-1.4, 1.4);
        }
        let arrived = f64::from(distance) <= self.travelled.max(0.0001);
        let eye = if arrived {
            end
        } else {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "interpolation fraction is in [0,1]"
            )]
            let t = (self.travelled / f64::from(distance)) as f32;
            self.segment_start.lerp(end, t)
        };
        place(player, self.path.mode, eye, floor);
        if arrived {
            self.segment_start = end;
            self.travelled = 0.;
            target.angles(player);
            self.next += 1;
            log::info!(
                "Reached waypoint {} of {} at eye {:?}",
                self.next,
                self.path.waypoints.len(),
                player.eye() - self.offset
            );
        }
        self.next == self.path.waypoints.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mft_movement::Mode;

    #[test]
    fn walk_on_slope_then_fly_in_model_space() -> Result<()> {
        let mut player = Controller::new(Vec3::ZERO);
        let floor = |x: f32, _z: f32| x * 0.5;
        let offset = Vec3::new(10., -20., 2.);
        let path = serde_json::from_value(json!({"mode":"walk","speed_mps":4,
            "waypoints":[{"x":-8,"z":-2},{"x":-6,"z":-2,"yaw_deg":90,"pitch_deg":-30}]}))?;
        let mut route = Route::start(path, &mut player, offset, &floor)?;
        assert!(!route.advance(&mut player, 0.25, &floor));
        assert_eq!(player.feet.x, 1.);
        assert!((player.feet.y - 0.5).abs() < 1e-5);
        assert!(!route.advance(&mut player, 0.25, &floor));
        assert!(route.advance(&mut player, 0.5, &floor));
        assert!((player.pitch.to_degrees() + 30.).abs() < 0.001);
        let before = player.eye();
        let path =
            serde_json::from_value(json!({"mode":"fly","waypoints":[{"x":-6,"y":30,"z":-2}]}))?;
        let mut route = Route::start(path, &mut player, offset, &floor)?;
        assert_eq!(player.mode(), Mode::Flying);
        assert!(player.eye().distance(before) < 1e-5);
        assert!(route.advance(&mut player, 1., &floor));
        assert!((player.eye() - offset).distance(Vec3::new(-6., 30., -2.)) < 1e-5);
        Ok(())
    }

    #[test]
    fn validate_before_moving() -> Result<()> {
        let mut player = Controller::new(Vec3::ZERO);
        let floor = |_: f32, _: f32| 0.;
        let invalid = serde_json::from_value(
            json!({"mode":"fly","waypoints":[{"x":1,"y":4,"z":2},{"x":2,"z":3}]}),
        )?;
        assert!(Route::start(invalid, &mut player, Vec3::ZERO, &floor).is_err());
        assert_eq!(player.mode(), Mode::Walking);
        let teleport: Teleport = serde_json::from_value(
            json!({"mode":"fly","target":{"x":3,"y":6,"z":2,"pitch_deg":10,"yaw_deg":-90}}),
        )?;
        teleport.apply(&mut player, Vec3::ZERO, &floor)?;
        assert_eq!(player.eye(), Vec3::new(3., 6., 2.));
        assert!((player.yaw.to_degrees() - 270.).abs() < 0.001);
        Ok(())
    }
}

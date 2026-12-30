//! Y-up first-person controls, in metres and seconds. Zero yaw faces -Z.
//! Motion follows the conventions in mandatoryfuntime's walk.rs, look.rs and fly.rs.
//!
//! ```
//! use mft_movement::{Controller, Input, Vec3};
//! let mut player = Controller::new(Vec3::ZERO);
//! let keys = Input { forward: 1., ..Input::default() };
//! player.step(keys, 0.25, |x, z| 0.0);
//! assert_eq!(player.eye(), Vec3::new(0., 1.6, -1.));
//! ```
pub use glam::{Vec2, Vec3};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// W minus S, D minus A and Space minus C, respectively.
    pub forward: f32,
    pub right: f32,
    pub up: f32,
    pub fast: bool,
    /// Relative pixels since last step, positive right and down.
    pub mouse: Vec2,
    /// Left minus right and up minus down, e.g. arrow keys.
    pub turn: Vec2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Walking,
    Flying,
    Landing,
}

/// Direction of forward and backward movement in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlightDirection {
    /// Follow the camera's yaw and pitch.
    Aim,
    /// Follow yaw alone, keeping the camera free to look up or down.
    Level,
}

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub eye_height: f32,
    pub walk: f32,
    pub run: f32,
    pub fly: f32,
    pub fly_fast: f32,
    pub max_horizontal: f32,
    pub ceiling: f32,
    pub lift: f32,
    pub mouse_sensitivity: f32,
    pub key_speed: f32,
    pub double_tap: Duration,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            eye_height: 1.6,
            walk: 4.,
            run: 8.,
            fly: 18.,
            fly_fast: 70.,
            max_horizontal: 600.,
            ceiling: 400.,
            lift: 4.,
            mouse_sensitivity: 0.0025,
            key_speed: 1.6,
            double_tap: Duration::from_millis(350),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Controller {
    pub settings: Settings,
    pub feet: Vec3,
    /// Radians. Positive yaw turns left and positive pitch looks up.
    pub yaw: f32,
    pub pitch: f32,
    mode: Mode,
    last_tap: Option<Duration>,
    smoothed_ground: Option<f32>,
}

impl Controller {
    #[must_use]
    pub fn new(feet: Vec3) -> Self {
        Self {
            feet,
            settings: Settings::default(),
            yaw: 0.,
            pitch: 0.,
            mode: Mode::Walking,
            last_tap: None,
            smoothed_ground: None,
        }
    }
    #[must_use]
    pub fn mode(&self) -> Mode {
        self.mode
    }
    #[must_use]
    pub fn eye(&self) -> Vec3 {
        self.feet + Vec3::Y * self.settings.eye_height
    }
    #[must_use]
    pub fn direction(&self) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        Vec3::new(
            -s * self.pitch.cos(),
            self.pitch.sin(),
            -c * self.pitch.cos(),
        )
    }

    /// Call on distinct press edges with monotonic time since application start.
    /// Returns true when this press completed a double tap.
    pub fn tap_flight(&mut self, now: Duration) -> bool {
        if self
            .last_tap
            .take()
            .and_then(|last| now.checked_sub(last))
            .is_some_and(|elapsed| elapsed <= self.settings.double_tap)
        {
            self.toggle_flight();
            true
        } else {
            self.last_tap = Some(now);
            false
        }
    }

    /// Select a travel mode without applying takeoff lift or a landing animation.
    pub fn set_flying(&mut self, flying: bool) {
        self.last_tap = None;
        self.smoothed_ground = None;
        self.mode = if flying { Mode::Flying } else { Mode::Walking };
    }

    /// Also usable directly for controller buttons.
    pub fn toggle_flight(&mut self) {
        self.last_tap = None;
        self.smoothed_ground = None;
        self.mode = match self.mode {
            Mode::Walking => {
                self.feet.y += self.settings.lift;
                Mode::Flying
            }
            Mode::Flying => Mode::Landing,
            Mode::Landing => Mode::Flying,
        };
    }

    /// Provide the walkable surface at world X,Z. Wall collision and access rules
    /// stay with the host. Use small frame steps for smooth landing and slopes.
    pub fn step(&mut self, input: Input, dt: f32, ground: impl FnMut(f32, f32) -> f32) {
        self.step_with_flight_direction(input, dt, FlightDirection::Aim, ground);
    }

    /// Like [`Self::step`], with an explicit forward direction for this frame of flight.
    pub fn step_with_flight_direction(
        &mut self,
        input: Input,
        dt: f32,
        flight: FlightDirection,
        mut ground: impl FnMut(f32, f32) -> f32,
    ) {
        if !dt.is_finite() || dt < 0. {
            return;
        }
        let cfg = self.settings;
        let delta = input.turn * cfg.key_speed * dt - input.mouse * cfg.mouse_sensitivity;
        self.yaw += delta.x;
        self.pitch = (self.pitch + delta.y).clamp(-1.4, 1.4);
        let (s, c) = self.yaw.sin_cos();
        let right = Vec3::new(c, 0., -s);
        let heading = Vec3::new(-s, 0., -c);
        match self.mode {
            Mode::Walking => {
                let way = heading * input.forward + right * input.right;
                self.feet +=
                    way.clamp_length_max(1.) * dt * if input.fast { cfg.run } else { cfg.walk };
                self.feet.y = ground(self.feet.x, self.feet.z);
            }
            Mode::Flying => {
                let speed = if input.fast { cfg.fly_fast } else { cfg.fly };
                let below = ground(self.feet.x, self.feet.z);
                let level = self
                    .smoothed_ground
                    .map_or(below, |old| below + (old - below) * (-dt / 0.2).exp());
                self.smoothed_ground = Some(level);
                let across =
                    (speed * ((self.feet.y - level).max(0.) / 100.).exp2()).min(cfg.max_horizontal);
                let forward = match flight {
                    FlightDirection::Level => heading,
                    FlightDirection::Aim => {
                        // Compensate for the horizontal speed boost so the resulting
                        // displacement stays parallel to the camera's sight line.
                        (self.direction() * Vec3::new(speed, across, speed)).normalize_or_zero()
                    }
                };
                let way = (forward * input.forward + right * input.right + Vec3::Y * input.up)
                    .clamp_length_max(1.);
                self.feet += way * Vec3::new(across, speed, across) * dt;
                self.feet.y = self
                    .feet
                    .y
                    .min(cfg.ceiling)
                    .max(ground(self.feet.x, self.feet.z));
            }
            Mode::Landing => {
                let floor = ground(self.feet.x, self.feet.z);
                self.feet.y -= ((self.feet.y - floor) * 2.5).max(3.) * dt;
                if self.feet.y <= floor {
                    self.feet.y = floor;
                    self.mode = Mode::Walking;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walk_run_and_look() {
        let mut c = Controller::new(Vec3::ZERO);
        let mut input = Input {
            forward: 1.,
            ..Input::default()
        };
        c.step(input, 0.5, |_, z| -z);
        assert_eq!(c.feet, Vec3::new(0., 2., -2.));
        input.fast = true;
        input.right = 1.;
        c.step(input, 0.5, |_, _| 0.);
        assert!((c.feet.distance(Vec3::new(0., 0., -2.)) - 4.).abs() < 0.001);
        c.step(
            Input {
                mouse: Vec2::new(100., -1000.),
                ..Input::default()
            },
            0.,
            |_, _| 0.,
        );
        assert!(c.direction().x > 0. && c.pitch <= 1.4);
    }
    #[test]
    fn taps_climb_descend_and_land() {
        let mut c = Controller::new(Vec3::ZERO);
        for (ms, hit) in [(0, false), (351, false), (701, true)] {
            assert_eq!(c.tap_flight(Duration::from_millis(ms)), hit);
        }
        assert_eq!(c.mode(), Mode::Flying);
        for (up, height) in [(1., 13.), (-1., 4.)] {
            c.step(
                Input {
                    up,
                    ..Input::default()
                },
                0.5,
                |_, _| 0.,
            );
            assert!((c.feet.y - height).abs() < 0.001);
        }
        assert!(!c.tap_flight(Duration::from_millis(750)));
        assert!(c.tap_flight(Duration::from_millis(800)));
        assert_eq!(c.mode(), Mode::Landing);
        for _ in 0..100 {
            c.step(Input::default(), 0.02, |_, _| 1.);
        }
        assert_eq!(c.mode(), Mode::Walking);
        assert_eq!(c.feet, Vec3::Y);
    }
    #[test]
    fn altitude_only_boosts_horizontal_speed() {
        let mut c = Controller::new(Vec3::Y * 96.);
        c.toggle_flight();
        c.step(
            Input {
                forward: 1.,
                ..Input::default()
            },
            0.5,
            |_, _| 0.,
        );
        assert!((c.feet.z + 18.).abs() < 0.001);
        c.step(
            Input {
                up: 1.,
                fast: true,
                ..Input::default()
            },
            0.5,
            |_, _| 0.,
        );
        assert!((c.feet.y - 135.).abs() < 0.001);
    }
}

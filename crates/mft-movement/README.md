# mft-movement

First-person movement shared by the asset viewer and available to other games. The only dependency is glam. The controller has no window, renderer, network or asset requirements.

```rust
use mft_movement::{Controller, Input, Vec3};
let mut player = Controller::new(Vec3::ZERO);
let input = Input { forward: 1., fast: true, ..Input::default() };
player.step(input, 1.0 / 60.0, |x, z| 0.0);
let camera = (player.eye(), player.direction());
```

Pass a height sampler in metres for the current world. Use Y up with X,Z on the ground. Positive mouse coordinates move right and down. Pass relative mouse motion once per frame. For each distinct F press call `player.tap_flight(start.elapsed())` using one monotonic clock. Use `toggle_flight()` for a direct controller binding. Feed `forward` from W minus S, `right` from D minus A, `up` from Space minus C, and `fast` from Shift. Arrow turn input uses left minus right and up minus down.

In flight, `step` follows the camera’s aim. To fly level while looking up or down, use `step_with_flight_direction(input, dt, FlightDirection::Level, ground)`. The preview switches to `FlightDirection::Aim` while you hold the left mouse button. Explicit vertical input works in either mode.

The defaults follow [the game's walking, look and flight controls](https://github.com/kerryhatcher/mandatoryfuntime/tree/4efa1650847b3f1777ecf293fd1416aa99fdca5e/src). Adjust `player.settings` for your world. The caller owns wall collisions, safe landing locations and gameplay restrictions.

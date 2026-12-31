// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
use super::*;

const POST: Vec2 = vec2(-1066.6, 1465.7);
const RACK: Vec2 = vec2(-1084.8, 1469.4);
const ALONG: Vec2 = vec2(0.4, 0.9);
pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(
        tile,
        Mat::Concrete,
        &rect([POST.x - 0.59, POST.y - 0.65, POST.x + 0.91, POST.y + 0.42]),
        2,
    );
}

pub fn draw(s: &mut Scene) {
    outdoors::bike_rack(s, RACK, ALONG);
    park_equipment::drinking(s, POST);
}

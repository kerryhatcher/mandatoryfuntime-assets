use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Asphalt, &[[-220.0, 322.0], [-185.0, 322.0], [-185.0, 325.0], [-220.0, 325.0]], 2);
    s.paint(Mat::WhitePaint, &[[-199.5997, 323.64], [-185.0, 323.7019], [-185.0, 323.8219], [-199.6003, 323.76]], 5);
}

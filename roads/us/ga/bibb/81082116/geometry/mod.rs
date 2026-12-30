use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Asphalt, &[[-220.0, 331.0], [-185.0, 331.0], [-185.0, 335.0], [-220.0, 335.0]], 2);
    s.paint(Mat::WhitePaint, &[[-194.4996, 332.54], [-185.0, 332.6031], [-185.0, 332.7231], [-194.5004, 332.66]], 5);
}

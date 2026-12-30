use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Concrete, &[[448.0, 315.5], [463.0, 315.5], [463.0, 321.8], [448.0, 321.8]], 1);
    s.paint(Mat::Concrete, &[[463.0, 336.2], [448.0, 336.2], [448.0, 333.6], [463.0, 333.6]], 1);
    s.paint(Mat::Asphalt, &[[463.0, 333.8535], [448.0, 333.863], [448.0, 321.6], [463.0, 321.6]], 2);
    s.paint(Mat::Green, &[[448.0, 321.8], [463.0, 321.8], [463.0, 323.4], [448.0, 323.4]], 4);
    s.paint(Mat::Green, &[[448.0, 331.8], [463.0, 331.8], [463.0, 333.6], [448.0, 333.6]], 4);
    s.paint(Mat::WhitePaint, &[[448.0, 323.54], [463.0, 323.54], [463.0, 323.66], [448.0, 323.66]], 5);
    s.paint(Mat::WhitePaint, &[[448.0, 331.54], [463.0, 331.54], [463.0, 331.66], [448.0, 331.66]], 5);
    s.paint(Mat::YellowPaint, &[[448.0, 327.82], [461.0, 327.82], [461.0, 327.92], [448.0, 327.92]], 5);
    s.paint(Mat::YellowPaint, &[[448.0, 328.08], [461.0, 328.08], [461.0, 328.18], [448.0, 328.18]], 5);
    s.device("pole 459.8 321.2 tall=11.8 make=wood arms=90 known=measured date=2018 from=poplar-street id=mb-45b1d49fe0");
    s.device("wire 459.8 321.2 470.4 320.9 high=9.8 count=3 known=seen date=2025 from=poplar-street id=mb-d276a8751d");
    s.device("light 453.1 334.4 tall=10.8 arm=270 reach=2.2 known=measured date=2025 from=poplar-street id=mb-ed2f2455ce");
}

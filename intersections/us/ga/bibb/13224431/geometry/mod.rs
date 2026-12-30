use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Concrete, &[[361.0, 324.0], [361.0, 332.0], [356.0, 332.0], [356.0, 324.0]], 1);
    s.paint(Mat::Asphalt, &[[361.3, 329.8], [361.3, 324.0], [387.0, 324.0], [387.0, 332.0], [360.9754, 332.0], [361.0, 331.8], [361.0, 331.23], [361.16, 330.84]], 2);
    s.paint(Mat::Concrete, &[[361.0, 331.8], [360.9754, 332.0], [356.0, 332.0], [356.0, 324.0], [361.0, 324.0]], 3);
    s.device("mast 358.3 329.5 tall=7.0 known=measured date=2025 from=poplar-street id=mb-f2e9caf526");
    s.device("arm 358.3 329.5 368.6 329.4 high=6.2 face=270 lit=red heads=6.2,9.9 known=measured date=2025 from=poplar-street id=mb-d804021642");
    s.device("arm 358.3 329.5 358.9 324.3 high=6.2 face=0 lit=green heads=4.7 known=measured date=2025 from=poplar-street id=mb-ea72fc3c6d");
    s.device("cover 372.9 329.7 form=round size=0.9 known=measured date=2025 from=poplar-street id=mb-338f81468d");
}

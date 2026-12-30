use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Concrete, &[[389.0, 315.5], [448.0, 315.5], [448.0, 321.8], [389.0, 321.8]], 1);
    s.paint(Mat::Concrete, &[[448.0, 336.2], [425.0, 336.2], [425.0, 333.6], [448.0, 333.6]], 1);
    s.paint(Mat::Concrete, &[[389.0, 297.0], [389.0, 298.0], [387.0, 298.0], [387.0, 297.0]], 1);
    s.paint(Mat::Concrete, &[[390.0, 358.0], [387.0, 358.0], [387.0, 344.0], [390.0, 344.0]], 1);
    s.paint(Mat::Asphalt, &[[387.66, 334.51], [387.0, 335.0613], [387.0, 319.7174], [387.84, 320.51], [388.66, 321.1], [389.59, 321.47], [390.59, 321.6], [448.0, 321.6], [448.0, 333.863], [389.78, 333.9], [388.68, 334.05]], 2);
    s.paint(Mat::Green, &[[395.0, 321.8], [448.0, 321.8], [448.0, 323.4], [395.0, 323.4]], 4);
    s.paint(Mat::Green, &[[395.0, 331.8], [448.0, 331.8], [448.0, 333.6], [395.0, 333.6]], 4);
    s.paint(Mat::WhitePaint, &[[390.25, 322.0], [390.25, 328.0], [389.75, 328.0], [389.75, 322.0]], 5);
    s.paint(Mat::WhitePaint, &[[395.0, 323.54], [448.0, 323.54], [448.0, 323.66], [395.0, 323.66]], 5);
    s.paint(Mat::WhitePaint, &[[395.0, 331.54], [448.0, 331.54], [448.0, 331.66], [395.0, 331.66]], 5);
    s.paint(Mat::YellowPaint, &[[390.0, 327.82], [448.0, 327.82], [448.0, 327.92], [390.0, 327.92]], 5);
    s.paint(Mat::YellowPaint, &[[390.0, 328.08], [448.0, 328.08], [448.0, 328.18], [390.0, 328.18]], 5);
    s.device("pole 428.4 321.2 tall=11.7 make=wood known=measured date=2018 from=poplar-street id=mb-2c8df228d5");
    s.device("wire 428.4 321.2 459.8 321.2 high=9.8 count=3 known=seen date=2025 from=poplar-street id=mb-89633ae382");
    s.device("light 404.5 334.4 tall=10.8 arm=270 reach=2.2 known=measured date=2025 from=poplar-street id=mb-578822dba5");
    s.device("mast 391.6 314.7 tall=7.0 known=measured date=2025 from=poplar-street id=mb-6c0c80635f");
    s.device("arm 391.6 314.7 377.5 315.2 high=6.2 face=90 lit=red heads=10.2,13.7 known=measured date=2025 from=poplar-street id=mb-6b3ba30491");
    s.device("cover 439.8 334.2 form=box size=0.6 known=measured date=2025 from=poplar-street id=mb-cb531f9d61");
    s.device("cover 433.5 334.2 form=box size=0.6 known=measured date=2025 from=poplar-street id=mb-ca9ba68464");
    s.device("cover 388.7 312.3 form=box size=0.6 known=measured date=2025 from=poplar-street id=mb-d78a092475");
}

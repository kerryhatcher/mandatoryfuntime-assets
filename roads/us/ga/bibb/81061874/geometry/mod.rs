use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Asphalt, &[[-522.0, 344.2103], [-586.0, 374.9795], [-586.0, 362.7743], [-522.0, 332.0051]], -2);
    s.paint(Mat::YellowPaint, &[[-522.0, 338.3074], [-586.0, 369.0766], [-586.0, 368.9657], [-522.0, 338.1965]], -1);
    s.paint(Mat::YellowPaint, &[[-522.0, 338.0189], [-586.0, 368.7882], [-586.0, 368.6772], [-522.0, 337.908]], -1);
    s.device("pole -537.8 352.9 tall=10.3 make=wood arms=65 known=measured date=2025 from=washington-avenue id=mb-8133f7a1b1");
    s.device("pole -566.1 366.1 tall=10.5 make=wood arms=65 known=measured date=2025 from=washington-avenue id=mb-e314d27241");
    s.device("wire -537.8 352.9 -566.1 366.1 high=9.6 count=3 known=seen date=2025 from=washington-avenue id=mb-78bfa51e00");
    s.device("wire -537.8 352.9 -566.1 366.1 high=6.4 count=2 known=seen date=2025 from=washington-avenue id=mb-af937c836a");
    s.device("wire -566.1 366.1 -592.4 378.9 high=9.6 count=3 known=seen date=2025 from=washington-avenue id=mb-b4bc80e789");
    s.device("wire -566.1 366.1 -592.4 378.9 high=6.4 count=2 known=seen date=2025 from=washington-avenue id=mb-6aa8d6efb7");
    s.device("cover -568.8 355.3 form=box size=.4,.4 turn=65 known=seen date=2025 from=washington-ave-939 basis=county-aerial,web-photo id=mb-cfc7e692d8");
    s.device("cover -546.9 344.4 form=box size=.5,.5 turn=70 known=seen date=2025 from=washington-ave-913 basis=county-aerial,web-photo id=mb-7221e5f103");
    world::pavements::draw_section(s, 517, 562);
    world::pavements::draw_section(s, 764, 800);
}

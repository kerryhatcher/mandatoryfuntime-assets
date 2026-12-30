use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Asphalt, &[[-586.0, 374.9795], [-602.0, 382.6718], [-602.0, 370.4666], [-586.0, 362.7743]], -2);
    s.paint(Mat::YellowPaint, &[[-586.0, 369.0766], [-602.0, 376.769], [-602.0, 376.658], [-586.0, 368.9657]], -1);
    s.paint(Mat::YellowPaint, &[[-586.0, 368.7882], [-602.0, 376.4805], [-602.0, 376.3695], [-586.0, 368.6772]], -1);
    s.device("pole -592.4 378.9 tall=10.3 make=wood arms=70 gear=transformer known=measured date=2025 from=washington-ave-963-971 id=mb-376bef114a");
    s.device("cover -598.9 373.0 form=grate size=.7,.7 turn=65 known=measured date=2025 from=washington-avenue basis=county-aerial,web-photo id=mb-34864226c3");
    s.device("cover -601.2 386.0 form=round size=.7 collar=.2 known=measured date=2025 from=washington-avenue basis=county-aerial,web-photo id=mb-a9d5cacfa3");
    world::pavements::draw_section(s, 505, 517);
    world::pavements::draw_section(s, 755, 764);
}

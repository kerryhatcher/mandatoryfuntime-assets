use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Concrete, &[[-455.0, 306.0], [-489.0, 318.0889], [-489.0, 313.6667], [-484.0, 311.5], [-470.0, 305.5], [-455.0, 302.5], [-438.0, 301.225], [-438.0, 307.36]], 1);
    s.paint(Mat::Concrete, &[[-484.0, 330.0], [-489.0, 332.0312], [-489.0, 327.5], [-468.0, 317.0], [-460.0, 316.0], [-438.0, 316.0], [-438.0, 319.0], [-460.0, 319.0]], 1);
    s.paint(Mat::Asphalt, &[[-466.5, 317.89], [-467.45, 318.23], [-485.04, 327.02], [-489.0, 328.7803], [-489.0, 315.6276], [-484.99, 314.0], [-470.17, 308.07], [-469.82, 307.96], [-454.88, 304.99], [-438.0, 303.7225], [-438.0, 315.5777], [-445.15, 315.51], [-459.71, 316.48], [-460.28, 316.56]], 2);
    s.paint(Mat::YellowPaint, &[[-470.0193, 314.42], [-470.0219, 314.4226], [-489.0, 322.0139], [-489.0, 321.9061], [-470.0781, 314.3374], [-470.0607, 314.32], [-470.0241, 314.32], [-455.0241, 311.82], [-455.0006, 311.82], [-438.0, 311.395], [-438.0, 311.495], [-454.9994, 311.92], [-455.0159, 311.92], [-470.0159, 314.42]], 5);
    s.paint(Mat::YellowPaint, &[[-454.9852, 312.1799], [-469.9464, 314.6784], [-489.0, 322.2941], [-489.0, 322.1864], [-469.9736, 314.5816], [-454.9948, 312.0801], [-438.0, 311.655], [-438.0, 311.7551]], 5);
    s.lamp([-482.8, 326.9]);
    s.lamp([-458.9, 317.3]);
    s.device("pole -465.1 319.1 tall=11.8 make=wood arms=80 known=measured date=2025 from=washington-ave-853 id=mb-108be78924");
    s.device("wire -465.1 319.1 -509.5 339.4 high=9.6 count=3 known=seen date=2025 from=washington-avenue id=mb-2cb99238f4");
    s.device("wire -465.1 319.1 -509.5 339.4 high=6.4 count=2 known=seen date=2025 from=washington-avenue id=mb-ba1dfd8b10");
    s.device("cover -480.8 316.2 form=round size=.7 known=measured date=2025 from=washington-avenue id=mb-e80ba43c65");
    s.device("cover -458.8 305.3 form=box size=.6,.4 turn=165 known=measured date=2025 from=washington-avenue id=mb-072d325689");
    s.device("cover -456.7 305.0 form=box size=.6,.4 turn=165 known=measured date=2025 from=washington-avenue id=mb-26f0d7e49b");
    s.device("cover -469.2 319.3 form=box size=1.0,.6 turn=155 known=measured date=2025 from=washington-avenue id=mb-e2d35f8265");
    s.device("sign -465.1 319.1 tall=2.85 face=156 kind=junction mount=pole within=1 known=seen date=2026 from=walk-030 basis=county-aerial,own-photo id=mb-adf0cede74");
}

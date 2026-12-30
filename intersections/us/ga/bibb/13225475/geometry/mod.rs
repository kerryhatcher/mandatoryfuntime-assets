use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Concrete, &[[121.0, 304.0], [104.0, 304.0], [104.0, 299.5], [121.0, 299.5]], 1);
    s.paint(Mat::Concrete, &[[104.0, 318.0], [121.0, 318.0], [121.0, 326.0], [104.0, 326.0]], 1);
    s.paint(Mat::Asphalt, &[[104.0, 303.6], [121.0, 303.6], [121.0, 318.4], [104.0, 318.4]], 2);
    s.paint(Mat::Mulch, &[[121.0, 323.6], [117.0, 323.6], [117.0, 319.6], [121.0, 319.6]], 4);
    s.paint(Mat::Terracotta, &[[106.53, 318.2], [104.0, 318.2], [104.0, 303.8], [106.53, 303.8]], 4);
    s.paint(Mat::WhitePaint, &[[104.0, 309.54], [105.0, 309.54], [105.0, 309.66], [104.0, 309.66]], 5);
    s.paint(Mat::WhitePaint, &[[114.0, 309.54], [117.0, 309.54], [117.0, 309.66], [114.0, 309.66]], 5);
    s.paint(Mat::WhitePaint, &[[117.9646, 318.1646], [121.0, 315.1293], [121.0, 315.2707], [118.0354, 318.2354]], 5);
    s.paint(Mat::WhitePaint, &[[109.5, 306.05], [110.5, 306.05], [110.5, 306.15], [109.5, 306.15]], 5);
    s.paint(Mat::WhitePaint, &[[109.95, 306.1], [109.95, 305.3], [110.05, 305.3], [110.05, 306.1]], 5);
    s.paint(Mat::WhitePaint, &[[117.07, 306.05], [118.07, 306.05], [118.07, 306.15], [117.07, 306.15]], 5);
    s.paint(Mat::WhitePaint, &[[117.52, 306.1], [117.52, 305.3], [117.62, 305.3], [117.62, 306.1]], 5);
    s.lamp([115.5, 302.7]);
    s.device("cover 107.9 306.7 form=round size=0.7 known=measured date=2025 from=poplar-street id=mb-607feb8c83");
    s.device("cover 110.9 308.0 form=round size=0.9 known=measured date=2025 from=poplar-street id=mb-30b96fcd3d");
    s.device("cover 107.5 301.1 form=box size=0.6 known=measured date=2025 from=poplar-street id=mb-65fe352a07");
    s.device("cover 109.5 301.2 form=box size=0.6 known=measured date=2025 from=poplar-street id=mb-b45790619a");
}

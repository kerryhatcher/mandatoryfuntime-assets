use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Concrete, &[[280.0, 299.5], [298.0, 299.5], [298.0, 304.0], [280.0, 304.0]], 1);
    s.paint(Mat::Concrete, &[[280.0, 318.0], [298.0, 318.0], [298.0, 326.0], [280.0, 326.0]], 1);
    s.paint(Mat::Asphalt, &[[280.0, 303.6], [298.0, 303.6], [298.0, 318.4], [280.0, 318.4]], 2);
    s.paint(Mat::Terracotta, &[[290.53, 318.2], [287.47, 318.2], [287.47, 303.8], [290.53, 303.8]], 4);
    s.paint(Mat::WhitePaint, &[[289.0, 309.54], [292.0, 309.54], [292.0, 309.66], [289.0, 309.66]], 5);
    s.paint(Mat::WhitePaint, &[[280.0, 315.1293], [281.3646, 313.7646], [281.4354, 313.8354], [280.0, 315.2707]], 5);
    s.paint(Mat::WhitePaint, &[[284.5, 306.05], [285.5, 306.05], [285.5, 306.15], [284.5, 306.15]], 5);
    s.paint(Mat::WhitePaint, &[[284.95, 306.1], [284.95, 305.3], [285.05, 305.3], [285.05, 306.1]], 5);
    s.paint(Mat::WhitePaint, &[[292.5, 306.05], [293.5, 306.05], [293.5, 306.15], [292.5, 306.15]], 5);
    s.paint(Mat::WhitePaint, &[[292.95, 306.1], [292.95, 305.3], [293.05, 305.3], [293.05, 306.1]], 5);
    s.lamp([294.5, 302.7]);
    s.device("cover 289.1 314.3 form=round size=0.7 known=measured date=2025 from=poplar-street id=mb-f3d7099014");
    s.device("cover 296.5 318.8 form=box size=1.0,0.6 known=measured date=2025 from=poplar-street id=mb-d0532f7f05");
}

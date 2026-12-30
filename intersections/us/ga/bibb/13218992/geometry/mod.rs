use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Concrete, &[[280.0, 348.5], [298.0, 348.5], [298.0, 353.5], [280.0, 353.5]], 1);
    s.paint(Mat::Concrete, &[[298.0, 334.2], [280.0, 334.2], [280.0, 326.0], [298.0, 326.0]], 1);
    s.paint(Mat::Asphalt, &[[280.0, 333.8], [298.0, 333.8], [298.0, 348.8], [280.0, 348.8]], 2);
    s.paint(Mat::Terracotta, &[[290.53, 348.6], [287.47, 348.6], [287.47, 334.0], [290.53, 334.0]], 4);
    s.paint(Mat::WhitePaint, &[[289.0, 342.84], [292.0, 342.84], [292.0, 342.96], [289.0, 342.96]], 5);
    s.paint(Mat::WhitePaint, &[[284.5, 346.25], [285.5, 346.25], [285.5, 346.35], [284.5, 346.35]], 5);
    s.paint(Mat::WhitePaint, &[[285.05, 346.3], [285.05, 347.1], [284.95, 347.1], [284.95, 346.3]], 5);
    s.paint(Mat::WhitePaint, &[[292.5, 346.25], [293.5, 346.25], [293.5, 346.35], [292.5, 346.35]], 5);
    s.paint(Mat::WhitePaint, &[[293.05, 346.3], [293.05, 347.1], [292.95, 347.1], [292.95, 346.3]], 5);
    s.car([281.6, 347.5], 270.0);
    s.car([297.2, 347.5], 270.0);
    s.device("cover 289.1 340.7 form=round size=0.7 known=measured date=2025 from=poplar-street id=mb-472f6f7f35");
    s.device("cover 296.5 332.7 form=box size=1.0,0.6 known=measured date=2025 from=poplar-street id=mb-8c6bf06545");
}

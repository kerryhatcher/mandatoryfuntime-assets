use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Concrete, &[[539.0, 315.5], [545.0, 315.5], [545.0, 321.8], [539.0, 321.8]], 1);
    s.paint(Mat::Asphalt, &[[543.5, 334.34], [542.53, 333.94], [541.5, 333.8], [539.0, 333.8018], [539.0, 321.6], [541.0, 321.6], [542.04, 321.46], [543.0, 321.06], [543.83, 320.43], [544.46, 319.6], [544.86, 318.64], [545.0, 317.6], [545.0, 307.0], [555.4, 307.0], [555.4, 349.0], [545.5, 349.0], [545.5, 337.8], [545.36, 336.77], [544.96, 335.8], [544.33, 334.97]], 2);
    s.paint(Mat::Green, &[[539.0, 321.8], [541.0, 321.8], [541.0, 323.4], [539.0, 323.4]], 4);
    s.paint(Mat::Green, &[[539.0, 331.8], [541.0, 331.8], [541.0, 333.6], [539.0, 333.6]], 4);
    s.paint(Mat::WhitePaint, &[[539.0, 323.54], [541.0, 323.54], [541.0, 323.66], [539.0, 323.66]], 5);
    s.paint(Mat::WhitePaint, &[[539.0, 331.54], [541.0, 331.54], [541.0, 331.66], [539.0, 331.66]], 5);
    s.paint(Mat::YellowPaint, &[[550.1486, 307.0], [550.18, 315.9998], [550.08, 316.0002], [550.0486, 307.0]], 5);
    s.paint(Mat::YellowPaint, &[[549.8886, 307.0], [549.92, 315.9998], [549.82, 316.0002], [549.7886, 307.0]], 5);
    s.paint(Mat::YellowPaint, &[[550.08, 338.0], [550.18, 338.0], [550.18, 349.0], [550.08, 349.0]], 5);
    s.paint(Mat::YellowPaint, &[[549.82, 338.0], [549.92, 338.0], [549.92, 349.0], [549.82, 349.0]], 5);
    s.paint(Mat::WhitePaint, &[[545.4, 317.9], [555.4, 317.9], [555.4, 318.1], [545.4, 318.1]], 5);
    s.paint(Mat::WhitePaint, &[[545.4, 320.5], [555.4, 320.5], [555.4, 320.7], [545.4, 320.7]], 5);
    s.paint(Mat::WhitePaint, &[[545.6, 316.15], [549.6, 316.15], [549.6, 316.65], [545.6, 316.65]], 5);
    s.lamp([556.3, 307.5]);
    s.device("pole 561.0 343.1 tall=9.6 make=wood known=measured date=2018 from=poplar-street id=mb-8446302da0");
    s.device("pole 544.6 315.2 tall=8.3 make=steel known=measured date=2018 from=poplar-street id=mb-7484100c7c");
    s.device("pole 563.1 318.8 tall=8.3 make=steel known=measured date=2018 from=poplar-street id=mb-93a1840404");
    s.device("pole 562.5 338.3 tall=8.3 make=steel known=measured date=2018 from=poplar-street id=mb-ecf919e5cb");
    s.device("pole 539.9 337.0 tall=8.3 make=steel known=measured date=2018 from=poplar-street id=mb-da6e297de4");
    s.device("span 544.6 315.2 539.9 337.0 high=7.4 face=0 lit=green heads=10.1,13.1 known=measured date=2025 from=poplar-street id=mb-12ebb00f9b");
    s.device("span 563.1 318.8 562.5 338.3 high=7.4 face=180 lit=green heads=12.2,14.7 known=measured date=2025 from=poplar-street id=mb-b997d9ac1a");
    s.device("span 544.6 315.2 563.1 318.8 high=7.4 face=90 lit=red heads=9.4,12.5 known=measured date=2025 from=poplar-street id=mb-45d75aa771");
    s.device("span 539.9 337.0 562.5 338.3 high=7.4 face=270 lit=red heads=8.6,11.3 known=measured date=2025 from=poplar-street id=mb-1f45d7f449");
    s.device("cover 548.1 323.8 form=round size=0.9 collar=1.6 known=measured date=2025 from=poplar-street id=mb-eb403101d2");
    s.device("cover 556.2 321.5 form=round size=0.4 known=measured date=2025 from=poplar-street id=mb-7e30732a9f");
}

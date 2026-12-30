use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Concrete, &[[500.0, 315.5], [500.0, 321.8], [463.0, 321.8], [463.0, 315.5]], 1);
    s.paint(Mat::Concrete, &[[500.0, 315.5], [539.0, 315.5], [539.0, 321.8], [500.0, 321.8]], 1);
    s.paint(Mat::Concrete, &[[498.0, 336.2], [463.0, 336.2], [463.0, 333.6], [498.0, 333.6]], 1);
    s.paint(Mat::Asphalt, &[[500.0, 333.83], [463.0, 333.8535], [463.0, 321.6], [500.0, 321.6]], 2);
    s.paint(Mat::Asphalt, &[[500.0, 321.6], [539.0, 321.6], [539.0, 333.8018], [500.0, 333.83]], 2);
    s.paint(Mat::Green, &[[463.0, 321.8], [500.0, 321.8], [500.0, 323.4], [463.0, 323.4]], 4);
    s.paint(Mat::Green, &[[500.0, 321.8], [539.0, 321.8], [539.0, 323.4], [500.0, 323.4]], 4);
    s.paint(Mat::Green, &[[463.0, 331.8], [500.0, 331.8], [500.0, 333.6], [463.0, 333.6]], 4);
    s.paint(Mat::Green, &[[500.0, 331.8], [539.0, 331.8], [539.0, 333.6], [500.0, 333.6]], 4);
    s.paint(Mat::WhitePaint, &[[463.0, 323.54], [500.0, 323.54], [500.0, 323.66], [463.0, 323.66]], 5);
    s.paint(Mat::WhitePaint, &[[500.0, 323.54], [539.0, 323.54], [539.0, 323.66], [500.0, 323.66]], 5);
    s.paint(Mat::WhitePaint, &[[463.0, 331.54], [500.0, 331.54], [500.0, 331.66], [463.0, 331.66]], 5);
    s.paint(Mat::WhitePaint, &[[500.0, 331.54], [539.0, 331.54], [539.0, 331.66], [500.0, 331.66]], 5);
    s.paint(Mat::YellowPaint, &[[464.5, 327.82], [500.0, 327.82], [500.0, 327.92], [464.5, 327.92]], 5);
    s.paint(Mat::YellowPaint, &[[500.0, 327.82], [535.0, 327.82], [535.0, 327.92], [500.0, 327.92]], 5);
    s.paint(Mat::YellowPaint, &[[464.5, 328.08], [500.0, 328.08], [500.0, 328.18], [464.5, 328.18]], 5);
    s.paint(Mat::YellowPaint, &[[500.0, 328.08], [535.0, 328.08], [535.0, 328.18], [500.0, 328.18]], 5);
    s.device("pole 470.4 320.9 tall=11.0 make=wood arms=90 known=measured date=2018 from=poplar-street id=mb-e117dd7705");
    s.device("pole 502.3 321.2 tall=11.5 make=wood gear=transformer known=measured date=2018 from=poplar-street id=mb-b3090c6d05");
    s.device("wire 470.4 320.9 502.3 321.2 high=9.8 count=3 known=seen date=2025 from=poplar-street id=mb-f4540ced1e");
    s.device("wire 502.3 321.2 561.0 343.1 high=8.8 count=1 known=seen date=2025 from=poplar-street id=mb-9477ec6f01");
    s.device("light 493.9 334.4 tall=10.8 arm=270 reach=2.2 known=measured date=2025 from=poplar-street id=mb-73620916fd");
    s.device("light 535.6 334.2 tall=10.8 arm=270 reach=2.2 known=measured date=2025 from=poplar-street id=mb-96b5583179");
    s.device("cover 463.3 324.3 form=round size=0.7 known=measured date=2025 from=poplar-street id=mb-ae82e62a94");
    s.device("cover 465.1 330.1 form=round size=0.9 known=measured date=2025 from=poplar-street id=mb-922cc2fd9d");
    s.device("cover 533.2 329.0 form=round size=0.9 known=measured date=2025 from=poplar-street id=mb-f167433589");
    s.device("cover 526.5 325.6 form=round size=0.4 known=measured date=2025 from=poplar-street id=mb-a493804b16");
    s.device("cover 464.4 335.3 form=round size=0.4 known=measured date=2025 from=poplar-street id=mb-609b83b827");
    s.device("cover 484.0 335.1 form=box size=0.6 known=measured date=2025 from=poplar-street id=mb-e73aeed1c7");
    s.device("cover 474.0 334.6 form=box size=0.6 known=measured date=2025 from=poplar-street id=mb-3968ae9f3c");
    s.device("cover 484.2 334.3 form=box size=1.0,0.6 known=measured date=2025 from=poplar-street id=mb-ea931da379");
    s.device("cover 534.5 321.2 form=grate size=1.2,0.5 known=measured date=2025 from=poplar-street id=mb-9190c529ad");
    s.device("cover 501.0 334.1 form=grate size=1.2,0.5 known=measured date=2025 from=poplar-street id=mb-65e8bac528");
}

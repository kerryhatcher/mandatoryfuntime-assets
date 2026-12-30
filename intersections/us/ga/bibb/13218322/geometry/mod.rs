use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Asphalt, &[[-783.5666, 448.0], [-784.6101, 444.1329], [-784.7087, 443.6977], [-786.6087, 433.3977], [-775.7913, 431.4023], [-773.9318, 441.4827], [-772.5502, 446.6025], [-777.7291, 448.0]], -2);
    s.paint(Mat::Asphalt, &[[-769.3006, 425.8316], [-769.0, 425.792], [-769.0, 436.8477], [-780.9408, 437.8984], [-794.0, 437.9827], [-794.0, 426.9825], [-781.4592, 426.9016]], -2);
    s.paint(Mat::YellowPaint, &[[-774.2281, 431.8668], [-769.0, 431.4067], [-769.0, 431.5071], [-774.2194, 431.9664]], -1);
    s.paint(Mat::YellowPaint, &[[-788.1911, 432.6251], [-794.0, 432.6626], [-794.0, 432.5626], [-788.1917, 432.5251]], -1);
    s.paint(Mat::YellowPaint, &[[-774.2465, 431.6074], [-769.0, 431.1457], [-769.0, 431.2461], [-774.2377, 431.707]], -1);
    s.paint(Mat::YellowPaint, &[[-788.1955, 432.3651], [-794.0, 432.4026], [-794.0, 432.3026], [-788.1962, 432.2651]], -1);
    s.device("pole -792.8 425.4 tall=9.5 make=wood known=seen date=2025 from=washington-ave-1059 id=mb-f066c29a8c");
    s.device("pole -783.4 425.0 tall=9.5 make=wood known=seen date=2025 from=washington-park basis=county-aerial,own-photo id=mb-583d92f78c");
    s.device("wire -792.8 425.4 -830.1 431.9 high=8.9 count=3 known=seen date=2025 from=washington-avenue id=mb-3aea34dbca");
    s.device("wire -792.8 425.4 -830.1 431.9 high=6.4 count=2 known=seen date=2025 from=washington-avenue id=mb-87d1a44c7b");
    s.device("cover -784.8 432.3 form=round size=.7 known=measured date=2025 from=washington-avenue id=mb-548ff5d623");
    s.device("cover -783.1 433.6 form=box size=1.4,1.4 known=measured date=2025 from=washington-avenue id=mb-ee962a1c06");
    s.device("cover -773.0 440.7 form=box size=1.4,1.3 turn=11 make=concrete known=measured date=2025 from=washington-ave-901-1044-1083 basis=county-aerial id=mb-cc88de558a");
    s.device("cover -772.3 439.4 form=box size=.7,.7 turn=11 make=concrete known=seen date=2025 from=washington-ave-901-1044-1083 basis=county-aerial id=mb-ffffdb3dfe");
    s.device("cover -769.0 430.0 form=round size=.7 known=measured date=2025 from=washington-ave-901-1044-1083 basis=county-aerial id=mb-c897c418b2");
    s.device("cover -787.5 423.5 form=round size=.65 known=seen date=2026 from=washington-park basis=own-photo id=mb-44ad921065");
    s.device("cover -782.2 424.7 form=box size=1.1,.7 turn=-4 known=seen date=2026 from=washington-park basis=own-photo id=mb-e15f882ad4");
    s.device("cover -789.2 426.4 form=box size=.3,.3 over=6 known=seen date=2026 from=washington-park basis=own-photo id=mb-5450dbe7a3");
    s.device("cover -773.0 438.9 form=vault size=.9,.7 turn=11 known=measured date=2025 from=washington-avenue basis=county-aerial,own-photo id=mb-f202ef79fd");
    world::pavements::draw_section(s, 384, 399);
    world::pavements::draw_section(s, 615, 650);
}

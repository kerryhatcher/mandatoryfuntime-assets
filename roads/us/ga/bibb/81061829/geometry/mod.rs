use super::*;

#[rustfmt::skip]
pub(super) fn build(s: &mut Scene) {
    s.paint(Mat::Asphalt, &[[-751.1343, 423.0182], [-689.959, 409.8879], [-670.0767, 403.1958], [-602.0, 370.4666], [-602.0, 382.6718], [-665.9233, 413.4042], [-687.041, 420.5121], [-748.8657, 433.7818], [-754.8823, 435.0266], [-768.0994, 436.7684], [-769.0, 436.8477], [-769.0, 425.792], [-756.7177, 424.1734]], -2);
    s.paint(Mat::YellowPaint, &[[-688.4731, 415.2754], [-667.9759, 408.3763], [-667.9639, 408.3714], [-602.0, 376.658], [-602.0, 376.769], [-667.922, 408.4622], [-667.9248, 408.4635], [-667.9397, 408.4695], [-667.9426, 408.4706], [-688.4426, 415.3706], [-688.4453, 415.3714], [-688.4595, 415.3753], [-688.4622, 415.376], [-749.9622, 428.576], [-749.9624, 428.576], [-749.9633, 428.5762], [-749.9635, 428.5763], [-755.7635, 429.7763], [-755.7653, 429.7766], [-755.7747, 429.7782], [-755.7765, 429.7785], [-768.6765, 431.4785], [-768.6776, 431.4786], [-768.6831, 431.4792], [-768.6842, 431.4793], [-769.0, 431.5071], [-769.0, 431.4067], [-768.6935, 431.3797], [-768.689, 431.3792], [-755.7905, 429.6794], [-755.7829, 429.6782], [-749.9839, 428.4784], [-749.9831, 428.4782], [-688.4846, 415.2785]], -1);
    s.paint(Mat::YellowPaint, &[[-750.0371, 428.2239], [-688.5477, 415.0261], [-668.068, 408.133], [-602.0, 376.3695], [-602.0, 376.4805], [-668.0274, 408.2244], [-668.0331, 408.2267], [-688.5185, 415.1218], [-688.524, 415.1233], [-750.0163, 428.3217], [-750.0167, 428.3218], [-755.8116, 429.5207], [-755.8152, 429.5213], [-768.7077, 431.2203], [-768.7098, 431.2206], [-769.0, 431.2461], [-769.0, 431.1457], [-768.7197, 431.121], [-755.83, 429.4224]], -1);
    s.device("pole -627.2 394.5 tall=10.2 make=wood arms=70 known=seen date=2025 from=washington-ave-963-971 id=mb-bded7de113");
    s.device("wire -627.2 394.5 -592.4 378.9 high=9.4 count=3 known=seen date=2025 from=washington-ave-963-971 id=mb-5e8be34f23");
    s.device("pole -746.6 419.6 tall=14.6 make=wood known=measured date=2025 from=washington-ave-1059 id=mb-4645a290cc");
    s.device("pole -684.8 420 tall=11.0 make=wood arms=70 known=measured date=2025 from=washington-ave-1059 id=mb-42218e7861");
    s.device("wire -746.6 419.6 -684.8 420 high=8.4 count=2 known=seen date=2025 from=washington-ave-1059 id=mb-4423a8d715");
    s.device("wire -746.6 419.6 -792.8 425.4 high=8.4 count=2 known=seen date=2025 from=washington-ave-1059 id=mb-07976bc1a5");
    s.device("pole -666.3 414.2 tall=8 make=wood known=seen date=2023 within=2 from=washington-ave-1012 basis=web-photo id=mb-4406af85e9");
    s.device("pole -654.4 408.5 tall=8.9 make=wood gear=transformer known=measured date=2025 from=washington-avenue id=mb-8c2ccb05fa");
    s.device("wire -627.2 394.5 -654.4 408.5 high=8.2 count=2 known=seen date=2025 from=washington-avenue id=mb-2749960649");
    s.device("wire -654.4 408.5 -684.8 420 high=8.2 count=2 known=seen date=2025 from=washington-avenue id=mb-e64da00c6a");
    s.device("cover -662.1 399.9 form=box size=.4,.4 turn=70 known=seen date=2025 from=washington-ave-1003 basis=county-aerial,web-photo id=mb-a4ff8f1ecd");
    s.device("sign -660.0 399.2 tall=2.3 face=70 kind=parking known=seen date=2023 from=washington-ave-1003 basis=web-photo id=mb-2f7d1a051e");
    s.device("cover -623.5 381.4 form=box size=.5,.4 turn=155 known=measured date=2025 from=washington-avenue id=mb-a7f4f2f915");
    s.device("cover -678.8 410.6 form=box size=.8,.8 turn=75 known=measured date=2025 from=washington-avenue id=mb-d1e5c33b35");
    s.device("cover -683.4 407.9 form=grate size=1.1,.6 turn=165 known=measured date=2025 from=washington-avenue id=mb-93c810aeaf");
    s.device("cover -711.0 414.0 form=box size=.8,.6 turn=170 known=measured date=2025 from=washington-avenue id=mb-6f086c727a");
    s.device("cover -716.4 418.6 form=box size=.7,.5 turn=170 known=measured date=2025 from=washington-avenue id=mb-97565dfcac");
    s.device("cover -740.0 423.8 form=round size=.6 known=measured date=2025 from=washington-avenue id=mb-facbba4666");
    s.device("cover -762.5 423.3 form=round size=.6 known=seen date=2025 from=washington-ave-901-1044-1083 basis=county-aerial id=mb-413c37510e");
    s.device("cover -747.0 432.6 form=vault size=1.2,.8 turn=169 known=seen date=2025 from=washington-ave-901-1044-1083 basis=county-aerial id=mb-f203261d18");
    s.device("sign -710.4 424.8 tall=2.3 face=0 kind=notice text=NO_THRU_TRAFFIC known=seen date=2023 from=washington-ave-901-1044-1083 basis=web-photo id=mb-c9de04a654");
    s.device("cover -654.0 403.0 form=box size=.4,.3 within=4 known=seen date=2026 from=mf-walk-1 basis=own-photo id=mb-1678327abf");
    s.device("cover -638.0 394.6 form=box size=.4,.3 within=4 known=seen date=2026 from=mf-walk-1 basis=own-photo id=mb-5558dcf2d9");
    s.device("cover -762.0 434.3 form=box size=.9,.6 turn=169 within=3 known=seen date=2026 from=washington-avenue basis=own-photo id=mb-e1d127c01e");
    world::pavements::draw_section(s, 399, 505);
    world::pavements::draw_section(s, 650, 755);
}

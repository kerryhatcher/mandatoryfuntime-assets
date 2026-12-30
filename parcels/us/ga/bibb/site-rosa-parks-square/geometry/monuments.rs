//! The flags and memorials on the strip along Poplar Street, between the terrace wall and the sidewalk.
//! Their fronts face south, to the street.

use crate::types::*;

use crate::city::{
    Mat, Scene, on_ground,
    world::art::{
        Place, Rgb, Shape,
        Shape::{Ellipse, Line, Poly, Text},
    },
};

const GRANITE: Rgb = 0xA5ACB2;
const CUT: Rgb = 0x3E4246;
const BRONZE: Rgb = 0xB08C50;
const PLATE: Rgb = 0x16140F;
const POLE: Rgb = 0x3A2F24;

/// Where each pole stands, how tall it is, and its flag: Georgia, the United States, and prisoners and the missing.
const POLES: [([f32; 2], f32); 3] = [([-190.3, 314.0], 8.0), ([-186.4, 314.6], 11.0), ([-182.8, 314.6], 8.0)];
const DAVIS: [f32; 2] = [-186.6, 315.8];
const BENCH: [f32; 2] = [-181.0, 316.6];
const WEST_STONE: [f32; 2] = [-194.0, 315.5];
const PARKS: [f32; 2] = [-173.6, 316.0];
const BRICK_POST: [f32; 2] = [-166.6, 298.6];

const DAVIS_WORDS: [&str; 17] = [
    "SGT. RODNEY MAXWELL DAVIS",
    "UNITED STATES MARINE CORPS",
    "APRIL 7, 1942 - SEPT. 6, 1967",
    "MACON, GEORGIA - QUANG NAM, VIETNAM",
    "",
    "FOR CONSPICIOUS GALLANTRY AND INTREPIDITY",
    "AT THE RISK OF HIS LIFE, ABOVE AND BEYOND",
    "THE CALL OF DUTY WHILE SERVING AS THE",
    "RIGHT GUIDE OF THE SECOND PLATOON,",
    "COMPANY B, FIRST BATTALION, FIFTH MARINES,",
    "FIRST MARINE DIVISION.",
    "",
    "INVICTUS. IT MATTERS NOT HOW STRAIGHT THE",
    "GATE, HOW CHARGED WITH PUNISHMENT THE",
    "SCROLL, I AM THE MASTER OF MY FATE, I AM",
    "THE CAPTAIN OF MY SOUL.",
    "WILLIAM ERNEST HENLEY",
];

const PARKS_WORDS: [&str; 21] = [
    "AN AMERICAN CIVIL-RIGHTS ACTIVIST, BORN IN TUSKEGEE,",
    "ALABAMA AS ROSA LOUISE MCCAULEY. A SEAMSTRESS AND",
    "LONG-TIME MEMBER OF THE MONTGOMERY, ALABAMA CHAPTER OF",
    "THE NATIONAL ASSOCIATION FOR THE ADVANCEMENT OF",
    "COLORED PEOPLE, HER DECEMBER 1, 1955, ARREST FOR",
    "REFUSING TO GIVE UP HER SEAT ON A MUNICIPAL BUS TO A",
    "WHITE MAN SPARKED THE MONTGOMERY BUS BOYCOTT. THIS",
    "SUCCESSFUL PROTEST, WHICH LASTED JUST OVER A YEAR,",
    "MARKED THE EMERGENCE OF MARTIN LUTHER KING, JR. TO",
    "NATIONAL PROMINENCE AS A CIVIL-RIGHTS LEADER AND",
    "PROVIDED THE MODEL FOR FUTURE NONVIOLENT MOVEMENT",
    "ACTIONS. FIRED FROM HER JOB AND UNABLE TO FIND WORK,",
    "PARKS MOVED IN 1957 TO DETROIT, WHERE SHE REMAINED",
    "ACTIVE IN THE CIVIL-RIGHTS MOVEMENT AND WORKED, 1965-88,",
    "AS AN AIDE TO CONGRESSMAN JOHN CONYERS. SHE WAS",
    "AWARDED THE CONGRESSIONAL GOLD MEDAL, CONGRESS'S",
    "HIGHEST HONOR, IN 1999. MRS. PARKS SPENT HER LAST YEARS",
    "LIVING QUIETLY IN DETROIT, WHERE SHE DIED IN 2005 AT",
    "THE AGE OF 92.",
    "",
    "",
];

/// A kneeling soldier with his rifle, cut into the stone.
fn soldier() -> Vec<Shape> {
    vec![
        Ellipse(0x6C7278, [18.0, 20.0], [6.0, 6.0], 0.0),
        Ellipse(0x6C7278, [78.0, 20.0], [6.0, 6.0], 0.0),
        // Helmet, face, body, the raised knee and the other leg.
        Ellipse(CUT, [48.0, 24.0], [12.0, 9.0], 0.0),
        Ellipse(0x6C7278, [48.0, 34.0], [7.0, 8.0], 0.0),
        Poly(
            CUT,
            vec![[36.0, 42.0], [60.0, 42.0], [66.0, 74.0], [40.0, 80.0], [32.0, 64.0]],
        ),
        Line(CUT, 9.0, vec![[42.0, 76.0], [22.0, 78.0], [26.0, 108.0]]),
        Line(CUT, 10.0, vec![[56.0, 76.0], [66.0, 104.0], [86.0, 108.0]]),
        Line(CUT, 6.0, vec![[36.0, 48.0], [26.0, 66.0], [66.0, 56.0]]),
        Line(CUT, 3.0, vec![[70.0, 34.0], [64.0, 112.0]]),
        Line(0x6C7278, 5.0, vec![[14.0, 112.0], [88.0, 114.0]]),
    ]
}

fn flag(which: usize) -> Vec<Shape> {
    const RED: Rgb = 0xB01E2E;
    const WHITE: Rgb = 0xEDEDE8;
    const BLUE: Rgb = 0x1E2A62;
    let stars = |cx: f32, cy: f32, r: f32| {
        (0..13).map(move |i| {
            let turn = i as f32 / 13.0 * std::f32::consts::TAU;
            Ellipse(
                if which == 0 { 0xD8B040 } else { WHITE },
                [cx + r * turn.cos(), cy + r * turn.sin()],
                [1.3, 1.3],
                0.0,
            )
        })
    };
    match which {
        0 => {
            let mut shapes = vec![
                Shape::rect(RED, [0.0, 0.0, 90.0, 60.0]),
                Shape::rect(WHITE, [0.0, 20.0, 90.0, 40.0]),
                Shape::rect(BLUE, [0.0, 0.0, 40.0, 40.0]),
            ];
            shapes.extend(stars(20.0, 20.0, 13.0));
            shapes.push(Ellipse(0xD8B040, [20.0, 21.0], [6.0, 7.0], 0.0));
            shapes
        }
        1 => {
            let mut shapes = vec![Shape::rect(WHITE, [0.0, 0.0, 90.0, 60.0])];
            shapes.extend((0..7).map(|i| {
                Shape::rect(
                    RED,
                    [0.0, i as f32 * 60.0 / 6.5, 90.0, (i as f32 * 60.0 / 6.5) + 60.0 / 13.0],
                )
            }));
            shapes.push(Shape::rect(BLUE, [0.0, 0.0, 40.0, 32.3]));
            for row in 0..5 {
                shapes.extend(
                    (0..6).map(|i| Ellipse(WHITE, [3.5 + i as f32 * 6.6, 3.5 + row as f32 * 6.3], [1.3, 1.3], 0.0)),
                );
            }
            shapes
        }
        _ => vec![
            Shape::rect(0x111113, [0.0, 0.0, 90.0, 60.0]),
            Text(WHITE, "POW . MIA", [45.0, 8.0], 1.2),
            Ellipse(WHITE, [45.0, 31.0], [15.0, 15.0], 0.0),
            // A bowed head, a watch tower and wire.
            Ellipse(0x111113, [47.0, 29.0], [6.0, 7.0], -25.0),
            Poly(0x111113, vec![[36.0, 44.0], [40.0, 36.0], [50.0, 34.0], [56.0, 43.0]]),
            Shape::rect(0x111113, [34.0, 21.0, 38.0, 36.0]),
            Text(WHITE, "YOU ARE NOT FORGOTTEN", [45.0, 53.0], 0.62),
        ],
    }
}

impl Scene {
    /// Lines of words on a face that looks `out`, centred on `at` and a `line` apart.
    fn park_inscribe(&mut self, rgb: Rgb, words: &[&str], at: Vec3, out: Vec3, pixel: f32) {
        let right = Vec3::Y.cross(out);
        let line = pixel * 10.0;
        for (i, text) in words.iter().enumerate() {
            let at = at - Vec3::Y * i as f32 * line;
            self.letters(Mat::Paint, text, at, right, out, pixel);
            self.tinted(rgb, |_| {});
        }
    }

    fn park_slab(&mut self, at: [f32; 2], y0: f32, y1: f32, wide: f32, deep: f32) {
        let base = on_ground(at);
        self.park_solid_box(
            GRANITE,
            base + Vec3::Y * (y0 + y1) / 2.0,
            Vec3::X,
            Vec3::new(wide, y1 - y0, deep),
        );
    }

    pub(super) fn square_memorials(&mut self) {
        for (which, (at, tall)) in POLES.into_iter().enumerate() {
            let base = on_ground(at);
            self.park_round(POLE, at, 0.08, base.y - 0.1, base.y + tall);
            self.tinted(0xD4AF37, |b| b.tuft(base + Vec3::Y * (tall + 0.13), Vec3::splat(0.14)));
            // The flag hangs out to the east, seen from both sides.
            let wide = if which == 1 { 1.8 } else { 1.35 };
            for (side, out) in [(0.006, Vec3::Z), (-0.006, Vec3::NEG_Z)] {
                let corner = base + Vec3::new(0.09, tall - 0.12, side);
                let place = Place {
                    corner,
                    right: Vec3::X,
                    down: Vec3::new(0.25, -1.0, 0.0).normalize(),
                    out,
                };
                self.picture(place, [90.0, 60.0], wide / 90.0, 1.0, &flag(which));
            }
        }

        // Sgt. Rodney M. Davis: a rough plinth, an upright stone, a soldier to the south and words to the north.
        let base = on_ground(DAVIS);
        self.park_slab(DAVIS, -0.1, 0.34, 1.3, 0.6);
        self.park_slab(DAVIS, 0.34, 1.86, 1.0, 0.3);
        self.park_slab([DAVIS[0] - 0.1, DAVIS[1]], 1.86, 1.91, 0.6, 0.29);
        let place = Place {
            corner: base + Vec3::new(-0.45, 1.75, 0.153),
            right: Vec3::X,
            down: Vec3::NEG_Y,
            out: Vec3::Z,
        };
        self.picture(place, [96.0, 120.0], 0.9 / 96.0, 1.0, &soldier());
        self.park_inscribe(
            CUT,
            &["MEDAL OF HONOR"],
            base + Vec3::new(0.0, 0.17, 0.305),
            Vec3::Z,
            0.0125,
        );
        self.park_inscribe(
            CUT,
            &DAVIS_WORDS,
            base + Vec3::new(0.0, 1.66, -0.153),
            Vec3::NEG_Z,
            0.0036,
        );

        // The granite bench: "Welcome Home", from the Vietnam Veterans of America.
        let base = on_ground(BENCH);
        self.park_slab(BENCH, 0.25, 0.47, 1.1, 0.55);
        self.park_slab([BENCH[0], BENCH[1] - 0.22], 0.47, 0.95, 1.1, 0.14);
        for aside in [-0.64, 0.64] {
            self.park_slab([BENCH[0] + aside, BENCH[1]], -0.1, 0.7, 0.24, 0.6);
            let at = base + Vec3::new(aside, 0.45, 0.306);
            self.tinted(CUT, |b| b.tuft(at, Vec3::new(0.085, 0.085, 0.008)));
        }
        let face = base + Vec3::new(0.0, 0.84, -0.147);
        self.park_inscribe(CUT, &["WELCOME HOME"], face, Vec3::Z, 0.011);
        self.park_inscribe(CUT, &["VIETNAM VETERANS"], face - Vec3::Y * 0.17, Vec3::Z, 0.008);

        // A low stone with two emblems, whose words have not been read.
        let base = on_ground(WEST_STONE);
        self.park_slab(WEST_STONE, -0.1, 0.15, 1.3, 0.5);
        self.park_slab(WEST_STONE, 0.15, 0.9, 1.2, 0.35);
        for aside in [-0.34, 0.34] {
            let at = base + Vec3::new(aside, 0.66, 0.178);
            self.tinted(CUT, |b| b.tuft(at, Vec3::new(0.12, 0.12, 0.008)));
        }
        for (y, wide) in [(0.45, 0.9), (0.36, 0.7), (0.27, 0.8)] {
            self.park_solid_box(
                CUT,
                base + Vec3::new(0.0, y, 0.176),
                Vec3::X,
                Vec3::new(wide, 0.018, 0.004),
            );
        }

        // Rosa Parks: an upright stone on a stepped foot, with a black and bronze plaque.
        let base = on_ground(PARKS);
        self.park_slab(PARKS, -0.1, 0.14, 1.1, 0.62);
        self.park_slab(PARKS, 0.14, 0.28, 0.98, 0.5);
        self.park_slab(PARKS, 0.28, 1.45, 0.88, 0.34);
        self.park_solid_box(
            BRONZE,
            base + Vec3::new(0.0, 1.1, 0.172),
            Vec3::X,
            Vec3::new(0.74, 0.56, 0.008),
        );
        self.park_solid_box(
            PLATE,
            base + Vec3::new(0.0, 1.1, 0.175),
            Vec3::X,
            Vec3::new(0.71, 0.53, 0.008),
        );
        let front = base + Vec3::Z * 0.181;
        self.park_inscribe(BRONZE, &["ROSA LOUISE PARKS"], front + Vec3::Y * 1.33, Vec3::Z, 0.0046);
        self.park_inscribe(
            BRONZE,
            &["'MOTHER OF THE CIVIL RIGHTS MOVEMENT'", "1913-2005"],
            front + Vec3::Y * 1.285,
            Vec3::Z,
            0.0026,
        );
        self.park_inscribe(BRONZE, &PARKS_WORDS, front + Vec3::Y * 1.22, Vec3::Z, 0.00195);

        // A brick post with a plaque in the south-east bed.
        let base = on_ground(BRICK_POST);
        self.park_solid_box(0x964C3A, base + Vec3::Y * 0.4, Vec3::X, Vec3::new(0.6, 1.0, 0.4));
        self.park_solid_box(BRONZE, base + Vec3::Y * 0.93, Vec3::X, Vec3::new(0.46, 0.06, 0.3));
    }
}

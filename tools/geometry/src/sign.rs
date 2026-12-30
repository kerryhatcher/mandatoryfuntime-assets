// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use super::*;
pub fn chance(at: IVec2, salt: u32) -> f32 {
    let mut n = (at.x as u32).wrapping_mul(0x9E37_79B1)
        ^ (at.y as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}
pub(crate) fn letter(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 27, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '3' => [31, 2, 4, 2, 1, 17, 14],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        '&' => [12, 18, 20, 8, 21, 18, 13],
        '5' => [31, 16, 30, 1, 1, 17, 14],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        ',' => [0, 0, 0, 0, 12, 4, 8],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        '\'' => [4, 4, 8, 0, 0, 0, 0],
        _ => [0; 7],
    }
}

impl Scene {
    pub fn random(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn letters(&mut self, mat: Mat, text: &str, at: Vec3, right: Vec3, out: Vec3, pixel: f32) {
        self.letters_along(mat, text, at, (right, Vec3::Y), out, pixel);
    }

    /// As `letters`, for words that run any way on a wall: the way they read, and the way their tops point.
    pub fn letters_along(
        &mut self,
        mat: Mat,
        text: &str,
        at: Vec3,
        (right, up): (Vec3, Vec3),
        out: Vec3,
        pixel: f32,
    ) {
        let start = -(text.len() as f32 * 6.0 - 1.0) / 2.0;
        for (i, c) in text.chars().enumerate() {
            for (row, bits) in letter(c).into_iter().enumerate() {
                for column in (0..5).filter(|column| bits >> (4 - column) & 1 == 1) {
                    let x = start + i as f32 * 6.0 + column as f32 + 0.5;
                    let centre = at + right * x * pixel + up * (3.0 - row as f32) * pixel;
                    let (u, v) = (right * pixel / 2.0, up * pixel / 2.0);
                    self.mat(mat).quad(
                        [
                            centre - u - v,
                            centre + u - v,
                            centre + u + v,
                            centre - u + v,
                        ],
                        out,
                    );
                }
            }
        }
    }
}

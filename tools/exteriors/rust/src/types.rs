pub use glam::*;
pub fn default<T: Default>() -> T {
    T::default()
}

#[derive(Clone, Copy)]
pub struct LinearRgba([f32; 4]);
impl LinearRgba {
    pub const WHITE: Self = Self([1.; 4]);
    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::new(r, g, b, 1.)
    }
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self([r, g, b, a])
    }
    pub fn to_f32_array(self) -> [f32; 4] {
        self.0
    }
}
#[derive(Clone, Copy)]
pub struct Transform {
    pub translation: Vec3,
    pub rotation: Quat,
}
impl Transform {
    pub fn from_translation(translation: Vec3) -> Self {
        Self {
            translation,
            rotation: Quat::IDENTITY,
        }
    }
    pub fn with_rotation(mut self, q: Quat) -> Self {
        self.rotation = q;
        self
    }
    pub fn transform_point(&self, v: Vec3) -> Vec3 {
        self.rotation * v + self.translation
    }
}

pub struct Color(LinearRgba);
impl Color {
    pub fn srgb_u8(r: u8, g: u8, b: u8) -> Self {
        Self::srgb(r as f32 / 255., g as f32 / 255., b as f32 / 255.)
    }
    pub fn srgb(r: f32, g: f32, b: f32) -> Self {
        let linear = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        Self(LinearRgba::rgb(linear(r), linear(g), linear(b)))
    }
    pub fn to_linear(self) -> LinearRgba {
        self.0
    }
}

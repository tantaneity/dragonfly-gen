use crate::color::Color;
use glam::{Vec2, Vec3};

pub struct Surface {
    pub height: f32,
    pub normal: Vec3,
    pub albedo: Color,
    pub gloss: f32,
}

pub fn lift(lean: Vec2) -> Vec3 {
    let lean = lean.clamp_length_max(0.98);
    lean.extend((1.0 - lean.length_squared()).sqrt())
}

pub fn unit(id: u32, salt: u32) -> f32 {
    crate::noise::random(glam::ivec2(id as i32, salt as i32), salt)
}

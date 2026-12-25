use crate::color::Color;
use crate::noise;
use glam::{Vec2, Vec3};

#[derive(Clone)]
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
    noise::random(glam::ivec2(id as i32, salt as i32), salt)
}

const DROP_COLOR: Color = Color(Vec3::new(0.5, 0.48, 0.44));
const DROP_RADIUS: f32 = 0.6;
const DROP_LEAN: f32 = 0.9;
const DROP_GLOSS: f32 = 1.6;
const DROP_SHADE: f32 = 0.75;

impl Surface {
    pub fn beaded(self, point: Vec2, (size, tint): (f32, f32), seed: u32) -> Surface {
        let site = noise::nearest_site(point / size, 0.95, seed ^ 0x66);
        let radius = DROP_RADIUS * (0.55 + 0.75 * unit(site.id, 5));
        let reach = -site.offset / radius;
        let level = reach.length();
        if level >= 1.0 {
            return self;
        }
        let shade = 1.0 - DROP_SHADE * level.powi(4) + 0.5 * reach.y * level;
        Surface {
            height: self.height,
            normal: lift(reach * DROP_LEAN),
            albedo: self.albedo.mix(DROP_COLOR, tint) * (shade * (0.75 + 0.7 * unit(site.id, 6))),
            gloss: DROP_GLOSS,
        }
    }
}

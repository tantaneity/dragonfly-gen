use crate::anatomy::{Insect, Part};
use crate::tone::Tone;
use crate::color::Color;
use crate::noise;
use crate::surface::Surface;
use crate::wing::Wing;
use glam::{Vec2, Vec3, ivec2, vec2, vec3};
use rayon::prelude::*;

pub const FRAME: usize = 1080;
const SUBSAMPLES: usize = 3;
const KEY_LIGHT: Vec3 = Vec3::new(-0.28, -0.42, 0.863);
const FILL: f32 = 0.42;
const KEY: f32 = 0.68;
const GLINT_SHARPNESS: f32 = 110.0;
const GLINT: f32 = 0.85;
const GLINT_COLOR: Color = Color(vec3(0.95, 0.97, 1.0));
const BODY_WARP: [(f32, f32); 2] = [(0.004, 5.0), (0.03, 0.9)];
const OCCLUSION_RADII: [f32; 2] = [4.0, 14.0];
const OCCLUSION_STRENGTH: f32 = 0.035;
const CLARITY: [(f32, f32); 2] = [(1.0, 0.55), (7.0, 0.3)];
const CLARITY_FLOOR: f32 = 0.14;
const BODY_VIVIDNESS: f32 = 0.9;
const WING_VIVIDNESS: f32 = 0.7;
const FILM_GRAIN: f32 = 0.05;

pub struct Image {
    pub pixels: Vec<Color>,
}

pub struct Shot<'a> {
    pub insect: &'a Insect,
    pub seed: u32,
}

impl Shot<'_> {
    pub fn render(&self) -> Image {
        let wings = self.grow_wings();
        let span = FRAME * SUBSAMPLES;
        let surfaces: Vec<Option<Surface>> = (0..span * span)
            .into_par_iter()
            .map(|index| self.trace(&wings, self.body_point(index % span, index / span)))
            .collect();
        let heights: Vec<f32> = (0..FRAME * FRAME)
            .into_par_iter()
            .map(|index| surfaces[middle_sample(index)].as_ref().map_or(0.0, |surface| surface.height))
            .collect();
        let shadows = OCCLUSION_RADII.map(|radius| blur(&heights, radius));
        let pixels = (0..FRAME * FRAME)
            .into_par_iter()
            .map(|index| {
                let (column, row) = (index % FRAME, index / FRAME);
                let mut total = Color::BLACK;
                for sub in 0..SUBSAMPLES * SUBSAMPLES {
                    let (x, y) = (column * SUBSAMPLES + sub % SUBSAMPLES, row * SUBSAMPLES + sub / SUBSAMPLES);
                    if let Some(surface) = &surfaces[y * span + x] {
                        let light: f32 = shadows
                            .iter()
                            .map(|shadow| 1.0 / (1.0 + OCCLUSION_STRENGTH * (shadow[index] - surface.height).max(0.0)))
                            .product();
                        total = total + self.shade(surface, light);
                    }
                }
                total * (1.0 / (SUBSAMPLES * SUBSAMPLES) as f32)
            })
            .collect();
        self.develop(pixels)
    }

    fn grow_wings(&self) -> Vec<Wing> {
        let jobs: Vec<_> = self.insect.wings.iter().flat_map(|design| [(design, true), (design, false)]).collect();
        jobs.into_par_iter()
            .enumerate()
            .map(|(index, (design, is_left))| design.grow(is_left, self.seed.wrapping_mul(31).wrapping_add(index as u32)))
            .collect()
    }

    fn body_point(&self, x: usize, y: usize) -> Vec2 {
        let point = (vec2(x as f32, y as f32) + 0.5) / SUBSAMPLES as f32;
        BODY_WARP.iter().fold(point, |warped, &(frequency, reach)| {
            warped + noise::drift(point * frequency, 2, self.seed ^ 0x3) * reach
        })
    }

    fn trace(&self, wings: &[Wing], point: Vec2) -> Option<Surface> {
        let salt = |index: usize| self.seed.wrapping_mul(97).wrapping_add(index as u32);
        let tones = &self.insect.tones;
        let graded = |tone: &Tone, vividness: f32, surface: Surface| Surface { albedo: tone.grade(surface.albedo, point).vivid(vividness), ..surface };
        let find = |parts: &[Part], base: usize| {
            let hit = parts.iter().enumerate().rev().find_map(|(index, part)| part.sample(point, salt(base + index)));
            hit.map(|surface| graded(&tones.body, BODY_VIVIDNESS, surface))
        };
        let wing = || {
            let hit = wings.iter().enumerate().rev().find_map(|(index, wing)| wing.sample(point, salt(index + 40)));
            hit.map(|surface| graded(&tones.wings, WING_VIVIDNESS, surface))
        };
        find(&self.insect.over, 0).or_else(wing).or_else(|| find(&self.insect.under, 50))
    }

    fn shade(&self, surface: &Surface, light: f32) -> Color {
        let diffuse = FILL + KEY * surface.normal.dot(KEY_LIGHT).max(0.0);
        let halfway = (KEY_LIGHT + Vec3::Z).normalize();
        let glint = surface.normal.dot(halfway).max(0.0).powf(GLINT_SHARPNESS) * GLINT * surface.gloss;
        let sheen = surface.albedo.mix(GLINT_COLOR, 0.35) * glint;
        (surface.albedo * diffuse + sheen) * light
    }

    fn develop(&self, pixels: Vec<Color>) -> Image {
        let glow: Vec<f32> = pixels.iter().map(|pixel| pixel.luminance().sqrt()).collect();
        let blurred = CLARITY.map(|(radius, amount)| (blur(&glow, radius), amount));
        let pixels = pixels
            .into_par_iter()
            .enumerate()
            .map(|(index, pixel)| {
                let cell = ivec2((index % FRAME) as i32, (index / FRAME) as i32);
                let grain = (noise::random(cell, self.seed ^ 0x6) - 0.5) * FILM_GRAIN;
                let detail: f32 = blurred
                    .iter()
                    .map(|(soft, amount)| amount * 2.0 * (glow[index] - soft[index]) / glow[index].max(CLARITY_FLOOR))
                    .sum();
                pixel * (1.0 + detail.max(-0.9) + grain)
            })
            .collect();
        Image { pixels }
    }
}

fn middle_sample(index: usize) -> usize {
    let middle = SUBSAMPLES / 2;
    (index / FRAME * SUBSAMPLES + middle) * FRAME * SUBSAMPLES + index % FRAME * SUBSAMPLES + middle
}

fn blur(field: &[f32], sigma: f32) -> Vec<f32> {
    let reach = (sigma * 2.5).ceil() as i32;
    let weights: Vec<f32> = (-reach..=reach).map(|step| (-(step * step) as f32 / (2.0 * sigma * sigma)).exp()).collect();
    let total: f32 = weights.iter().sum();
    let pass = |source: &[f32], stride: usize| -> Vec<f32> {
        (0..FRAME * FRAME)
            .into_par_iter()
            .map(|index| {
                let along = (index / stride % FRAME) as i32;
                let start = index - along as usize * stride;
                let sum: f32 = weights
                    .iter()
                    .zip(-reach..=reach)
                    .map(|(weight, step)| source[start + (along + step).clamp(0, FRAME as i32 - 1) as usize * stride] * weight)
                    .sum();
                sum / total
            })
            .collect()
    };
    pass(&pass(field, 1), FRAME)
}

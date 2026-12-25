use crate::color::Color;
use crate::curve::{closed_curve, coverage, polygon_distance, project};
use crate::noise;
use glam::{Vec2, vec2};

const WANDER_FREQUENCY: f32 = 0.03;
const EDGE_FREQUENCY: f32 = 0.16;
const EDGE_OCTAVES: u32 = 3;
const EDGE_SHARE: f32 = 2.4;
const FOCUS_FREQUENCY: f32 = 0.04;
const FOCUS_SHARE: f32 = 0.6;
const FAR: f32 = 40.0;

#[derive(Clone)]
pub enum Mark {
    Spot { center: Vec2, radius: Vec2, axis: Vec2 },
    Blob { polygon: Vec<Vec2>, low: Vec2, high: Vec2 },
    Stroke { path: Vec<(Vec2, f32)> },
}

pub fn spot(x: f32, y: f32, radius_x: f32, radius_y: f32) -> Mark {
    Mark::Spot { center: vec2(x, y), radius: vec2(radius_x, radius_y), axis: Vec2::X }
}

pub fn blob(points: &[(f32, f32)]) -> Mark {
    let corners: Vec<Vec2> = points.iter().map(|&(x, y)| vec2(x, y)).collect();
    let polygon = closed_curve(&corners);
    let low = polygon.iter().copied().fold(Vec2::MAX, Vec2::min);
    let high = polygon.iter().copied().fold(Vec2::MIN, Vec2::max);
    Mark::Blob { polygon, low, high }
}

pub fn stroke(path: &[(f32, f32, f32)]) -> Mark {
    Mark::Stroke { path: path.iter().map(|&(x, y, radius)| (vec2(x, y), radius)).collect() }
}

impl Mark {
    pub fn turned(self, degrees: f32) -> Mark {
        match self {
            Mark::Spot { center, radius, .. } => Mark::Spot { center, radius, axis: Vec2::from_angle(-degrees.to_radians()) },
            other => other,
        }
    }

    pub fn distance(&self, point: Vec2) -> f32 {
        match self {
            Mark::Spot { center, radius, axis } => {
                let local = axis.rotate(point - *center);
                let scaled = (local / *radius).length();
                let slope = (local / (*radius * *radius)).length();
                if slope < f32::EPSILON { -radius.min_element() } else { scaled * (scaled - 1.0) / slope }
            }
            Mark::Blob { polygon, low, high } => {
                let outside = (*low - point).max(point - *high).max_element();
                if outside > FAR { outside } else { polygon_distance(polygon, point) }
            }
            Mark::Stroke { path } => path
                .windows(2)
                .map(|pair| {
                    let (from, to) = (pair[0], pair[1]);
                    let along = project(point, from.0, to.0);
                    point.distance(from.0.lerp(to.0, along)) - (from.1 + (to.1 - from.1) * along)
                })
                .fold(f32::MAX, f32::min),
        }
    }
}

#[derive(Clone)]
pub struct Layer {
    color: Color,
    marks: Vec<Mark>,
    ragged: f32,
    soft: f32,
    wander: f32,
    opacity: f32,
}

pub fn layer(hex: u32, marks: Vec<Mark>) -> Layer {
    Layer { color: Color::hex(hex), marks, ragged: 0.6, soft: 1.0, wander: 1.0, opacity: 1.0 }
}

impl Layer {
    pub fn ragged(mut self, amount: f32) -> Self {
        self.ragged = amount;
        self
    }

    pub fn soft(mut self, width: f32) -> Self {
        self.soft = width;
        self
    }

    pub fn wander(mut self, reach: f32) -> Self {
        self.wander = reach;
        self
    }

    pub fn opacity(mut self, amount: f32) -> Self {
        self.opacity = amount;
        self
    }

    pub fn paint(&self, under: Color, point: Vec2, seed: u32) -> Color {
        let amount = self.amount(point, seed);
        if amount <= 0.0 { under } else { under.mix(self.color, amount) }
    }

    fn amount(&self, point: Vec2, seed: u32) -> f32 {
        let moved = point + noise::drift(point * WANDER_FREQUENCY, 2, seed ^ 0x25) * self.wander;
        let distance = self.marks.iter().map(|mark| mark.distance(moved)).fold(f32::MAX, f32::min);
        let reach = self.soft * (1.0 + FOCUS_SHARE) + self.ragged * EDGE_SHARE;
        if distance > reach {
            return 0.0;
        }
        let edge = noise::fractal(point * EDGE_FREQUENCY, EDGE_OCTAVES, seed ^ 0x11) * EDGE_SHARE * self.ragged;
        let focus = 1.0 + FOCUS_SHARE * noise::value(point * FOCUS_FREQUENCY, seed ^ 0x24);
        coverage(distance + edge, self.soft * focus) * self.opacity
    }
}

pub fn paint_all(layers: &[Layer], under: Color, point: Vec2, seed: u32) -> Color {
    layers
        .iter()
        .enumerate()
        .fold(under, |color, (index, layer)| layer.paint(color, point, seed.wrapping_add(index as u32 * 31)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_be_negative_only_inside_when_measuring_any_mark() {
        let marks = [
            spot(100.0, 0.0, 50.0, 30.0).turned(20.0),
            blob(&[(50.0, -50.0), (150.0, -50.0), (150.0, 50.0), (50.0, 50.0)]),
            stroke(&[(50.0, 0.0, 20.0), (150.0, 0.0, 20.0)]),
        ];
        for mark in marks {
            assert!(mark.distance(vec2(100.0, 0.0)) < 0.0);
            assert!(mark.distance(vec2(300.0, 0.0)) > 0.0);
        }
    }
}

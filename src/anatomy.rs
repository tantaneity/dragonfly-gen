use crate::color::Color;
use crate::curve::{closed_curve, coverage, open_curve, polygon_distance, project, ramp};
use crate::noise;
use crate::pattern::{Layer, paint_all};
use crate::surface::{Surface, lift, unit};
use crate::tone::Tone;
use crate::wing::WingDesign;
use glam::{Vec2, vec2};

const BODY_BASE: f32 = 8.0;
const GRAIN_FREQUENCY: f32 = 0.09;
const SPECKLE_FREQUENCY: f32 = 0.55;
const DENSITY_FREQUENCY: f32 = 0.05;
const DENSITY_SHARE: f32 = 0.45;
const RELIEF_FREQUENCY: f32 = 0.3;
const PLATE_LEAN: f32 = 0.95;
const PLATE_SPLIT: f32 = 0.42;
const PLATE_SPLIT_SHADE: f32 = 0.3;
const PLATE_VALLEY: f32 = 0.14;
const PLATE_CROWN: f32 = 0.42;
const PLATE_GLOW: f32 = 0.9;
const PLATE_SHADOW: f32 = 0.5;
const SILHOUETTE_FREQUENCY: f32 = 0.16;
const SILHOUETTE: f32 = 2.2;
const PLATE_FAN: f32 = 0.022;
const PLATE_STRETCH: Vec2 = Vec2::new(1.1, 0.6);
const PLATE_MERGE_FREQUENCY: f32 = 0.11;
const FURROW: (f32, f32, f32) = (14.0, 4.5, 0.6);
const PLATE_BLEND: f32 = 0.3;
const PLATE_VARY: f32 = 0.7;
const PLATE_CREASE: f32 = 0.05;
const PLATE_WARP_FREQUENCY: f32 = 0.09;
const PLATE_WARP: f32 = 6.0;
const RIM_POWER: i32 = 9;
const RIM_REACH: f32 = 0.35;
const STRAND_FREQUENCY: f32 = 42.0;
const FLAT_LEVEL: f32 = 0.985;

pub struct Plates {
    size: Vec2,
    crease: Color,
    palette: Vec<Color>,
}

enum Outline {
    Ellipse { center: Vec2, radius: Vec2, axis: Vec2 },
    Polygon { points: Vec<Vec2>, bevel: f32 },
}

pub struct Shell {
    outline: Outline,
    low: Vec2,
    high: Vec2,
    middle: f32,
    height: f32,
    color: Color,
    edge: Color,
    layers: Vec<Layer>,
    plates: Option<Plates>,
    hair: Option<(f32, Color)>,
    grain: f32,
    relief: f32,
    gloss: f32,
}

pub fn dome(x: f32, y: f32, radius_x: f32, radius_y: f32, degrees: f32, hex: u32) -> Shell {
    let reach = radius_x.max(radius_y);
    let axis = Vec2::from_angle(-degrees.to_radians());
    let center = vec2(x, y);
    let outline = Outline::Ellipse { center, radius: vec2(radius_x, radius_y), axis };
    Shell::new(outline, center - reach, center + reach, x, radius_x.min(radius_y), hex)
}

pub fn mirrored(middle: f32, half: &[(f32, f32)], bevel: f32, hex: u32) -> Shell {
    let right = half.iter().map(|&(x, y)| vec2(middle + x, y));
    let left = half.iter().rev().filter(|point| point.0 > 0.0).map(|&(x, y)| vec2(middle - x, y));
    patch(middle, &right.chain(left).collect::<Vec<_>>(), bevel, hex)
}

pub fn patch(middle: f32, corners: &[Vec2], bevel: f32, hex: u32) -> Shell {
    let points = closed_curve(corners);
    let low = points.iter().copied().fold(Vec2::MAX, Vec2::min);
    let high = points.iter().copied().fold(Vec2::MIN, Vec2::max);
    Shell::new(Outline::Polygon { points, bevel }, low, high, middle, bevel, hex)
}

impl Shell {
    pub fn plate_count(&self) -> usize {
        self.plates.as_ref().map_or(0, |plates| plates.palette.len())
    }

    fn new(outline: Outline, low: Vec2, high: Vec2, middle: f32, height: f32, hex: u32) -> Self {
        let color = Color::hex(hex);
        Shell {
            outline,
            low,
            high,
            middle,
            height,
            color,
            edge: color * RIM_REACH,
            layers: Vec::new(),
            plates: None,
            hair: None,
            grain: 0.35,
            relief: 0.3,
            gloss: 0.5,
        }
    }

    pub fn edge(mut self, hex: u32) -> Self {
        self.edge = Color::hex(hex);
        self
    }

    pub fn layers(mut self, layers: Vec<Layer>) -> Self {
        self.layers = layers;
        self
    }

    pub fn plates(mut self, width: f32, height: f32, crease: u32, palette: &[u32]) -> Self {
        let palette = palette.iter().map(|&hex| Color::hex(hex)).collect();
        self.plates = Some(Plates { size: vec2(width, height), crease: Color::hex(crease), palette });
        self
    }

    pub fn plated_like(mut self, other: &Shell, size: Vec2) -> Self {
        self.edge = other.edge;
        self.plates = other.plates.as_ref().map(|plates| Plates { size, crease: plates.crease, palette: plates.palette.clone() });
        self
    }

    pub fn hair(mut self, length: f32, hex: u32) -> Self {
        self.hair = Some((length, Color::hex(hex)));
        self
    }

    pub fn rough(mut self, grain: f32, relief: f32) -> Self {
        self.grain = grain;
        self.relief = relief;
        self
    }

    pub fn gloss(mut self, amount: f32) -> Self {
        self.gloss = amount;
        self
    }

    pub fn sample(&self, point: Vec2, seed: u32) -> Option<Surface> {
        let margin = self.hair.map_or(0.0, |hair| hair.0);
        if point.cmplt(self.low - margin).any() || point.cmpgt(self.high + margin).any() {
            return None;
        }
        let ragged = noise::fractal(point * SILHOUETTE_FREQUENCY, 3, seed ^ 0x4E) * SILHOUETTE * self.plates.as_ref().map_or(0.0, |_| 1.0);
        let (level, away) = self.level(point + ragged);
        if level >= 1.0 {
            return self.strand(point, away, seed);
        }
        let bend = level / (1.0 - level * level).max(1.0 - FLAT_LEVEL).sqrt();
        let outward = self.outward(point) * (bend / (1.0 + bend * bend).sqrt());
        let bumps = noise::drift(point * RELIEF_FREQUENCY, 3, seed ^ 0x41) * self.relief;
        let mut color = self.color.mix(self.edge, level.powi(RIM_POWER));
        let mut lean = outward + bumps;
        if let Some(plates) = &self.plates {
            let (plate_color, plate_lean) = plates.sample(point, vec2(self.middle, (self.low.y + self.high.y) * 0.5), seed);
            color = plate_color.mix(self.edge, level.powi(5));
            lean += plate_lean;
        }
        let albedo = weather(paint_all(&self.layers, color, point, seed), point, self.grain, seed);
        let height = BODY_BASE + self.height * (1.0 - level * level).max(0.0).sqrt();
        Some(Surface { height, normal: lift(lean), albedo, gloss: self.gloss })
    }

    fn level(&self, point: Vec2) -> (f32, f32) {
        match &self.outline {
            Outline::Ellipse { center, radius, axis } => {
                let level = (axis.rotate(point - *center) / *radius).length();
                (level, (level - 1.0) * radius.min_element())
            }
            Outline::Polygon { points, bevel } => {
                let distance = polygon_distance(points, point);
                (if distance > 0.0 { 1.0 } else { (1.0 + distance / bevel).max(0.0) }, distance)
            }
        }
    }

    fn outward(&self, point: Vec2) -> Vec2 {
        const STEP: f32 = 0.5;
        let at = self.level(point).1;
        let slope = vec2(self.level(point + vec2(STEP, 0.0)).1 - at, self.level(point + vec2(0.0, STEP)).1 - at);
        slope.normalize_or_zero()
    }

    fn strand(&self, point: Vec2, away: f32, seed: u32) -> Option<Surface> {
        let (length, color) = self.hair?;
        let arm = point - (self.low + self.high) * 0.5;
        let strand = noise::value(vec2(arm.to_angle() * STRAND_FREQUENCY, away * 0.06), seed ^ 0x42);
        let is_covered = away < length && strand * 0.5 + 0.5 > 0.15 + 0.7 * away / length;
        is_covered.then(|| Surface {
            height: BODY_BASE,
            normal: lift(Vec2::ZERO),
            albedo: color * ((0.4 + 0.9 * (strand * 0.5 + 0.5)) * (1.0 - away / length)),
            gloss: 0.1,
        })
    }
}

impl Plates {
    fn sample(&self, point: Vec2, Vec2 { x: middle, y: center }: Vec2, seed: u32) -> (Color, Vec2) {
        let warped = point + noise::drift(point * PLATE_WARP_FREQUENCY, 2, seed ^ 0x43) * PLATE_WARP;
        let side = if point.x < middle { -1.0 } else { 1.0 };
        let across = (warped.x - middle).abs();
        let fanned = vec2(across, center + (warped.y - center) / (1.0 + across * PLATE_FAN));
        let site = noise::nearest_site(fanned / (self.size * PLATE_STRETCH), 0.85, seed ^ 0x44);
        let pick = (unit(site.id, 7) * self.palette.len() as f32) as usize;
        let tone = 1.0 + PLATE_VARY * (unit(site.id, 8) * 2.0 - 1.0);
        let color = self.palette[pick.min(self.palette.len() - 1)] * tone;
        let inner = noise::nearest_site(fanned / (self.size * PLATE_STRETCH * PLATE_SPLIT), 1.0, seed ^ 0x4D);
        let wrinkle = 1.0 - PLATE_SPLIT_SHADE * coverage(inner.border - PLATE_CREASE, PLATE_CREASE * 1.6) * unit(site.id, 9);
        let valley = coverage(site.border - PLATE_VALLEY, PLATE_VALLEY) * (0.35 + 0.65 * unit(inner.id, 10));
        let crease = coverage(site.border - PLATE_CREASE, PLATE_CREASE).max(valley * 0.75);
        let lean = -(site.offset * PLATE_LEAN + inner.offset * PLATE_LEAN * PLATE_SPLIT) * vec2(side, 1.0);
        let merge = (0.55 + 1.3 * noise::value(fanned * PLATE_MERGE_FREQUENCY, seed ^ 0x4F)).clamp(0.12, 1.0);
        let furrow = 1.0 - FURROW.2 * (-((across - FURROW.0) / FURROW.1).powi(2)).exp();
        let crown = (site.border / PLATE_CROWN).clamp(0.0, 1.0);
        let relief = PLATE_SHADOW + (1.0 - PLATE_SHADOW) * crown + PLATE_GLOW * crown.powi(3);
        ((color * (wrinkle * relief * furrow)).mix(self.crease.mix(color, PLATE_BLEND), crease * merge), lean)
    }
}

fn weather(color: Color, point: Vec2, grain: f32, seed: u32) -> Color {
    let mottle = noise::fractal(point * GRAIN_FREQUENCY, 4, seed ^ 0x45) * 1.3;
    let speckle = noise::fractal(point * SPECKLE_FREQUENCY, 3, seed ^ 0x46);
    let density = 1.0 + DENSITY_SHARE * noise::fractal(point * DENSITY_FREQUENCY, 4, seed ^ 0x47);
    color.dense(density) * (1.0 + (mottle + speckle) * grain).max(0.05)
}

const TILE_ACROSS: f32 = 30.0;
const TILE_ALONG: f32 = 60.0;
const JOINT_ARC: f32 = 0.16;
const JOINT_LIP: f32 = 2.4;
const JOINT_LEAN: f32 = 0.5;
const FIBRE_FREQUENCY: Vec2 = Vec2::new(0.42, 0.035);
const FIBRE_SHARE: f32 = 0.55;
const SHINE_PLACE: f32 = -0.22;
const SHINE_WIDTH: f32 = 0.12;
const SHINE_SOFT: f32 = 0.16;
const TUBE_FALLOFF: f32 = 0.8;
const FLARE_POWER: i32 = 7;
const DEW_SHARE: f32 = 0.4;
const COLLAR_REACH: f32 = 4.5;
const COLLAR_GLOW: f32 = 0.55;
const COLLAR_SHADE: f32 = 0.6;

pub struct Tube {
    middle: Vec<(f32, f32)>,
    half: Vec<(f32, f32)>,
    joints: Vec<f32>,
    stops: Vec<(f32, Color)>,
    ring: (Color, f32),
    waist: f32,
    ridge: Option<(Color, f32)>,
    sides: Option<(Color, f32)>,
    segment: Vec<Layer>,
    layers: Vec<Layer>,
    shine: f32,
    grain: f32,
    gloss: f32,
    flare: f32,
    dew: Option<(f32, f32)>,
}

pub fn tube(spine: &[(f32, f32, f32)], joints: &[f32], stops: &[(f32, u32)]) -> Tube {
    Tube {
        middle: spine.iter().map(|knot| (knot.0, knot.1)).collect(),
        half: spine.iter().map(|knot| (knot.0, knot.2)).collect(),
        joints: joints.to_vec(),
        stops: stops.iter().map(|&(y, hex)| (y, Color::hex(hex))).collect(),
        ring: (Color::hex(0x080808), 1.2),
        waist: 0.08,
        ridge: None,
        sides: None,
        segment: Vec::new(),
        layers: Vec::new(),
        shine: 0.35,
        grain: 0.2,
        gloss: 0.5,
        flare: 0.0,
        dew: None,
    }
}

impl Tube {
    pub fn ring(mut self, hex: u32, width: f32) -> Self {
        self.ring = (Color::hex(hex), width);
        self
    }

    pub fn waist(mut self, amount: f32) -> Self {
        self.waist = amount;
        self
    }

    pub fn ridge(mut self, hex: u32, width: f32) -> Self {
        self.ridge = Some((Color::hex(hex), width));
        self
    }

    pub fn sides(mut self, hex: u32, from: f32) -> Self {
        self.sides = Some((Color::hex(hex), from));
        self
    }

    pub fn segment(mut self, layers: Vec<Layer>) -> Self {
        self.segment = layers;
        self
    }

    pub fn layers(mut self, layers: Vec<Layer>) -> Self {
        self.layers = layers;
        self
    }

    pub fn flare(mut self, amount: f32) -> Self {
        self.flare = amount;
        self
    }

    pub fn dew(mut self, size: f32, from: f32) -> Self {
        self.dew = Some((size, from));
        self
    }

    pub fn shine(mut self, amount: f32) -> Self {
        self.shine = amount;
        self
    }

    pub fn sample(&self, point: Vec2, seed: u32) -> Option<Surface> {
        let (top, bottom) = (self.half[0].0, self.half[self.half.len() - 1].0);
        if point.y <= top || point.y >= bottom {
            return None;
        }
        let half = ramp(&self.half, point.y);
        let across = (point.x - ramp(&self.middle, point.y)) / half;
        if across.abs() > 1.0 + self.waist.abs() + self.flare {
            return None;
        }
        let along = point.y + half * JOINT_ARC * across * across;
        let next = self.joints.partition_point(|&joint| joint <= along);
        let from = if next == 0 { top } else { self.joints[next - 1] };
        let to = self.joints.get(next).copied().unwrap_or(bottom);
        let share = (along - from) / (to - from).max(1.0);
        let swell = 1.0 - self.waist * (2.0 * share - 1.0).powi(6) + self.flare * share.powi(FLARE_POWER);
        let across = across / swell;
        if across.abs() >= 1.0 {
            return None;
        }
        let facing = (1.0 - across * across).sqrt();
        let near = if next == 0 { to - along } else { (along - from).min(to - along) };
        let color = self.paint(point, (across, share, near), (next as u32, half), seed);
        let tilt = JOINT_LEAN * ((-(to - along) / JOINT_LIP).exp() - (-(along - from) / JOINT_LIP).exp());
        let collar = 1.0 + COLLAR_GLOW * (-(to - along) / COLLAR_REACH).exp() - COLLAR_SHADE * (-(along - from) / COLLAR_REACH).exp();
        let bumps = noise::drift(point * RELIEF_FREQUENCY, 3, seed ^ 0x48) * 0.25;
        let surface = Surface {
            height: BODY_BASE + half * facing,
            normal: lift(vec2(across * 0.9, tilt) + bumps),
            albedo: color * ((1.0 - TUBE_FALLOFF * across.abs().powi(5)) * collar),
            gloss: self.gloss,
        };
        let Some((size, _)) = self.dew.filter(|dew| across.abs() > dew.1) else { return Some(surface) };
        Some(surface.beaded(point, (size, DEW_SHARE), seed))
    }

    fn paint(&self, point: Vec2, (across, share, near): (f32, f32, f32), (index, half): (u32, f32), seed: u32) -> Color {
        let mut color = self.stop_color(point.y);
        if let Some((side, from)) = self.sides {
            color = color.mix(side, coverage((from - across.abs()) * half, 1.6));
        }
        let tile = vec2(across * TILE_ACROSS, share * TILE_ALONG);
        color = paint_all(&self.segment, color, tile, seed.wrapping_add(index * 13));
        color = paint_all(&self.layers, color, point, seed);
        let fibre = noise::fractal(point * FIBRE_FREQUENCY, 3, seed ^ 0x49);
        color = weather(color, point, self.grain, seed) * (1.0 + FIBRE_SHARE * fibre);
        let broken = (0.7 + 1.2 * noise::fractal(point * vec2(0.15, 0.05), 3, seed ^ 0x4A)).clamp(0.0, 1.0);
        let shine = coverage((across - SHINE_PLACE).abs() - SHINE_WIDTH, SHINE_SOFT) * broken * self.shine;
        color = color.mix(color.dense(0.7) * 1.35 + Color::WHITE * 0.03, shine);
        if let Some((ridge, width)) = self.ridge {
            color = color.mix(ridge, coverage(across.abs() * half - width, 0.7));
        }
        let wear = 0.75 + 0.8 * noise::value(vec2(point.x * 0.12, index as f32 * 5.0), seed ^ 0x4B);
        color.mix(self.ring.0, coverage(near - self.ring.1 * 0.5, 0.8) * wear.clamp(0.2, 1.0))
    }

    fn stop_color(&self, y: f32) -> Color {
        let next = self.stops.partition_point(|stop| stop.0 <= y);
        if next == 0 {
            return self.stops[0].1;
        }
        let (from, color) = self.stops[next - 1];
        self.stops.get(next).map_or(color, |&(to, other)| color.mix(other, (y - from) / (to - from)))
    }
}

const LIMB_BASE: f32 = 3.0;
const LIMB_BRISTLE_FREQUENCY: f32 = 0.5;
const LIMB_BRISTLE: f32 = 0.5;
const LIMB_SWELL: f32 = 0.3;

pub struct Limb {
    path: Vec<(Vec2, f32)>,
    color: Color,
    swell: f32,
    low: Vec2,
    high: Vec2,
}

pub fn limb(joints: &[(f32, f32)], from: f32, to: f32, hex: u32, is_curved: bool) -> Limb {
    let corners: Vec<Vec2> = joints.iter().map(|&(x, y)| vec2(x, y)).collect();
    let points = if is_curved { open_curve(&corners) } else { corners };
    let last = (points.len() - 1) as f32;
    let radius = |index: usize| from + (to - from) * index as f32 / last;
    let path: Vec<(Vec2, f32)> = points.iter().enumerate().map(|(index, &point)| (point, radius(index))).collect();
    let margin = from.max(to) * 2.0;
    let low = points.iter().copied().fold(Vec2::MAX, Vec2::min) - margin;
    let high = points.iter().copied().fold(Vec2::MIN, Vec2::max) + margin;
    Limb { path, color: Color::hex(hex), swell: LIMB_SWELL, low, high }
}

impl Limb {
    pub fn plain(mut self) -> Self {
        self.swell = 0.0;
        self
    }

    pub fn sample(&self, point: Vec2, seed: u32) -> Option<Surface> {
        if point.cmplt(self.low).any() || point.cmpgt(self.high).any() {
            return None;
        }
        let bristle = noise::value(point * LIMB_BRISTLE_FREQUENCY, seed ^ 0x4C).max(0.0).powi(3) * LIMB_BRISTLE;
        let hits = self.path.windows(2).filter_map(|pair| {
            let along = project(point, pair[0].0, pair[1].0);
            let radius = (pair[0].1 + (pair[1].1 - pair[0].1) * along) * (0.85 + bristle + self.swell * (2.0 * along - 1.0).powi(4));
            let arm = (point - pair[0].0.lerp(pair[1].0, along)) / radius;
            (arm.length_squared() < 1.0).then_some((arm, radius))
        });
        let (arm, radius) = hits.min_by(|a, b| a.0.length_squared().total_cmp(&b.0.length_squared()))?;
        Some(Surface {
            height: LIMB_BASE + radius,
            normal: lift(arm * 0.9),
            albedo: weather(self.color, point, 0.5, seed) * (1.0 - 0.5 * arm.length_squared()),
            gloss: 0.6,
        })
    }
}

pub enum Part {
    Shell(Shell),
    Tube(Tube),
    Limb(Limb),
}

impl Part {
    pub fn plated(&self) -> Option<&Shell> {
        match self {
            Part::Shell(shell) if shell.plates.is_some() => Some(shell),
            _ => None,
        }
    }

    pub fn sample(&self, point: Vec2, seed: u32) -> Option<Surface> {
        match self {
            Part::Shell(shell) => shell.sample(point, seed),
            Part::Tube(tube) => tube.sample(point, seed),
            Part::Limb(limb) => limb.sample(point, seed),
        }
    }
}

impl From<Shell> for Part {
    fn from(shell: Shell) -> Self {
        Part::Shell(shell)
    }
}

impl From<Tube> for Part {
    fn from(tube: Tube) -> Self {
        Part::Tube(tube)
    }
}

impl From<Limb> for Part {
    fn from(limb: Limb) -> Self {
        Part::Limb(limb)
    }
}

pub struct Insect {
    pub name: &'static str,
    pub under: Vec<Part>,
    pub wings: Vec<WingDesign>,
    pub over: Vec<Part>,
    pub tones: Tones,
}

#[derive(Clone, Copy)]
pub struct Tones {
    pub wings: Tone,
    pub body: Tone,
}

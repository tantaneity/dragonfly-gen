use crate::color::Color;
use crate::curve::coverage;
use crate::noise;
use crate::pattern::{Layer, paint_all};
use crate::surface::{Surface, lift, unit};
use crate::venation::{Cells, Network, Shape, Venation};
use glam::{Vec2, vec2};

const WING_HEIGHT: f32 = 2.0;
const THORAX_CORE: f32 = 12.0;
const CROSS_SOFT: f32 = 0.55;
const VEIN_SOFT: f32 = 0.6;
const RIM_WIDTH: f32 = 1.2;
const DUSK_REACH: f32 = 3.0;
const BILLOW_REACH: f32 = 1.4;
const RELIEF_STEP: f32 = 0.5;
const RELIEF_REACH: f32 = 2.2;
const RELIEF_LEAN: f32 = 0.8;
const EMBOSS_LIGHT: Vec2 = Vec2::new(-0.55, -0.83);
const VEIN_LEAN: f32 = 1.6;
const VEIN_GLOSS: f32 = 0.9;
const PLEAT_FREQUENCY: Vec2 = Vec2::new(0.008, 0.045);
const MOTTLE_FREQUENCY: f32 = 0.35;
const MOTTLE_SHARE: f32 = 0.16;
const CROSS_FADE_FREQUENCY: f32 = 0.03;
const CROSS_FADE: f32 = 0.45;
const STIGMA_SOFT: f32 = 0.8;
const STIGMA_STREAK: f32 = 0.35;
const MEMBRANE_LEAN: f32 = 0.22;

#[derive(Clone, Copy)]
pub struct Plan {
    pub right: [f32; 4],
    pub left: [f32; 4],
    pub lead: [f32; 13],
    pub trail: [f32; 13],
}

#[derive(Clone)]
pub struct Stigma {
    pub from: f32,
    pub to: f32,
    pub depth: f32,
    pub color: Color,
}

#[derive(Clone)]
pub struct Skin {
    pub membrane: Color,
    pub pigment: Vec<Layer>,
    pub vein: Color,
    pub vein_pigment: Vec<Layer>,
    pub cross: f32,
    pub cross_width: f32,
    pub snap: f32,
    pub vary: f32,
    pub billow: f32,
    pub pleat: f32,
    pub stigma: Option<Stigma>,
    pub dew: Option<f32>,
    pub dusk: f32,
    pub gloss: f32,
    pub flush: Vec<Layer>,
    pub flush_reach: f32,
    pub bleed: f32,
    pub emboss: f32,
}

pub fn skin(membrane: u32, vein: u32) -> Skin {
    Skin {
        membrane: Color::hex(membrane),
        pigment: Vec::new(),
        vein: Color::hex(vein),
        vein_pigment: Vec::new(),
        cross: 0.8,
        cross_width: 0.45,
        snap: 0.12,
        vary: 0.1,
        billow: 0.3,
        pleat: 0.16,
        stigma: None,
        dew: None,
        dusk: 0.12,
        gloss: 0.15,
        flush: Vec::new(),
        flush_reach: 1.0,
        bleed: 0.0,
        emboss: 0.45,
    }
}

impl Skin {
    pub fn pigment(mut self, layers: Vec<Layer>) -> Self {
        self.pigment = layers;
        self
    }

    pub fn vein_pigment(mut self, layers: Vec<Layer>) -> Self {
        self.vein_pigment = layers;
        self
    }

    pub fn cross(mut self, opacity: f32, width: f32) -> Self {
        self.cross = opacity;
        self.cross_width = width;
        self
    }

    pub fn texture(mut self, vary: f32, billow: f32, pleat: f32) -> Self {
        self.vary = vary;
        self.billow = billow;
        self.pleat = pleat;
        self
    }

    pub fn snap(mut self, amount: f32) -> Self {
        self.snap = amount;
        self
    }

    pub fn stigma(mut self, from: f32, to: f32, depth: f32, hex: u32) -> Self {
        self.stigma = Some(Stigma { from, to, depth, color: Color::hex(hex) });
        self
    }

    pub fn dusk(mut self, amount: f32) -> Self {
        self.dusk = amount;
        self
    }

    pub fn emboss(mut self, amount: f32) -> Self {
        self.emboss = amount;
        self
    }

    pub fn flush(mut self, reach: f32, bleed: f32, layers: Vec<Layer>) -> Self {
        self.flush_reach = reach;
        self.bleed = bleed;
        self.flush = layers;
        self
    }

    pub fn dew(mut self, size: f32) -> Self {
        self.dew = Some(size);
        self
    }
}

#[derive(Clone)]
pub struct WingDesign {
    pub plan: Plan,
    pub veins: Venation,
    pub cells: Cells,
    pub skin: Skin,
}

pub struct Wing {
    root: Vec2,
    axis: Vec2,
    scale: f32,
    side: f32,
    shape: Shape,
    network: Network,
    skin: Skin,
}

impl WingDesign {
    fn neck(&self) -> f32 {
        ((self.plan.right[0] - self.plan.left[0]) * 0.5 - THORAX_CORE).max(0.0)
    }

    pub fn grow(&self, is_left: bool, seed: u32) -> Wing {
        let [x, y, length, degrees] = if is_left { self.plan.left } else { self.plan.right };
        let shape = Shape::new(self.plan.right[2], self.neck(), &self.plan.lead, &self.plan.trail);
        let network = Network::grow(&shape, &self.veins, self.cells, seed);
        Wing {
            root: vec2(x, y),
            axis: Vec2::from_angle(-degrees.to_radians()),
            scale: shape.length / length,
            side: if is_left { -1.0 } else { 1.0 },
            shape,
            network,
            skin: self.skin.clone(),
        }
    }
}

impl Wing {
    pub fn sample(&self, body_point: Vec2, seed: u32) -> Option<Surface> {
        let arm = (body_point - self.root) * vec2(self.side, 1.0);
        let point = self.axis.rotate(arm) * self.scale;
        if !self.shape.contains(point) {
            return None;
        }
        let cell = self.network.cell(point);
        let skin = &self.skin;
        let home = point.lerp(cell.site, skin.snap);
        let pleat = noise::fractal(point * PLEAT_FREQUENCY, 3, seed ^ 0x61);
        let mottle = noise::fractal(point * MOTTLE_FREQUENCY, 2, seed ^ 0x62);
        let billow = (-cell.border.min(self.network.ray(point)).max(0.0) / BILLOW_REACH).exp();
        let ridge = self.network.vein(point);
        let dusk = 1.0 - skin.dusk * (-ridge.max(0.0) / DUSK_REACH).exp();
        let light = dusk * (1.0 + skin.vary * (unit(cell.id, 3) * 2.0 - 1.0)) * (1.0 + skin.pleat * 2.0 * pleat) * (1.0 + MOTTLE_SHARE * mottle);
        let stained = paint_all(&skin.pigment, skin.membrane, home, seed);
        let flushed = paint_all(&skin.flush, stained, point, seed ^ 0x67);
        let mut color = stained.mix(flushed, (-(ridge.max(0.0) / skin.flush_reach).powi(2)).exp()) * (light * (1.0 - skin.billow * billow)).max(0.0);

        let vein_color = paint_all(&skin.vein_pigment, skin.vein, point, seed ^ 0x63);
        let fade = 1.0 + CROSS_FADE * 2.0 * noise::fractal(point * CROSS_FADE_FREQUENCY, 3, seed ^ 0x64);
        let cross = coverage(cell.border.min(self.network.ray(point)) - skin.cross_width, CROSS_SOFT) * (skin.cross * fade).clamp(0.0, 1.0);
        color = self.paint_stigma(color.mix(vein_color, cross), point, seed);
        let raised = coverage(ridge, VEIN_SOFT);
        let trunk_color = vein_color.mix(paint_all(&skin.flush, vein_color, point, seed ^ 0x67), skin.bleed);
        color = color.mix(trunk_color, raised.max(coverage(self.network.rim(point) - RIM_WIDTH, VEIN_SOFT) * 0.8));

        let slope = skin.emboss * (VEIN_LEAN * raised + RELIEF_LEAN * (-ridge.max(0.0) / RELIEF_REACH).exp() * (1.0 - raised));
        let uphill = vec2(self.axis.x, -self.axis.y).rotate(self.uphill(point)) * vec2(self.side, 1.0);
        let lit = 1.0 + skin.emboss * uphill.dot(EMBOSS_LIGHT) * (-ridge.max(0.0) / RELIEF_REACH).exp();
        let bulge = vec2(self.axis.x, -self.axis.y).rotate(point - cell.site).clamp_length_max(6.0) / 6.0 * vec2(self.side, 1.0);
        let gloss = skin.gloss + VEIN_GLOSS * raised;
        let surface = Surface { height: WING_HEIGHT, normal: lift(bulge * MEMBRANE_LEAN + uphill * slope), albedo: color * lit, gloss };
        Some(skin.dew.map_or(surface.clone(), |size| surface.beaded(body_point, (size, 0.0), seed)))
    }

    fn uphill(&self, point: Vec2) -> Vec2 {
        let at = self.network.vein(point);
        let slope = vec2(self.network.vein(point + vec2(RELIEF_STEP, 0.0)) - at, self.network.vein(point + vec2(0.0, RELIEF_STEP)) - at);
        slope.normalize_or_zero()
    }

    fn paint_stigma(&self, under: Color, point: Vec2, seed: u32) -> Color {
        let Some(stigma) = &self.skin.stigma else { return under };
        let u = point.x / self.shape.length;
        let depth = point.y - self.shape.edges(u).0;
        let ends = (stigma.from - u).max(u - stigma.to) * self.shape.length + (depth - stigma.depth * 0.5) * 0.5;
        let amount = coverage(ends.max(depth - stigma.depth), STIGMA_SOFT);
        let streak = 1.0 + STIGMA_STREAK * 2.0 * noise::fractal(point * vec2(0.08, 0.4), 3, seed ^ 0x65);
        under.mix(stigma.color * streak, amount)
    }
}

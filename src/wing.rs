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
const RIM_WIDTH: f32 = 0.9;
const DUSK_REACH: f32 = 3.0;
const BILLOW_REACH: f32 = 2.6;
const PLEAT_FREQUENCY: Vec2 = Vec2::new(0.008, 0.045);
const MOTTLE_FREQUENCY: f32 = 0.35;
const MOTTLE_SHARE: f32 = 0.16;
const CROSS_FADE_FREQUENCY: f32 = 0.03;
const CROSS_FADE: f32 = 0.45;
const STIGMA_SOFT: f32 = 0.8;
const STIGMA_STREAK: f32 = 0.35;
const DROP_RADIUS: f32 = 0.52;
const DROP_LEAN: f32 = 0.9;
const DROP_GLOSS: f32 = 1.6;
const DROP_SHADE: f32 = 0.55;
const MEMBRANE_LEAN: f32 = 0.10;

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
        let dusk = 1.0 - skin.dusk * (-self.network.vein(point).max(0.0) / DUSK_REACH).exp();
        let light = dusk * (1.0 + skin.vary * (unit(cell.id, 3) * 2.0 - 1.0)) * (1.0 + skin.pleat * 2.0 * pleat) * (1.0 + MOTTLE_SHARE * mottle);
        let mut color = paint_all(&skin.pigment, skin.membrane, home, seed) * (light * (1.0 - skin.billow * billow)).max(0.0);

        let vein_color = paint_all(&skin.vein_pigment, skin.vein, point, seed ^ 0x63);
        let fade = 1.0 + CROSS_FADE * 2.0 * noise::fractal(point * CROSS_FADE_FREQUENCY, 3, seed ^ 0x64);
        let cross = coverage(cell.border.min(self.network.ray(point)) - skin.cross_width, CROSS_SOFT) * (skin.cross * fade).clamp(0.0, 1.0);
        color = self.paint_stigma(color.mix(vein_color, cross), point, seed);
        let vein = coverage(self.network.vein(point), VEIN_SOFT).max(coverage(self.network.rim(point) - RIM_WIDTH, VEIN_SOFT) * 0.8);
        color = color.mix(vein_color, vein);

        let lean = (point - cell.site).clamp_length_max(6.0) / 6.0 * MEMBRANE_LEAN;
        let surface = Surface { height: WING_HEIGHT, normal: lift(lean * vec2(self.side, 1.0)), albedo: color, gloss: skin.gloss };
        Some(self.bead(surface, point, seed))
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

    fn bead(&self, surface: Surface, point: Vec2, seed: u32) -> Surface {
        let Some(size) = self.skin.dew else { return surface };
        let site = noise::nearest_site(point / size, 0.95, seed ^ 0x66);
        let radius = DROP_RADIUS * (0.55 + 0.75 * unit(site.id, 5));
        let reach = -site.offset / radius;
        let level = reach.length();
        if level >= 1.0 {
            return surface;
        }
        let shade = 1.0 - DROP_SHADE * level.powi(4) + 0.5 * reach.y * level;
        Surface {
            height: surface.height,
            normal: lift(reach * vec2(self.side, 1.0) * DROP_LEAN),
            albedo: surface.albedo * (shade * (0.8 + 0.55 * unit(site.id, 6))),
            gloss: DROP_GLOSS,
        }
    }
}

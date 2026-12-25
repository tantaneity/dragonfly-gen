mod damsels;
mod darners;
mod demoiselles;
mod lacewings;
mod plans;
mod skimmers;
mod tones;
mod veins;

use crate::anatomy::{Insect, Part, Shell, Tones, dome, limb, patch};
use crate::pattern::{layer, spot, stroke};
use crate::tone::Tone;
use crate::venation::{Cells, Venation};
use crate::wing::{Plan, Skin, WingDesign};
use glam::{Vec2, vec2};

pub fn all() -> Vec<Insect> {
    ungraded().into_iter().zip(tones::TONES).map(|(insect, [wings, body])| Insect { tones: Tones { wings, body }, ..insect }).collect()
}

pub fn ungraded() -> Vec<Insect> {
    vec![
        skimmers::dewy_darter(),
        demoiselles::banded(),
        darners::rainbow_clubtail(),
        skimmers::flame(),
        demoiselles::blue(),
        lacewings::veiled(),
        damsels::rose(),
        skimmers::opal(),
        demoiselles::emerald(),
        darners::emperor(),
        skimmers::violet_flutterer(),
        lacewings::spoonwing(),
        damsels::green_spreadwing(),
        demoiselles::cyan_jewelwing(),
        skimmers::widow(),
        skimmers::purple(),
        skimmers::red_grasshawk(),
        skimmers::roseate(),
        lacewings::owlfly(),
        skimmers::scarlet_flutterer(),
        darners::green(),
        damsels::violet_dancer(),
        skimmers::ruby_parasol(),
    ]
}

fn insect(name: &'static str, under: Body, wings: Vec<WingDesign>, over: Body) -> Insect {
    let mut over = over.parts;
    let plated = over.iter().enumerate().filter_map(|(index, part)| part.plated().map(|shell| (index, shell)));
    if let Some((index, thorax)) = plated.max_by_key(|(_, shell)| shell.plate_count()) {
        let hinges = hinges(&wings, thorax);
        over.splice(index..index, hinges);
    }
    Insect { name, under: under.parts, wings, over, tones: UNGRADED }
}

fn hinges(wings: &[WingDesign], thorax: &Shell) -> Vec<Part> {
    let sides = wings.iter().flat_map(|design| [(&design.plan, -1.0), (&design.plan, 1.0)]);
    sides
        .map(|(plan, side)| {
            let [x, y, _, degrees] = if side < 0.0 { plan.left } else { plan.right };
            let slim = (plan.trail[1].min(HINGE_BREADTH) / HINGE_BREADTH).max(0.4);
            let axis = Vec2::from_angle(degrees.to_radians());
            let place = |&(along, across): &(f32, f32)| vec2(x, y) + axis.rotate(vec2(along, across) * slim) * vec2(side, 1.0);
            let corners: Vec<Vec2> = HINGE.iter().map(place).collect();
            let middle = (plan.left[0] + plan.right[0]) * 0.5;
            patch(middle, &corners, HINGE_BEVEL * slim, 0).plated_like(thorax, HINGE_PLATE).into()
        })
        .collect()
}

const UNGRADED: Tones = Tones { wings: Tone::NEUTRAL, body: Tone::NEUTRAL };
const HINGE_BREADTH: f32 = 30.0;
const HINGE_BEVEL: f32 = 6.0;
const HINGE_PLATE: Vec2 = Vec2::new(8.0, 4.6);
const HINGE: [(f32, f32); 10] =
    [(-26.0, -10.0), (-6.0, -11.0), (6.0, -11.0), (22.0, -9.0), (12.0, -4.0), (20.0, 0.0), (9.0, 4.0), (11.0, 10.0), (-4.0, 11.0), (-26.0, 10.0)];

fn wing(plan: Plan, veins: Venation, cells: (f32, f32), skin: Skin) -> WingDesign {
    WingDesign { plan, veins, cells: Cells { root: cells.0, margin: cells.1 }, skin }
}

struct Body {
    middle: f32,
    parts: Vec<Part>,
}

impl Body {
    fn new(middle: f32) -> Self {
        Body { middle, parts: Vec::new() }
    }

    fn add(mut self, part: impl Into<Part>) -> Self {
        self.parts.push(part.into());
        self
    }

    fn pair<P: Into<Part>>(self, part: impl Fn(f32) -> P) -> Self {
        self.add(part(-1.0)).add(part(1.0))
    }

    fn at(mut self, middle: f32) -> Self {
        self.middle = middle;
        self
    }

    fn legs(self, joints: &[(f32, f32)], from: f32, to: f32, hex: u32) -> Self {
        self.mirrored_limbs(joints, (from, to), hex, false)
    }

    fn feelers(self, joints: &[(f32, f32)], from: f32, to: f32, hex: u32) -> Self {
        self.mirrored_limbs(joints, (from, to), hex, true)
    }

    fn mirrored_limbs(self, joints: &[(f32, f32)], (from, to): (f32, f32), hex: u32, is_curved: bool) -> Self {
        let middle = self.middle;
        self.pair(|side| {
            let path: Vec<(f32, f32)> = joints.iter().map(|&(x, y)| (middle + side * x, y)).collect();
            limb(&path, from, to, hex, is_curved)
        })
    }

    fn eyes(self, eye: Eye, paint: impl Fn(f32, f32, Shell) -> Shell) -> Self {
        let middle = self.middle;
        self.pair(|side| {
            let center = middle + side * eye.apart;
            let shell = dome(center, eye.y, eye.radius.0, eye.radius.1, side * eye.turn, eye.hex);
            paint(center, side, shell.rough(EYE_GRAIN, EYE_RELIEF).gloss(EYE_GLOSS))
        })
    }

    fn nape(self, y: f32, radius_x: f32, radius_y: f32, crease: u32, palette: &[u32]) -> Self {
        let shell = dome(self.middle, y, radius_x, radius_y, 0.0, crease);
        self.add(shell.plates(NAPE_PLATE, NAPE_PLATE, crease, palette).rough(0.6, 0.6))
    }

    fn knobs(self, knobs: &[(f32, f32, f32)], hex: u32) -> Self {
        let middle = self.middle;
        knobs.iter().fold(self, |body, &(y, radius_x, radius_y)| {
            let groove = |side: f32| stroke(&[(middle + side * radius_x * 0.2, y + radius_y * 0.9, 0.9), (middle + side * radius_x * 0.75, y - radius_y * 0.2, 0.4)]);
            let shell = dome(middle, y, radius_x, radius_y, 0.0, hex).rough(KNOB_GRAIN, KNOB_RELIEF).gloss(KNOB_GLOSS);
            body.add(shell.layers(vec![
                layer(KNOB_LIGHT, vec![spot(middle, y - radius_y * 0.25, radius_x * 0.3, radius_y * 0.4)]).soft(radius_x * 0.35).ragged(1.0).opacity(0.4),
                layer(KNOB_SHADE, vec![groove(-1.0), groove(1.0)]).soft(1.6).ragged(0.8).opacity(0.75),
            ]))
        })
    }
}

const KNOB_GRAIN: f32 = 0.5;
const KNOB_RELIEF: f32 = 0.5;
const KNOB_GLOSS: f32 = 1.1;
const KNOB_LIGHT: u32 = 0xfff0d8;
const KNOB_SHADE: u32 = 0x100806;
const NAPE_PLATE: f32 = 6.5;
const EYE_GRAIN: f32 = 0.12;
const EYE_RELIEF: f32 = 0.03;
const EYE_GLOSS: f32 = 0.9;

struct Eye {
    apart: f32,
    y: f32,
    radius: (f32, f32),
    turn: f32,
    hex: u32,
}

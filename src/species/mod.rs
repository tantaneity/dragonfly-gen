mod damsels;
mod darners;
mod demoiselles;
mod lacewings;
mod plans;
mod skimmers;
mod tones;
mod veins;

use crate::anatomy::{Insect, Part, Shell, dome, limb};
use crate::color::Color;
use crate::tone::Tone;
use crate::venation::{Cells, Venation};
use crate::wing::{Plan, Skin, WingDesign};

pub fn all() -> Vec<Insect> {
    ungraded().into_iter().zip(tones::TONES).map(|(insect, tone)| Insect { tone, ..insect }).collect()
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
    let thorax = (0..over.len()).filter(|&index| over[index].plate_colors().is_some()).max_by_key(|&index| over[index].plate_colors().map_or(0, <[_]>::len));
    if let Some(index) = thorax {
        let hinges = hinges(&wings, over[index].plate_colors().unwrap_or_default());
        over.splice(index + 1..index + 1, hinges);
    }
    Insect { name, under: under.parts, wings, over, tone: Tone::NEUTRAL }
}

fn hinges(wings: &[WingDesign], colors: &[Color]) -> Vec<Part> {
    let sides = wings.iter().flat_map(|design| [(&design.plan, design.plan.left, -1.0), (&design.plan, design.plan.right, 1.0)]);
    sides
        .flat_map(move |(plan, [x, y, _, degrees], side)| {
            let (sine, cosine) = degrees.to_radians().sin_cos();
            let place = move |along: f32, across: f32| (x + side * (along * cosine - across * sine), y + along * sine + across * cosine);
            let slim = (plan.trail[1].min(HINGE_BREADTH) / HINGE_BREADTH).max(0.4);
            HINGES.iter().enumerate().map(move |(index, &(from, to, radius))| {
                let path = [place(-HINGE_INSET, from * slim), place(0.0, (from + to) * 0.5 * slim), place(HINGE_REACH * slim, to * slim)];
                limb(&path, radius * slim, HINGE_TIP, 0, true).colored(colors[index % colors.len()]).into()
            })
        })
        .collect()
}

const HINGE_BREADTH: f32 = 30.0;
const HINGE_INSET: f32 = 22.0;
const HINGE_REACH: f32 = 17.0;
const HINGE_TIP: f32 = 1.2;
const HINGES: [(f32, f32, f32); 4] = [(12.0, 15.0, 3.4), (5.0, 3.0, 4.6), (-3.0, -5.0, 5.0), (-9.0, -12.0, 4.4)];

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
        knobs.iter().fold(self, |body, &(y, radius_x, radius_y)| body.add(dome(middle, y, radius_x, radius_y, 0.0, hex)))
    }
}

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

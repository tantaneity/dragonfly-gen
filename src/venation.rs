use crate::curve::{open_curve, polygon_distance, project};
use crate::noise;
use glam::{IVec2, Vec2, ivec2, vec2};
use std::ops::Range;

pub const STATIONS: [f32; 13] = [0.02, 0.06, 0.12, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.88, 0.94, 0.98];
const BROAD_BASE: f32 = 40.0;
const ROUNDING: f32 = 0.07;
const HINGE: (f32, f32) = (7.0, 9.0);
const HINGE_REACH: f32 = 27.0;
const HINGE_SQUEEZE: f32 = 0.6;
const TABLE_STEPS: usize = 512;
const EDGE_POINTS: usize = 160;
const GRID_STEP: f32 = 0.5;
const GRID_MARGIN: f32 = 4.0;
const SPLAT_REACH: f32 = 5.0;
const BARRIER: f32 = 0.36;
const HEAL_PASSES: usize = 3;
const RELAX_PASSES: usize = 7;
const RUNG_GAP: f32 = 0.95;
const RUNG_JITTER: f32 = 0.35;
const RUNG_GIVE: f32 = 0.12;
const CLEARANCE: f32 = 0.95;
const LANE_MARGIN: f32 = 1.6;
const RELAX_STRIDE: usize = 2;
const BUCKET_SPARE: f32 = 1.35;
const WIDE_SEARCH: i32 = 3;
const VEIN_WOBBLE: f32 = 1.6;
const VEIN_WOBBLE_FREQUENCY: f32 = 0.012;
const DEEPEST: f32 = 0.55;
const RAY_STEPS: usize = 40;
const SPLIT_GAP: f32 = 1.45;
const MERGE_GAP: f32 = 0.8;
const SPLIT_JITTER: f32 = 0.16;
const SPLIT_DEPTH: u32 = 8;
const FORK_JITTER: f32 = 3.0;
const SPROUT: f32 = 5.0;
const SPROUT_FLOOR: f32 = 0.35;
const TAPER: f32 = 0.55;
const OUTSIDE: u16 = 0;
const WALL: u16 = u16::MAX;

pub struct Shape {
    pub length: f32,
    neck: f32,
    is_broad: bool,
    lead: Vec<f32>,
    trail: Vec<f32>,
}

fn profile(stations: &[f32; 13], u: f32) -> f32 {
    let (first, last) = (STATIONS[0], STATIONS[12]);
    if u <= first {
        return stations[0] * (u / first).max(0.0).sqrt();
    }
    if u >= last {
        return stations[12] * ((1.0 - u) / (1.0 - last)).max(0.0).sqrt();
    }
    let index = STATIONS.partition_point(|&station| station <= u).clamp(1, 12) - 1;
    let slope = |at: usize| {
        let (low, high) = (at.saturating_sub(1), (at + 1).min(12));
        (stations[high] - stations[low]) / (STATIONS[high] - STATIONS[low])
    };
    let span = STATIONS[index + 1] - STATIONS[index];
    let t = (u - STATIONS[index]) / span;
    let (square, cube) = (t * t, t * t * t);
    stations[index] * (2.0 * cube - 3.0 * square + 1.0)
        + slope(index) * span * (cube - 2.0 * square + t)
        + stations[index + 1] * (3.0 * square - 2.0 * cube)
        + slope(index + 1) * span * (cube - square)
}

fn smooth(stations: &[f32; 13]) -> [f32; 13] {
    std::array::from_fn(|index| {
        let (before, after) = (stations[index.saturating_sub(1)], stations[(index + 1).min(12)]);
        let is_tip = index == 0 || index + 2 > stations.len() - 1;
        if is_tip { stations[index] } else { stations[index] * 0.5 + (before + after) * 0.25 }
    })
}

impl Shape {
    pub fn new(length: f32, neck: f32, lead: &[f32; 13], trail: &[f32; 13]) -> Self {
        let table = |stations| {
            let relaxed = smooth(stations);
            (0..=TABLE_STEPS).map(|step| profile(&relaxed, step as f32 / TABLE_STEPS as f32)).collect()
        };
        Shape { length, neck, is_broad: trail[0] > BROAD_BASE, lead: table(lead), trail: table(trail) }
    }

    pub fn edges(&self, u: f32) -> (f32, f32) {
        if u >= STATIONS[1] {
            return self.blade(u);
        }
        let (lead, trail) = self.blade(STATIONS[1]);
        let t = ((u * self.length + self.neck) / (STATIONS[1] * self.length + self.neck)).clamp(0.0, 1.0);
        let reach = if self.is_broad { trail.min(HINGE_REACH) } else { trail };
        let hinge = HINGE.1 + (reach - HINGE.1) * t;
        let trail = if self.is_broad && u > 0.0 {
            let turn = (1.0 - u / ROUNDING).max(0.0);
            hinge + (self.blade(u).1 - hinge) * (1.0 - turn * turn).sqrt()
        } else {
            hinge
        };
        (-HINGE.0 + (lead + HINGE.0) * t, trail)
    }

    fn blade(&self, u: f32) -> (f32, f32) {
        let position = u.clamp(0.0, 1.0) * TABLE_STEPS as f32;
        let index = (position as usize).min(TABLE_STEPS - 1);
        let read = |table: &[f32]| table[index] + (table[index + 1] - table[index]) * (position - index as f32);
        (-read(&self.lead), read(&self.trail))
    }

    pub fn contains(&self, point: Vec2) -> bool {
        if point.x <= -self.neck || point.x >= self.length {
            return false;
        }
        let (lead, trail) = self.edges(point.x / self.length);
        point.y > lead && point.y < trail
    }

    pub fn place(&self, u: f32, v: f32) -> Vec2 {
        let (lead, trail) = self.edges(u);
        vec2(u * self.length, lead + (trail - lead) * v)
    }

    pub fn bounds(&self) -> (Vec2, Vec2) {
        let high = |table: &[f32]| table.iter().copied().fold(0.0, f32::max);
        (vec2(-self.neck, -high(&self.lead)), vec2(self.length, high(&self.trail)))
    }

    fn outline(&self) -> Vec<Vec2> {
        let from = -self.neck / self.length;
        let walk = |v: f32| (0..=EDGE_POINTS).map(move |step| (from + (1.0 - from) * (0.5 - 0.5 * (step as f32 / EDGE_POINTS as f32 * std::f32::consts::PI).cos()), v));
        walk(0.0).chain(walk(1.0).collect::<Vec<_>>().into_iter().rev()).map(|(u, v)| self.place(u, v)).collect()
    }
}

#[derive(Clone, Copy)]
enum Measure {
    Share,
    Depth,
}

#[derive(Clone)]
pub struct Vein {
    path: Vec<(f32, f32)>,
    width: f32,
    measure: Measure,
}

pub fn vein(width: f32, path: &[(f32, f32)]) -> Vein {
    Vein { path: path.to_vec(), width, measure: Measure::Share }
}

pub fn rail(width: f32, path: &[(f32, f32)]) -> Vein {
    Vein { path: path.to_vec(), width, measure: Measure::Depth }
}

impl Vein {
    fn corners(&self, shape: &Shape) -> Vec<Vec2> {
        let corner = |&(u, across): &(f32, f32)| match self.measure {
            Measure::Share => shape.place(u, across),
            Measure::Depth => {
                let (lead, trail) = shape.edges(u);
                vec2(u * shape.length, lead + across.min((trail - lead) * DEEPEST))
            }
        };
        let corners = self.path.iter().map(corner);
        let is_rooted = shape.neck > 0.0 && self.path[0].0 <= 0.0;
        let hinge = self.path.first().map(corner).filter(|_| is_rooted).map(|root| {
            vec2(-shape.neck, root.y.clamp(-HINGE.0, HINGE.1) * HINGE_SQUEEZE)
        });
        hinge.into_iter().chain(corners).collect()
    }
}

#[derive(Clone)]
pub struct Venation {
    pub veins: Vec<Vein>,
    pub sweeps: Vec<Vein>,
    pub ladders: Vec<[Vein; 2]>,
}

struct Filling<'a> {
    shape: &'a Shape,
    cells: Cells,
    seed: u32,
    rays: Vec<Vec<Vec2>>,
    rungs: Vec<Vec2>,
}

impl Filling<'_> {
    fn split(&mut self, [upper, lower]: [&[Vec2]; 2], span: Range<usize>, depth: u32) {
        let key = ivec2(self.rays.len() as i32, depth as i32);
        let share = 0.5 + SPLIT_JITTER * (noise::random(key, self.seed ^ 0x71) - 0.5);
        let middle: Vec<Vec2> = upper.iter().zip(lower).map(|(a, b)| a.lerp(*b, share)).collect();
        let room = |step: usize| {
            let gap = path_distance(upper, middle[step]).min(path_distance(lower, middle[step])) * 2.0;
            gap / self.cells.size(self.shape, middle[step])
        };
        let fork = span.clone().find(|&step| step + 1 < span.end && room(step) > SPLIT_GAP).filter(|_| depth > 0);
        let Some(fork) = fork else { return self.climb([upper, lower], span) };
        let start = (fork + (noise::random(key, self.seed ^ 0x72) * FORK_JITTER) as usize).min(span.end - 2);
        let end = (start + 1..span.end).find(|&step| room(step) < MERGE_GAP).unwrap_or(span.end - 1);
        self.rays.push(middle[start..=end].to_vec());
        self.climb([upper, lower], span.start..start + 1);
        self.split([upper, &middle], start..end + 1, depth - 1);
        self.split([&middle, lower], start..end + 1, depth - 1);
        self.split([upper, lower], end..span.end, depth - 1);
    }

    fn climb(&mut self, [upper, lower]: [&[Vec2]; 2], span: Range<usize>) {
        let middle: Vec<Vec2> = upper[span.clone()].iter().zip(&lower[span]).map(|(a, b)| a.lerp(*b, 0.5)).collect();
        let mut travelled = 0.5;
        for pair in middle.windows(2) {
            let size = self.cells.size(self.shape, pair[0]) * RUNG_GAP;
            let steps = pair[0].distance(pair[1]) / size;
            travelled += steps;
            while travelled >= 1.0 {
                travelled -= 1.0;
                let key = ivec2(self.rungs.len() as i32, 0);
                let shift = (noise::random(key, self.seed ^ 0x73) - 0.5) * RUNG_JITTER;
                self.rungs.push(pair[1].lerp(pair[0], (travelled + shift) / steps.max(f32::EPSILON)));
            }
        }
    }
}

fn path_distance(path: &[Vec2], point: Vec2) -> f32 {
    let near = |pair: &[Vec2]| point.distance(pair[0].lerp(pair[1], project(point, pair[0], pair[1])));
    path.windows(2).map(near).fold(f32::MAX, f32::min)
}

fn resample(path: &[Vec2]) -> Vec<Vec2> {
    (0..=RAY_STEPS)
        .map(|step| {
            let position = step as f32 / RAY_STEPS as f32 * (path.len() - 1) as f32;
            let index = (position as usize).min(path.len() - 2);
            path[index].lerp(path[index + 1], position - index as f32)
        })
        .collect()
}

#[derive(Clone, Copy)]
pub struct Fan {
    pub count: usize,
    pub start: (f32, f32),
    pub stem: (f32, f32),
    pub finish: (f32, f32),
    pub sweep: f32,
}

impl Fan {
    pub fn veins(&self, width: f32) -> Vec<Vein> {
        (0..self.count)
            .map(|index| {
                let t = index as f32 / (self.count - 1) as f32;
                let from = self.start.0 + (self.start.1 - self.start.0) * t;
                let to = self.finish.0 + (self.finish.1 - self.finish.0) * t;
                let depth = self.stem.0 + (self.stem.1 - self.stem.0) * t;
                let bend = |s: f32| {
                    let along = from + (to - from) * (s * (1.0 + self.sweep) - self.sweep * s * s);
                    (along, depth + (1.0 - depth) * s.powf(1.0 + self.sweep))
                };
                vein(width, &[0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(bend))
            })
            .collect()
    }
}

#[derive(Clone, Copy)]
pub struct Cells {
    pub root: f32,
    pub margin: f32,
}

impl Cells {
    fn size(&self, shape: &Shape, point: Vec2) -> f32 {
        let u = (point.x / shape.length).max(0.0);
        let (lead, trail) = shape.edges(u);
        let v = ((point.y - lead) / (trail - lead).max(1.0)).clamp(0.0, 1.0);
        let outward = (0.65 * u + 0.35 * v * v + 0.25 * v).min(1.0);
        self.root + (self.margin - self.root) * outward
    }
}

pub struct Cell {
    pub site: Vec2,
    pub border: f32,
    pub id: u32,
}

pub struct Network {
    low: Vec2,
    width: usize,
    height: usize,
    regions: Vec<u16>,
    veins: Vec<f32>,
    rays: Vec<f32>,
    rim: Vec<f32>,
    sites: Sites,
}

struct Raster {
    low: Vec2,
    width: usize,
    height: usize,
}

impl Raster {
    fn splat(&self, field: &mut [f32], path: &[Vec2], radius: impl Fn(f32) -> f32) {
        let last = (path.len() - 1) as f32;
        for (index, pair) in path.windows(2).enumerate() {
            let low = ((pair[0].min(pair[1]) - SPLAT_REACH - self.low) / GRID_STEP).max(Vec2::ZERO).as_uvec2();
            let high = ((pair[0].max(pair[1]) + SPLAT_REACH - self.low) / GRID_STEP).max(Vec2::ZERO).as_uvec2();
            for row in low.y as usize..=(high.y as usize).min(self.height - 1) {
                for column in low.x as usize..=(high.x as usize).min(self.width - 1) {
                    let point = self.point(column, row);
                    let along = project(point, pair[0], pair[1]);
                    let distance = point.distance(pair[0].lerp(pair[1], along)) - radius((index as f32 + along) / last);
                    let slot = &mut field[row * self.width + column];
                    *slot = slot.min(distance);
                }
            }
        }
    }

    fn point(&self, column: usize, row: usize) -> Vec2 {
        self.low + (vec2(column as f32, row as f32) + 0.5) * GRID_STEP
    }

    fn regions(&self, shape: &Shape, lines: &[f32]) -> Vec<u16> {
        let mut regions: Vec<u16> = (0..self.width * self.height)
            .map(|index| {
                let is_open = shape.contains(self.point(index % self.width, index / self.width)) && lines[index] > BARRIER;
                if is_open { WALL - 1 } else { WALL }
            })
            .collect();
        let mut next = OUTSIDE;
        let mut queue = Vec::new();
        for start in 0..regions.len() {
            if regions[start] != WALL - 1 {
                continue;
            }
            next += 1;
            regions[start] = next;
            queue.push(start);
            while let Some(index) = queue.pop() {
                for neighbour in [index.wrapping_sub(1), index + 1, index.wrapping_sub(self.width), index + self.width] {
                    if regions.get(neighbour) == Some(&(WALL - 1)) {
                        regions[neighbour] = next;
                        queue.push(neighbour);
                    }
                }
            }
        }
        for _ in 0..HEAL_PASSES {
            self.heal(&mut regions);
        }
        regions.iter().map(|&region| if region == WALL { OUTSIDE } else { region }).collect()
    }

    fn heal(&self, regions: &mut [u16]) {
        let before = regions.to_vec();
        for (index, region) in regions.iter_mut().enumerate() {
            if *region != WALL {
                continue;
            }
            let around = [index.wrapping_sub(1), index + 1, index.wrapping_sub(self.width), index + self.width];
            *region = around.iter().filter_map(|&at| before.get(at)).copied().find(|&other| other != WALL).unwrap_or(WALL);
        }
    }
}

struct Sites {
    spots: Vec<(Vec2, u16)>,
    order: Vec<u32>,
    starts: Vec<u32>,
    low: Vec2,
    span: IVec2,
    bucket: f32,
}

impl Sites {
    fn new(spots: Vec<(Vec2, u16)>, raster: &Raster, bucket: f32) -> Self {
        let size = vec2(raster.width as f32, raster.height as f32) * GRID_STEP;
        let span = (size / bucket).ceil().as_ivec2() + 1;
        let mut sites = Sites { spots, order: Vec::new(), starts: Vec::new(), low: raster.low, span, bucket };
        sites.index();
        sites
    }

    fn index(&mut self) {
        let keys: Vec<usize> = self.spots.iter().map(|spot| self.key(self.bucket_of(spot.0))).collect();
        self.order = (0..self.spots.len() as u32).collect();
        self.order.sort_by_key(|&index| keys[index as usize]);
        let mut starts = vec![0; (self.span.x * self.span.y) as usize + 1];
        for key in keys {
            starts[key + 1] += 1;
        }
        for index in 1..starts.len() {
            starts[index] += starts[index - 1];
        }
        self.starts = starts;
    }

    fn bucket_of(&self, point: Vec2) -> IVec2 {
        ((point - self.low) / self.bucket).as_ivec2().clamp(IVec2::ZERO, self.span - 1)
    }

    fn key(&self, bucket: IVec2) -> usize {
        (bucket.y * self.span.x + bucket.x) as usize
    }

    fn around(&self, point: Vec2, region: u16, reach: i32) -> impl Iterator<Item = u32> {
        let home = self.bucket_of(point);
        let low = (home - reach).max(IVec2::ZERO);
        let high = (home + reach).min(self.span - 1);
        (low.y..=high.y)
            .flat_map(move |row| {
                let from = self.starts[self.key(ivec2(low.x, row))] as usize;
                let to = self.starts[self.key(ivec2(high.x, row)) + 1] as usize;
                self.order[from..to].iter().copied()
            })
            .filter(move |&index| self.spots[index as usize].1 == region)
    }

    fn nearest(&self, point: Vec2, region: u16) -> Option<(u32, i32)> {
        [1, WIDE_SEARCH].into_iter().find_map(|reach| {
            let distance = |index: &u32| self.spots[*index as usize].0.distance_squared(point);
            self.around(point, region, reach).min_by(|a, b| distance(a).total_cmp(&distance(b))).map(|index| (index, reach))
        })
    }
}

impl Network {
    pub fn grow(shape: &Shape, venation: &Venation, cells: Cells, seed: u32) -> Self {
        let (low, high) = shape.bounds();
        let low = low - GRID_MARGIN;
        let extent = ((high + GRID_MARGIN - low) / GRID_STEP).ceil().as_uvec2();
        let raster = Raster { low, width: extent.x as usize, height: extent.y as usize };
        let blank = vec![SPLAT_REACH; raster.width * raster.height];
        let (mut lines, mut thick, mut fine, mut rim) = (blank.clone(), blank.clone(), blank.clone(), blank);
        let mut outline = shape.outline();
        outline.push(outline[0]);
        raster.splat(&mut rim, &outline, |_| 0.0);
        let wobble = |point: Vec2| {
            let shift = noise::drift(point * VEIN_WOBBLE_FREQUENCY, 2, seed ^ 0x70) * VEIN_WOBBLE;
            point + shift * (point.x / shape.length).clamp(0.0, 1.0)
        };
        let trace = |vein: &Vein| -> Vec<Vec2> { open_curve(&vein.corners(shape)).into_iter().map(wobble).collect() };
        for vein in venation.veins.iter().chain(&venation.sweeps) {
            let path = trace(vein);
            raster.splat(&mut lines, &path, |_| 0.0);
            raster.splat(&mut thick, &path, |t| vein.width * 0.5 * (1.0 - TAPER * t) * (t * SPROUT).clamp(SPROUT_FLOOR, 1.0));
        }
        let mut filling = Filling { shape, cells, seed, rays: Vec::new(), rungs: Vec::new() };
        let sweeps: Vec<Vec<Vec2>> = venation.sweeps.iter().map(|vein| resample(&trace(vein))).collect();
        for pair in sweeps.windows(2) {
            filling.split([&pair[0], &pair[1]], 0..RAY_STEPS + 1, SPLIT_DEPTH);
        }
        let filed = filling.rungs.len();
        let mut lanes = Vec::new();
        for ladder in &venation.ladders {
            let [upper, lower] = ladder.each_ref().map(|vein| resample(&trace(vein)));
            filling.climb([&upper, &lower], 0..RAY_STEPS + 1);
            lanes.push(upper.into_iter().chain(lower.into_iter().rev()).collect::<Vec<_>>());
        }
        for ray in &filling.rays {
            raster.splat(&mut lines, ray, |_| 0.0);
            raster.splat(&mut fine, ray, |_| 0.0);
        }
        let regions = raster.regions(shape, &lines);
        let sites = settle(&filling, (filed, &lanes), (&raster, &regions));
        Network { low, width: raster.width, height: raster.height, regions, veins: thick, rays: fine, rim, sites }
    }

    pub fn cell(&self, point: Vec2) -> Cell {
        let slot = ((point - self.low) / GRID_STEP).as_ivec2().clamp(IVec2::ZERO, ivec2(self.width as i32, self.height as i32) - 1);
        let region = self.regions[slot.y as usize * self.width + slot.x as usize];
        let Some((home, reach)) = self.sites.nearest(point, region) else {
            return Cell { site: point, border: SPLAT_REACH, id: region as u32 };
        };
        let site = self.sites.spots[home as usize].0;
        let border = self
            .sites
            .around(point, region, reach)
            .filter(|&index| index != home)
            .map(|index| {
                let other = self.sites.spots[index as usize].0;
                ((site + other) * 0.5 - point).dot((other - site).normalize_or_zero())
            })
            .fold(SPLAT_REACH, f32::min);
        Cell { site, border, id: home }
    }

    pub fn vein(&self, point: Vec2) -> f32 {
        self.read(&self.veins, point)
    }

    pub fn ray(&self, point: Vec2) -> f32 {
        self.read(&self.rays, point)
    }

    pub fn rim(&self, point: Vec2) -> f32 {
        self.read(&self.rim, point)
    }

    fn read(&self, field: &[f32], point: Vec2) -> f32 {
        let position = ((point - self.low) / GRID_STEP - 0.5).max(Vec2::ZERO);
        let column = (position.x as usize).min(self.width - 2);
        let row = (position.y as usize).min(self.height - 2);
        let blend = position - vec2(column as f32, row as f32);
        let at = |x: usize, y: usize| field[(row + y) * self.width + column + x];
        let top = at(0, 0) + (at(1, 0) - at(0, 0)) * blend.x;
        let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * blend.x;
        top + (bottom - top) * blend.y
    }
}

fn settle(filling: &Filling, (filed, lanes): (usize, &[Vec<Vec2>]), (raster, regions): (&Raster, &[u16])) -> Sites {
    let Filling { shape, cells, seed, .. } = *filling;
    let region_at = |point: Vec2| {
        let slot = (point - raster.low) / GRID_STEP;
        let is_inside = slot.x >= 0.0 && slot.y >= 0.0 && (slot.x as usize) < raster.width && (slot.y as usize) < raster.height;
        if is_inside { regions[slot.y as usize * raster.width + slot.x as usize] } else { OUTSIDE }
    };
    let placed = |point: Vec2| Some((point, region_at(point))).filter(|spot| spot.1 != OUTSIDE);
    let mut spots: Vec<(Vec2, u16)> = filling.rungs.iter().copied().filter_map(placed).collect();
    let bucket = cells.root.max(cells.margin) * BUCKET_SPARE;
    let ladder = Sites::new(spots.clone(), raster, bucket);
    let is_clear = |&(point, region): &(Vec2, u16)| {
        let nearest = ladder.nearest(point, region).map_or(f32::MAX, |(index, _)| ladder.spots[index as usize].0.distance(point));
        let size = cells.size(shape, point);
        nearest > size * CLEARANCE && lanes.iter().all(|lane| polygon_distance(lane, point) > size * LANE_MARGIN)
    };
    let fine = cells.root.min(cells.margin);
    let columns = (raster.width as f32 * GRID_STEP / fine) as i32 + 1;
    let rows = (raster.height as f32 * GRID_STEP / fine) as i32 + 1;
    let slots = (0..rows).flat_map(|row| (0..columns).map(move |column| ivec2(column, row)));
    let rungs = filling.rungs[..filed].iter().filter(|&&rung| region_at(rung) != OUTSIDE).count();
    let ladders = rungs..spots.len();
    spots.extend(slots.filter_map(|slot| {
        let jitter = vec2(noise::random(slot, seed), noise::random(slot, seed ^ 0x51));
        let point = raster.low + (slot.as_vec2() + jitter) * fine;
        let keep = (fine / cells.size(shape, point)).powi(2);
        placed(point).filter(|spot| noise::random(slot, seed ^ 0x52) < keep && is_clear(spot))
    }));
    let mut sites = Sites::new(spots, raster, bucket);
    for _ in 0..RELAX_PASSES {
        relax(&mut sites, &ladders, (raster, regions), |point| cells.size(shape, point).powi(-2));
    }
    sites
}

fn relax(sites: &mut Sites, ladders: &Range<usize>, (raster, regions): (&Raster, &[u16]), density: impl Fn(Vec2) -> f32) {
    let mut sums = vec![(Vec2::ZERO, 0.0); sites.spots.len()];
    for row in (0..raster.height).step_by(RELAX_STRIDE) {
        for column in (0..raster.width).step_by(RELAX_STRIDE) {
            let region = regions[row * raster.width + column];
            if region == OUTSIDE {
                continue;
            }
            let point = raster.point(column, row);
            if let Some((nearest, _)) = sites.nearest(point, region) {
                let weight = density(point);
                let sum = &mut sums[nearest as usize];
                *sum = (sum.0 + point * weight, sum.1 + weight);
            }
        }
    }
    for (index, (spot, (total, weight))) in sites.spots.iter_mut().zip(sums).enumerate() {
        if weight > 0.0 {
            let give = if index < ladders.start { RUNG_GIVE } else if index < ladders.end { 0.0 } else { 1.0 };
            spot.0 = spot.0.lerp(total / weight, give);
        }
    }
    sites.index();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paddle() -> Shape {
        let half = [6.0, 12.0, 18.0, 24.0, 28.0, 30.0, 32.0, 32.0, 30.0, 26.0, 20.0, 14.0, 8.0];
        Shape::new(300.0, 0.0, &half, &half)
    }

    #[test]
    fn should_split_cells_along_the_vein_when_a_vein_crosses_the_wing() {
        let shape = paddle();
        let venation = Venation { veins: vec![vein(1.0, &[(0.0, 0.5), (0.5, 0.5), (1.0, 0.5)])], sweeps: Vec::new(), ladders: Vec::new() };
        let network = Network::grow(&shape, &venation, Cells { root: 8.0, margin: 6.0 }, 7);
        for x in 40..260 {
            let (above, below) = (vec2(x as f32, -6.0), vec2(x as f32, 6.0));
            assert_ne!(network.cell(above).id, network.cell(below).id);
        }
    }

    #[test]
    fn should_fork_more_rays_when_cells_are_smaller() {
        let shape = paddle();
        let count = |size: f32| {
            let mut filling = Filling { shape: &shape, cells: Cells { root: size, margin: size }, seed: 3, rays: Vec::new(), rungs: Vec::new() };
            let edge = |y: f32| resample(&[vec2(50.0, 0.0), vec2(250.0, y)]);
            filling.split([&edge(-30.0), &edge(30.0)], 0..RAY_STEPS + 1, SPLIT_DEPTH);
            filling.rays.len()
        };
        assert!(count(5.0) > count(15.0));
    }

    #[test]
    fn should_stay_near_the_stations_when_smoothing_the_outline() {
        let shape = paddle();
        assert!((shape.edges(0.5).1 - 32.0).abs() < 1.0);
        assert!(shape.contains(vec2(150.0, 30.0)) && !shape.contains(vec2(150.0, 34.0)));
    }
}

use crate::venation::{Fan, Vein, Venation, rail, vein};

const SUBCOSTA: (f32, f32, f32) = (0.55, 0.68, 0.6);

pub struct Frame {
    pub nodus: f32,
    pub stigma: (f32, f32),
    pub depth: f32,
    pub weight: f32,
}

fn front(frame: &Frame) -> Vec<Vein> {
    let Frame { nodus, stigma, depth, weight } = *frame;
    vec![
        rail(1.5 * weight, &[(0.0, depth * SUBCOSTA.0), (nodus * 0.5, depth * SUBCOSTA.1), (nodus - 0.03, depth * SUBCOSTA.2), (nodus, 0.0)]),
        rail(2.2 * weight, &[(0.0, depth * 0.8), (nodus * 0.5, depth), (nodus, depth * 0.95), (stigma.0, depth * 0.62), (stigma.1, depth * 0.55), (0.98, depth * 0.35)]),
        rail(2.2 * weight, &[(nodus, 0.0), (nodus + 0.004, depth * 0.5), (nodus + 0.012, depth * 1.25)]),
    ]
}

fn ladders(frame: &Frame) -> Vec<[Vein; 2]> {
    let Frame { nodus, stigma, depth, .. } = *frame;
    let across = |stops: [f32; 4], shares: [f32; 4]| rail(0.0, &std::array::from_fn::<_, 4, _>(|index| (stops[index], depth * shares[index])));
    let inner = [0.0, nodus * 0.5, nodus - 0.03, nodus - 0.005];
    let outer = [nodus + 0.01, stigma.0 - 0.006, stigma.1 + 0.01, 0.98];
    vec![
        [across(inner, [0.0; 4]), across(inner, [SUBCOSTA.0, SUBCOSTA.1, SUBCOSTA.2, SUBCOSTA.2])],
        [across(inner, [SUBCOSTA.0, SUBCOSTA.1, SUBCOSTA.2, SUBCOSTA.2]), across(inner, [0.8, 1.0, 0.96, 0.95])],
        [across(outer, [0.0; 4]), across(outer, [0.95, 0.62, 0.55, 0.35])],
        [across(inner, [0.8, 1.0, 0.96, 0.95]), across(inner, [1.0, 1.2, 1.3, 1.3])],
        [across(outer, [0.95, 0.62, 0.55, 0.35]), across(outer, [1.3, 1.13, 1.1, 0.8])],
    ]
}

fn stigma_ends(frame: &Frame) -> Vec<Vein> {
    let depth = frame.depth * 0.58;
    [frame.stigma.0, frame.stigma.1].map(|u| rail(1.5 * frame.weight, &[(u - 0.004, 0.0), (u, depth * 0.5), (u + 0.008, depth)])).to_vec()
}

fn first_radial(frame: &Frame) -> Vein {
    let Frame { nodus, depth, weight, .. } = *frame;
    rail(1.5 * weight, &[(0.0, depth), (nodus * 0.5, depth * 1.2), (nodus, depth * 1.3), (0.75, depth * 1.15), (0.92, depth * 1.1), (0.985, depth * 0.8)])
}

fn joined(first: Vec<Vein>, second: Vec<Vein>) -> Vec<Vein> {
    first.into_iter().chain(second).collect()
}

pub fn dragonfly_fore(frame: Frame) -> Venation {
    let weight = frame.weight;
    let nodus = frame.nodus;
    let sweeps = vec![
        first_radial(&frame),
        vein(0.7 * weight, &[(0.08, 0.36), (nodus * 0.7, 0.28), (nodus + 0.12, 0.31), (0.78, 0.38), (0.92, 0.52), (0.985, 0.7)]),
        vein(1.1 * weight, &[(0.07, 0.38), (nodus * 0.6, 0.3), (nodus + 0.05, 0.35), (0.72, 0.48), (0.86, 0.74), (0.91, 1.0)]),
        vein(1.2 * weight, &[(0.06, 0.4), (nodus * 0.45, 0.32), (nodus * 0.95, 0.38), (0.61, 0.53), (0.74, 0.8), (0.78, 1.0)]),
        vein(1.3 * weight, &[(0.03, 0.44), (0.14, 0.36), (0.3, 0.42), (0.45, 0.57), (0.57, 0.82), (0.61, 1.0)]),
        vein(1.2 * weight, &[(0.02, 0.5), (0.14, 0.44), (0.24, 0.52), (0.34, 0.68), (0.42, 0.86), (0.46, 1.0)]),
        vein(1.3 * weight, &[(0.0, 0.58), (0.08, 0.52), (0.15, 0.58), (0.21, 0.72), (0.27, 0.88), (0.3, 1.0)]),
        vein(0.0, &[(0.0, 0.7), (0.03, 0.72), (0.05, 0.78), (0.07, 0.86), (0.08, 0.94), (0.09, 1.0)]),
    ];
    let details = vec![
        vein(1.2 * weight, &[(0.14, 0.37), (0.2, 0.39), (0.17, 0.6)]),
        rail(1.2 * weight, &[(0.12, frame.depth), (0.125, frame.depth * 1.6)]),
    ];
    Venation { veins: joined(joined(front(&frame), stigma_ends(&frame)), details), sweeps, ladders: ladders(&frame) }
}

pub fn dragonfly_hind(frame: Frame) -> Venation {
    let weight = frame.weight;
    let nodus = frame.nodus;
    let sweeps = vec![
        first_radial(&frame),
        vein(0.7 * weight, &[(0.06, 0.21), (nodus * 0.7, 0.21), (nodus + 0.14, 0.27), (0.76, 0.37), (0.91, 0.52), (0.985, 0.7)]),
        vein(1.1 * weight, &[(0.05, 0.215), (nodus * 0.7, 0.22), (nodus + 0.06, 0.29), (0.7, 0.46), (0.84, 0.74), (0.9, 1.0)]),
        vein(1.2 * weight, &[(0.04, 0.22), (nodus * 0.55, 0.23), (nodus, 0.31), (0.58, 0.48), (0.71, 0.78), (0.76, 1.0)]),
        vein(1.4 * weight, &[(0.02, 0.23), (0.12, 0.235), (0.26, 0.32), (0.41, 0.49), (0.54, 0.77), (0.59, 1.0)]),
        vein(1.3 * weight, &[(0.01, 0.235), (0.12, 0.3), (0.2, 0.37), (0.31, 0.53), (0.4, 0.78), (0.44, 1.0)]),
        vein(1.4 * weight, &[(0.0, 0.24), (0.07, 0.27), (0.13, 0.37), (0.18, 0.54), (0.23, 0.78), (0.26, 1.0)]),
        vein(1.0 * weight, &[(0.0, 0.26), (0.03, 0.32), (0.06, 0.46), (0.085, 0.64), (0.1, 0.84), (0.11, 1.0)]),
        vein(0.0, &[(0.0, 0.28), (0.005, 0.42), (0.008, 0.56), (0.01, 0.7), (0.015, 0.84), (0.03, 1.0)]),
    ];
    let details = vec![
        vein(1.3 * weight, &[(0.1, 0.23), (0.17, 0.26), (0.13, 0.37)]),
        vein(1.0 * weight, &[(0.06, 0.46), (0.1, 0.62), (0.16, 0.7), (0.2, 0.62)]),
        rail(1.2 * weight, &[(0.09, frame.depth), (0.095, frame.depth * 1.4)]),
    ];
    Venation { veins: joined(joined(front(&frame), stigma_ends(&frame)), details), sweeps, ladders: ladders(&frame) }
}

pub fn demoiselle(frame: Frame, count: usize) -> Venation {
    let main = Fan { count, start: (0.02, 0.4), stem: (0.55, 0.3), finish: (0.14, 0.985), sweep: 0.55 };
    let base = vein(0.0, &[(0.0, 0.62), (0.02, 0.7), (0.03, 0.8), (0.04, 0.9), (0.05, 1.0)]);
    let radial = first_radial(&frame);
    let fan = main.veins(1.2 * frame.weight).into_iter().rev();
    let sweeps = std::iter::once(radial).chain(fan).chain(std::iter::once(base)).collect();
    let Frame { depth, weight, .. } = frame;
    let across = |width: f32, shares: [f32; 4]| rail(width * weight, &[(0.0, depth * shares[0]), (0.3, depth * shares[1]), (0.8, depth * shares[2]), (0.97, depth * shares[3])]);
    let costa = across(0.0, [0.0; 4]);
    let subcosta = across(1.0, [0.4, 0.45, 0.4, 0.25]);
    let radius = across(1.6, [0.8, 0.9, 0.8, 0.45]);
    let sector = across(0.0, [1.0, 1.24, 1.13, 0.9]);
    let ladders = vec![[costa, subcosta.clone()], [subcosta.clone(), radius.clone()], [radius.clone(), sector]];
    Venation { veins: vec![subcosta, radius], sweeps, ladders }
}

pub fn damselfly(frame: Frame) -> Venation {
    let weight = frame.weight;
    let nodus = frame.nodus;
    let sweeps = vec![
        first_radial(&frame),
        vein(1.0 * weight, &[(nodus * 0.8, 0.42), (nodus, 0.43), (0.55, 0.46), (0.75, 0.55), (0.9, 0.74), (0.96, 0.95)]),
        vein(1.0 * weight, &[(nodus * 0.7, 0.5), (nodus, 0.5), (0.5, 0.57), (0.64, 0.69), (0.78, 0.88), (0.85, 1.0)]),
        vein(1.1 * weight, &[(0.02, 0.56), (0.14, 0.58), (nodus, 0.62), (0.48, 0.72), (0.61, 0.88), (0.69, 1.0)]),
        vein(1.1 * weight, &[(0.0, 0.7), (0.1, 0.72), (nodus * 0.7, 0.76), (nodus, 0.84), (0.44, 0.93), (0.5, 1.0)]),
    ];
    Venation { veins: joined(front(&frame), stigma_ends(&frame)), sweeps, ladders: ladders(&frame) }
}

pub fn lacewing(depth: f32, weight: f32, forks: usize) -> Venation {
    let upper = Fan { count: forks, start: (0.12, 0.72), stem: (0.44, 0.34), finish: (0.5, 0.98), sweep: 0.5 };
    let lower = Fan { count: forks, start: (0.02, 0.34), stem: (0.66, 0.62), finish: (0.1, 0.47), sweep: 0.4 };
    let subcosta = rail(2.2 * weight, &[(0.0, depth * 0.55), (0.2, depth * 0.8), (0.6, depth), (0.85, depth * 0.7), (0.97, depth * 0.3)]);
    let costa = rail(0.0, &[(0.0, 0.0), (0.2, 0.0), (0.6, 0.0), (0.85, 0.0), (0.97, 0.0)]);
    let veins = vec![
        subcosta.clone(),
        rail(1.6 * weight, &[(0.0, depth * 0.8), (0.2, depth * 1.08), (0.6, depth * 1.3), (0.85, depth), (0.97, depth * 0.5)]),
        vein(1.4 * weight, &[(0.0, 0.6), (0.2, 0.6), (0.4, 0.7), (0.47, 0.9), (0.49, 1.0)]),
    ];
    let sweeps = upper.veins(weight).into_iter().rev().chain(lower.veins(weight).into_iter().rev()).collect();
    Venation { veins, sweeps, ladders: vec![[costa, subcosta]] }
}

import re
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter
from scipy.optimize import least_squares

BLUR = 5.0
STRIDE = 7
WORKERS = 6
LIT = 0.004
PERCEPTUAL = 1 / 2.4
MATRIX_PULL = 1.5
FIELD_PULL = 0.4
OUTLIER = 0.06
TONES = Path(__file__).parent.parent / "src/species/tones.rs"


def linear(path):
    pixels = np.asarray(Image.open(path).convert("RGB")) / 255.0
    decoded = np.where(pixels <= 0.04045, pixels / 12.92, ((pixels + 0.055) / 1.055) ** 2.4)
    return np.stack([gaussian_filter(decoded[..., channel], BLUR) for channel in range(3)], -1)


def fit(pair):
    reference, render = (linear(path) for path in pair)
    down, across = np.mgrid[0:1080, 0:1080] / 540.0 - 1.0
    basis = np.stack([across, down, across**2, across * down, down**2], -1)
    lit = (reference.max(-1) > LIT) & (render.max(-1) > LIT)
    lit &= (np.add(*np.indices(lit.shape)) % STRIDE) == 0
    wanted, given, field = reference[lit], render[lit], basis[lit]
    neutral = np.concatenate([np.eye(3).ravel(), np.zeros(15)])
    pull = np.concatenate([np.full(9, MATRIX_PULL), np.full(15, FIELD_PULL)]) * np.sqrt(len(wanted)) * OUTLIER

    def residual(weights):
        mixed = given @ weights[:9].reshape(3, 3).T
        graded = np.maximum(mixed * np.exp(field @ weights[9:].reshape(5, 3)), 1e-5)
        error = (graded**PERCEPTUAL - wanted**PERCEPTUAL) / OUTLIER
        robust = np.sign(error) * np.sqrt(2 * (np.sqrt(1 + error**2) - 1)) * OUTLIER
        return np.concatenate([robust.ravel(), pull * (weights - neutral)])

    return least_squares(residual, neutral, max_nfev=25).x


def rows(weights):
    return ", ".join("[" + ", ".join(f"{value:.3f}" for value in row) + "]" for row in weights.reshape(-1, 3))


def main():
    references, renders = (Path(argument) for argument in sys.argv[1:3])
    pairs = [(references / f"{render.name[:2]}.png", render) for render in sorted(renders.glob("*.png"))]
    with ProcessPoolExecutor(WORKERS) as pool:
        fits = list(pool.map(fit, pairs))
    lines = [f"    Tone {{ matrix: [{rows(weights[:9])}], field: [{rows(weights[9:])}] }}," for weights in fits]
    header = ["use crate::tone::Tone;", "", f"pub const TONES: [Tone; {len(fits)}] = ["]
    TONES.write_text("\n".join([*header, *lines, "];", ""]))


if __name__ == "__main__":
    main()

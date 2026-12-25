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
BODY_STRIDE = 2
WORKERS = 6
LIT = 0.004
PERCEPTUAL = 1 / 2.4
MATRIX_PULL = 1.5
WING_CROSSTALK_PULL = 2.5
BODY_CROSSTALK_PULL = 6.0
FIELD_PULL = 0.4
OUTLIER = 0.06
BRIGHT_SHARE = 0.5
MAX_BOOST = 1.2
MAX_LEVEL = 1.6
LEVEL_PASSES = 3
TONES = Path(__file__).parent.parent / "src/species/tones.rs"


def linear(path):
    pixels = np.asarray(Image.open(path).convert("RGB")) / 255.0
    return np.where(pixels <= 0.04045, pixels / 12.92, ((pixels + 0.055) / 1.055) ** 2.4)


def soften(image):
    return np.stack([gaussian_filter(image[..., channel], BLUR) for channel in range(3)], -1)


def vividness(colors):
    brightest = colors.max(-1)
    bright = colors[brightest > np.quantile(brightest, BRIGHT_SHARE)]
    return np.median(1.0 - bright.min(-1) / bright.max(-1))


def fit_layers(paths):
    reference, wings, body = (linear(path) for path in paths)
    is_body = soften(body).max(-1) > LIT
    return fit(reference, wings, ~is_body, WING_CROSSTALK_PULL), fit(reference, body, is_body, BODY_CROSSTALK_PULL)


def enrich(weights, reference, render, basis):
    graded = np.clip(render @ weights[:9].reshape(3, 3).T * np.exp(basis @ weights[9:].reshape(5, 3)), 0.0, 1.0)
    boost = np.clip(vividness(reference) / vividness(graded), 1.0, MAX_BOOST)
    spread = boost * np.eye(3) + (1.0 - boost) / 3.0
    enriched = spread @ weights[:9].reshape(3, 3)
    level = np.ones(3)
    for _ in range(LEVEL_PASSES):
        graded = np.clip(render @ (level[:, None] * enriched).T * np.exp(basis @ weights[9:].reshape(5, 3)), 0.0, 1.0)
        level *= ((reference**PERCEPTUAL).mean(0) / (graded**PERCEPTUAL).mean(0)) ** (1 / PERCEPTUAL)
        level = np.clip(level, 1 / MAX_LEVEL, MAX_LEVEL)
    return np.concatenate([(level[:, None] * enriched).ravel(), weights[9:]])


def fit(sharp_reference, sharp_render, allowed, crosstalk_pull):
    reference, render = soften(sharp_reference), soften(sharp_render)
    down, across = np.mgrid[0:1080, 0:1080] / 540.0 - 1.0
    basis = np.stack([across, down, across**2, across * down, down**2], -1)
    lit = allowed & (reference.max(-1) > LIT) & (render.max(-1) > LIT)
    lit &= (np.add(*np.indices(lit.shape)) % (STRIDE if allowed.mean() > 0.5 else BODY_STRIDE)) == 0
    wanted, given, field = reference[lit], render[lit], basis[lit]
    neutral = np.concatenate([np.eye(3).ravel(), np.zeros(15)])
    pull = np.concatenate([np.where(np.eye(3) > 0, MATRIX_PULL, crosstalk_pull).ravel(), np.full(15, FIELD_PULL)]) * np.sqrt(len(wanted)) * OUTLIER

    def residual(weights):
        mixed = given @ weights[:9].reshape(3, 3).T
        graded = np.maximum(mixed * np.exp(field @ weights[9:].reshape(5, 3)), 1e-5)
        error = (graded**PERCEPTUAL - wanted**PERCEPTUAL) / OUTLIER
        robust = np.sign(error) * np.sqrt(2 * (np.sqrt(1 + error**2) - 1)) * OUTLIER
        return np.concatenate([robust.ravel(), pull * (weights - neutral)])

    fitted = least_squares(residual, neutral, max_nfev=25).x
    return enrich(fitted, sharp_reference[lit], sharp_render[lit], field)


def rows(weights):
    return ", ".join("[" + ", ".join(f"{value:.3f}" for value in row) + "]" for row in weights.reshape(-1, 3))


def tone(weights):
    return f"Tone {{ matrix: [{rows(weights[:9])}], field: [{rows(weights[9:])}] }}"


def main():
    references, layers = (Path(argument) for argument in sys.argv[1:3])
    names = sorted(path.name for path in (layers / "wings").glob("*.png"))
    paths = [(references / f"{name[:2]}.png", layers / "wings" / name, layers / "body" / name) for name in names]
    with ProcessPoolExecutor(WORKERS) as pool:
        fits = list(pool.map(fit_layers, paths))
    lines = [f"    [{tone(wings)}, {tone(body)}]," for wings, body in fits]
    header = ["use crate::tone::Tone;", "", f"pub const TONES: [[Tone; 2]; {len(fits)}] = ["]
    TONES.write_text("\n".join([*header, *lines, "];", ""]))


if __name__ == "__main__":
    main()

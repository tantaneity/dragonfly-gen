# dragonfly-gen

Twenty-three dragonflies, damselflies and lacewings, all grown from code. No photos, no textures, no meshes.

![opal darter](media/opal.png)

A new insect lands every tenth of a second, a hundred in ten seconds. Species come back, individuals don't: each slot has its own seed, so the veins fork somewhere else and the pigment frays along a different edge.

![reel](media/reel.gif)

## Growing a wing

Wings are the whole point here. Main veins go down first, then rays fork between them until each gap is one cell wide. Crossveins climb those gaps like rungs, tidy ladders at the leading edge, looser rows further back. Whatever stays open fills with cells that push each other apart (real wings settle in a similar way, more or less).

Pigment sits on top in soft layers: bands, blotches, a stained root, a small dark stigma near the tip. Some colors only bleed out of the thick veins, like the red on the flame skimmer. Dew is optional.

## Bodies

An abdomen is a tube with joints, collars and a waist. The thorax gets broken into little rounded plates, and the wing hinges borrow their colors from it. Eyes are domes with a reflection painted in. Hair where hair belongs.

![species](media/species.png)

## Color

Wings and bodies are graded apart. `tools/fit_tones.py` renders each layer raw, compares it with reference frames and solves for a small color matrix plus a slow light field. Numbers go into `src/species/tones.rs`. Pixels don't.

## Layout

```
src/venation.rs   outlines, veins, rays, cells
src/wing.rs       membrane, pigment, stigma, dew
src/anatomy.rs    tubes, shells, plates, limbs
src/pattern.rs    spots, blobs, strokes
src/render.rs     light, occlusion, film
src/tone.rs       color matrix and light field
src/species/      one function per insect
tools/            color calibration
```

Rust on the CPU. `glam` for vectors, `rayon` for cores, `png` for output.

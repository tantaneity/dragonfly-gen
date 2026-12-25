# dragonfly-gen

Twenty-three dragonflies, damselflies and lacewings, all grown from code. No photos, no textures, no meshes.

![opal darter](media/opal.png)

A new insect lands every tenth of a second, a hundred in ten seconds. Species come back, individuals don't: each slot has its own seed, so the veins fork somewhere else and the pigment frays along a different edge.

![reel](media/reel.gif)

## Growing a wing

Wings are the whole point here. Main veins go down first, then rays split between them again and again until the gaps get too narrow to split. The leftover space fills with cells that push each other apart, and that's where the irregular mesh comes from (real wings settle in a similar way, more or less).

Pigment sits on top in soft layers: bands, blotches, a stained root, a small dark stigma near the tip. It can darken along thick veins too. Dew is optional.

## Bodies

An abdomen is a tube with joints, collars and a waist. The thorax gets broken into little plates, and the wing hinges borrow their colors from it. Eyes are domes with a reflection painted in. Hair where hair belongs.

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

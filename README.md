# dragonfly-gen

Procedural dragonflies in Rust. 23 species, including damselflies and lacewings.

![reel](media/reel.gif)

Wings start with a few main veins. Smaller veins branch between them until the gaps are one cell wide, then crossveins and Voronoi cells fill the rest. Every frame of the reel has its own seed, so the veins are different each time.

Color goes on top as soft bands and spots, and some of it follows the veins. Wings and body are matched to a reference video separately with a Python script.

![species](media/species.png)

The insects are in `src/species`, veins in `src/venation.rs`, wing color in `src/wing.rs`.

Same idea with other insects: [ladybug-gen](https://github.com/tantaneity/ladybug-gen), [moth-gen](https://github.com/tantaneity/moth-gen)

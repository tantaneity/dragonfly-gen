mod anatomy;
mod color;
mod curve;
mod noise;
mod pattern;
mod render;
mod species;
mod surface;
mod tone;
mod venation;
mod wing;

use anatomy::Insect;
use render::{FRAME, Shot};
use std::error::Error;
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::Path;

const REEL_ORDER: [usize; 100] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 20, 19, 16, 13, 10, 7, 4, 0, 3, 6, 9, 1, 2, 8, 5, 11,
    14, 17, 12, 15, 18, 21, 22, 21, 19, 15, 17, 13, 9, 14, 10, 6, 11, 7, 8, 4, 0, 5, 1, 2, 3, 22, 20, 18, 16, 12, 22, 19, 18, 12, 14, 17,
    13, 16, 9, 10, 11, 15, 7, 8, 5, 4, 1, 2, 0, 3, 6, 20, 21, 20, 15, 22, 18, 19, 13, 12, 4,
];
const REEL_HEIGHT: usize = 1920;
const FIRST_TOP: f32 = 680.0;
const RISE_PER_SLOT: f32 = 3.34;
const USAGE: &str = "usage: dragonfly-gen stills <directory> [name,name]\n       dragonfly-gen ungraded <directory>\n       dragonfly-gen reel <directory>";

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (Some(command), Some(directory)) = (arguments.first(), arguments.get(1)) else {
        return Err(USAGE.into());
    };
    let directory = Path::new(directory);
    fs::create_dir_all(directory)?;
    let insects = species::all();
    match command.as_str() {
        "stills" => write_stills(&insects, directory, arguments.get(2)),
        "ungraded" => write_layers(directory),
        "reel" => write_reel(&insects, directory),
        _ => Err(USAGE.into()),
    }
}

fn write_layers(directory: &Path) -> Result<(), Box<dyn Error>> {
    let wings: Vec<Insect> = species::ungraded().into_iter().map(|insect| Insect { over: Vec::new(), under: Vec::new(), ..insect }).collect();
    let bodies: Vec<Insect> = species::ungraded().into_iter().map(|insect| Insect { wings: Vec::new(), ..insect }).collect();
    for (layer, insects) in [("wings", wings), ("body", bodies)] {
        let directory = directory.join(layer);
        fs::create_dir_all(&directory)?;
        write_stills(&insects, &directory, None)?;
    }
    Ok(())
}

fn write_stills(insects: &[Insect], directory: &Path, only: Option<&String>) -> Result<(), Box<dyn Error>> {
    for (index, insect) in insects.iter().enumerate() {
        if only.is_some_and(|names| names.split(',').all(|name| name != insect.name)) {
            continue;
        }
        let image = Shot { insect, seed: index as u32 }.render();
        let bytes: Vec<u8> = image.pixels.iter().flat_map(|pixel| pixel.to_bytes()).collect();
        save(&bytes, FRAME, &directory.join(format!("{index:02}-{}.png", insect.name)))?;
    }
    Ok(())
}

fn write_reel(insects: &[Insect], directory: &Path) -> Result<(), Box<dyn Error>> {
    for (slot, &index) in REEL_ORDER.iter().enumerate() {
        let image = Shot { insect: &insects[index], seed: slot as u32 }.render();
        let top = (FIRST_TOP - RISE_PER_SLOT * slot as f32).round() as usize;
        let mut bytes = vec![0; FRAME * REEL_HEIGHT * 3];
        for (target, pixel) in bytes[top * FRAME * 3..].chunks_exact_mut(3).zip(&image.pixels) {
            target.copy_from_slice(&pixel.to_bytes());
        }
        save(&bytes, REEL_HEIGHT, &directory.join(format!("{slot:03}.png")))?;
    }
    Ok(())
}

fn save(bytes: &[u8], height: usize, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), FRAME as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    encoder.write_header()?.write_image_data(bytes)?;
    Ok(())
}

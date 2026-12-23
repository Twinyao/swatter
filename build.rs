#[path = "src/drawing.rs"]
mod drawing;
#[path = "src/icon.rs"]
mod icon;

use std::path::Path;
use std::{env, fs, io};

const ICON_SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 128];
const TYPE_ICON: u16 = 3;
const TYPE_ICON_GROUP: u16 = 14;
const TYPE_MANIFEST: u16 = 24;
const LANGUAGE_NEUTRAL: u16 = 0;
const FLAGS: u16 = 0x1030;

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=src/drawing.rs");
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=app.manifest");
    let mut resources = resource(0, 0, &[]);
    let mut group = [0, 1, ICON_SIZES.len() as u16]
        .map(u16::to_le_bytes)
        .concat();
    for (id, size) in (1_u16..).zip(ICON_SIZES) {
        let image = bitmap(size);
        group.extend([size as u8, size as u8, 0, 0]);
        group.extend([1_u16, 32].map(u16::to_le_bytes).concat());
        group.extend((image.len() as u32).to_le_bytes());
        group.extend(id.to_le_bytes());
        resources.extend(resource(TYPE_ICON, id, &image));
    }
    resources.extend(resource(TYPE_ICON_GROUP, 1, &group));
    resources.extend(resource(TYPE_MANIFEST, 1, &fs::read("app.manifest")?));

    let folder = env::var("OUT_DIR").map_err(io::Error::other)?;
    let file = Path::new(&folder).join("swatter.res");
    fs::write(&file, resources)?;
    println!("cargo:rustc-link-arg-bins={}", file.display());
    Ok(())
}

fn resource(kind: u16, id: u16, data: &[u8]) -> Vec<u8> {
    let mut bytes = (data.len() as u32).to_le_bytes().to_vec();
    bytes.extend(32_u32.to_le_bytes());
    bytes.extend([0xFFFF, kind, 0xFFFF, id].map(u16::to_le_bytes).concat());
    bytes.extend(0_u32.to_le_bytes());
    let flags = if kind == 0 { 0 } else { FLAGS };
    bytes.extend([flags, LANGUAGE_NEUTRAL].map(u16::to_le_bytes).concat());
    bytes.extend([0_u32, 0].map(u32::to_le_bytes).concat());
    bytes.extend(data);
    bytes.resize(bytes.len().next_multiple_of(4), 0);
    bytes
}

fn bitmap(size: u32) -> Vec<u8> {
    let mut bytes = [40, size, size * 2].map(u32::to_le_bytes).concat();
    bytes.extend([1_u16, 32].map(u16::to_le_bytes).concat());
    bytes.extend([0_u32; 6].map(u32::to_le_bytes).concat());
    let pixels = icon::render(size);
    for row in pixels.chunks_exact(size as usize * 4).rev() {
        for pixel in row.as_chunks::<4>().0 {
            bytes.extend([pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    let mask_row = size.div_ceil(32) * 4;
    bytes.resize(bytes.len() + (mask_row * size) as usize, 0);
    bytes
}

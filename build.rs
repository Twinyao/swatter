#[path = "src/drawing.rs"]
mod drawing;
#[path = "src/icon.rs"]
mod icon;

use std::path::Path;
use std::{env, fs, io};

const ICON_SIZES: [u32; 8] = [16, 20, 24, 32, 40, 48, 64, 128];
const TYPE_ICON: u16 = 3;
const TYPE_ICON_GROUP: u16 = 14;
const TYPE_VERSION: u16 = 16;
const TYPE_MANIFEST: u16 = 24;
const LANGUAGE_NEUTRAL: u16 = 0;
const FLAGS: u16 = 0x1030;
const BINARY: u16 = 0;
const TEXT: u16 = 1;
const ENGLISH: u16 = 0x0409;
const UNICODE: u16 = 0x04B0;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const DETAILS: [(&str, &str); 5] = [
    ("CompanyName", "Twinyao"),
    ("FileDescription", "Swatter"),
    ("FileVersion", VERSION),
    ("ProductName", "Swatter"),
    ("ProductVersion", VERSION),
];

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
    resources.extend(resource(TYPE_VERSION, 1, &version_info()));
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
    align(&mut bytes);
    bytes
}

fn align(bytes: &mut Vec<u8>) {
    bytes.resize(bytes.len().next_multiple_of(4), 0);
}

fn version_info() -> Vec<u8> {
    let details = DETAILS
        .map(|(name, text)| version_block(name, TEXT, &wide(text), &[]))
        .concat();
    let table = format!("{ENGLISH:04X}{UNICODE:04X}");
    let table = version_block(&table, TEXT, &[], &details);
    let language = [ENGLISH, UNICODE].map(u16::to_le_bytes).concat();
    let language = version_block("Translation", BINARY, &language, &[]);
    let parts = [
        version_block("StringFileInfo", TEXT, &[], &table),
        version_block("VarFileInfo", TEXT, &[], &language),
    ];
    version_block(
        "VS_VERSION_INFO",
        BINARY,
        &version_numbers(),
        &parts.concat(),
    )
}

fn version_numbers() -> Vec<u8> {
    let numbers: Vec<u32> = VERSION.split('.').flat_map(str::parse).collect();
    let high = numbers[0] << 16 | numbers[1];
    let low = numbers[2] << 16;
    [
        0xFEEF_04BD,
        0x0001_0000,
        high,
        low,
        high,
        low,
        0x3F,
        0,
        0x0004_0004,
        1,
        0,
        0,
        0,
    ]
    .map(u32::to_le_bytes)
    .concat()
}

fn version_block(name: &str, kind: u16, value: &[u8], children: &[u8]) -> Vec<u8> {
    let unit = if kind == TEXT { 2 } else { 1 };
    let value_length = (value.len() / unit) as u16;
    let mut bytes = [0, value_length, kind].map(u16::to_le_bytes).concat();
    bytes.extend(wide(name));
    align(&mut bytes);
    bytes.extend(value);
    align(&mut bytes);
    bytes.extend(children);
    let length = bytes.len() as u16;
    bytes[..2].copy_from_slice(&length.to_le_bytes());
    bytes
}

fn wide(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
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

//! Sponge .schem schematic export.
//!
//! Writes Sponge Schematic v2 format (gzipped NBT). Produces a single
//! `.schem` file readable by WorldEdit, FastAsyncWorldEdit, Litematica
//! (via the schematic importer), and most other Minecraft schematic-
//! handling tools.
//!
//! Scope: blocks only. Block entities (signs, banners, chests with
//! contents), entities, and biome data are not currently written.
//! Atlasmc generates very few block entities, so this is mostly cosmetic.
//! Block-state properties (e.g., stair facing, slab type) are also not
//! preserved in this initial version — the schematic writes the bare
//! block name. Full property preservation is a follow-up.

use crate::coordinate_system::cartesian::XZBBox;
use crate::world_editor::common::{WorldToModify, MIN_Y};
use colored::Colorize;
use fastnbt::ByteArray;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Minecraft DataVersion. 3953 = 1.21.4. Schematics are forward-compatible
/// across DataVersions in practice — readers tolerate older version
/// numbers — so the exact value here is informational, not load-bearing.
const SCHEM_DATA_VERSION: i32 = 3953;

/// Sponge Schematic format spec version.
const SCHEM_VERSION: i32 = 2;

/// Default Y range for the export window. Atlasmc generation rarely
/// uses the full vanilla range; -64..=320 covers post-1.18 worlds.
const DEFAULT_Y_MIN: i32 = MIN_Y;
const DEFAULT_Y_MAX: i32 = 320;

#[derive(Serialize)]
struct SpongeSchematic {
    #[serde(rename = "Version")]
    version: i32,
    #[serde(rename = "DataVersion")]
    data_version: i32,
    #[serde(rename = "Width")]
    width: i16,
    #[serde(rename = "Height")]
    height: i16,
    #[serde(rename = "Length")]
    length: i16,
    #[serde(rename = "Offset")]
    offset: [i32; 3],
    #[serde(rename = "Metadata")]
    metadata: SchematicMetadata,
    #[serde(rename = "Palette")]
    palette: HashMap<String, i32>,
    #[serde(rename = "PaletteMax")]
    palette_max: i32,
    #[serde(rename = "BlockData")]
    block_data: ByteArray,
}

#[derive(Serialize)]
struct SchematicMetadata {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Author")]
    author: String,
}

/// Write a Sponge Schematic v2 file covering the bbox at the given Y range.
///
/// `y_min..=y_max` is the inclusive vertical slice. Pass `None` for either
/// to use sensible defaults (`MIN_Y..=320`, the post-1.18 Java vanilla range).
///
/// The output file gets gzip-compressed automatically. Convention is to
/// use the `.schem` extension; this function doesn't enforce that.
pub fn write_sponge_schematic(
    world: &WorldToModify,
    xzbbox: &XZBBox,
    y_range: Option<(i32, i32)>,
    out_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let (y_min, y_max) = y_range.unwrap_or((DEFAULT_Y_MIN, DEFAULT_Y_MAX));
    if y_max < y_min {
        return Err(format!("invalid Y range: y_max ({y_max}) < y_min ({y_min})").into());
    }

    let min_x = xzbbox.min_x();
    let min_z = xzbbox.min_z();
    let max_x = xzbbox.max_x();
    let max_z = xzbbox.max_z();

    let width_i32 = max_x - min_x + 1;
    let length_i32 = max_z - min_z + 1;
    let height_i32 = y_max - y_min + 1;

    // Sponge schematic dimensions are i16. Cap at i16::MAX to avoid silent wraps.
    if width_i32 > i16::MAX as i32 || height_i32 > i16::MAX as i32 || length_i32 > i16::MAX as i32 {
        return Err(format!(
            "schematic dimensions exceed Sponge format limit (i16::MAX = 32767): \
             width={width_i32} height={height_i32} length={length_i32}"
        )
        .into());
    }

    let width = width_i32 as i16;
    let length = length_i32 as i16;
    let height = height_i32 as i16;

    let total_blocks = (width as usize)
        .saturating_mul(length as usize)
        .saturating_mul(height as usize);

    println!(
        "{} Building {}x{}x{} Sponge schematic ({} block cells)...",
        "  [+]".bold(),
        width,
        height,
        length,
        total_blocks
    );

    let mut palette: HashMap<String, i32> = HashMap::new();
    // Air goes first — most cells are air, so a 1-byte varint (index 0) on
    // the most common block is a meaningful file-size win.
    palette.insert("minecraft:air".to_string(), 0);
    let mut next_index: i32 = 1;

    // VarInt encoding produces 1-5 bytes per cell. Most palette indices fit
    // in 1-2 bytes, so reserving `total_blocks` is a reasonable lower bound.
    let mut block_data: Vec<u8> = Vec::with_capacity(total_blocks);

    // Sponge order: x varies fastest, then z, then y.
    // Flat-index formula: i = y*width*length + z*width + x.
    for y_iter in 0..height_i32 {
        let y = y_min + y_iter;
        for z_iter in 0..length_i32 {
            let z = min_z + z_iter;
            for x_iter in 0..width_i32 {
                let x = min_x + x_iter;

                let block_id = match world.get_block(x, y, z) {
                    Some(b) => format!("{}:{}", b.namespace(), b.name()),
                    None => "minecraft:air".to_string(),
                };

                let palette_idx = if let Some(&idx) = palette.get(&block_id) {
                    idx
                } else {
                    let idx = next_index;
                    palette.insert(block_id, idx);
                    next_index += 1;
                    idx
                };

                write_varint(&mut block_data, palette_idx as u32);
            }
        }
    }

    let palette_max = next_index;

    println!(
        "{} Palette: {} unique blocks. Encoded BlockData: {} bytes pre-gzip.",
        "  [+]".bold(),
        palette_max,
        block_data.len()
    );

    // ByteArray wraps Vec<i8>; cast each u8 to i8 (byte reinterpretation,
    // not value-preserving — NBT byte arrays are signed and that's fine).
    let block_data_i8: Vec<i8> = block_data.into_iter().map(|b| b as i8).collect();

    let schematic = SpongeSchematic {
        version: SCHEM_VERSION,
        data_version: SCHEM_DATA_VERSION,
        width,
        height,
        length,
        offset: [0, 0, 0],
        metadata: SchematicMetadata {
            name: out_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Atlasmc Schematic")
                .to_string(),
            author: format!("Atlasmc/{}", env!("CARGO_PKG_VERSION")),
        },
        palette,
        palette_max,
        block_data: ByteArray::new(block_data_i8),
    };

    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let file = File::create(out_path)?;
    let mut encoder = GzEncoder::new(BufWriter::new(file), Compression::default());
    fastnbt::to_writer(&mut encoder, &schematic)?;
    encoder.finish()?.flush()?;

    println!(
        "{} Schematic written to: {}",
        "Done!".green().bold(),
        out_path.display()
    );

    Ok(())
}

/// VarInt encoding per the Sponge schematic v2 spec (same wire format as
/// the Minecraft Java network protocol's VarInt).
fn write_varint(buf: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        buf.push(byte);
        if value == 0 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_zero() {
        let mut buf = vec![];
        write_varint(&mut buf, 0);
        assert_eq!(buf, vec![0x00]);
    }

    #[test]
    fn varint_small() {
        let mut buf = vec![];
        write_varint(&mut buf, 127);
        assert_eq!(buf, vec![0x7F]);
    }

    #[test]
    fn varint_two_byte() {
        let mut buf = vec![];
        write_varint(&mut buf, 128);
        assert_eq!(buf, vec![0x80, 0x01]);
    }

    #[test]
    fn varint_300() {
        // From Minecraft wiki VarInt examples: 300 -> 0xAC 0x02
        let mut buf = vec![];
        write_varint(&mut buf, 300);
        assert_eq!(buf, vec![0xAC, 0x02]);
    }
}

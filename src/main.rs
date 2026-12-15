use std::{
    fs::{File, read_dir},
    path::PathBuf,
    process::exit,
};

use fastanvil::Region;

use crate::chunk::{Chunk, PaletteEntry};

mod chunk;

fn main() {
    let args = std::env::args().collect::<Vec<String>>();

    let mut world_path = PathBuf::from(match args.get(1) {
        Some(path) => path,
        None => {
            eprintln!(
                "usage: {} path/to/world",
                args.first().unwrap_or(&"findshapemc".to_string())
            );
            exit(1);
        }
    });

    if !world_path.exists() || !world_path.is_dir() {
        eprintln!(
            "{} does not exist or is not a directory",
            world_path.display()
        );
        exit(1);
    };

    {
        let mut temp = world_path.clone();
        temp.push("dimensions");
        if !temp.exists() {
            world_path.push("region");
        } else {
            world_path.push("dimensions");
            world_path.push("minecraft");
            world_path.push("overworld");
            world_path.push("region");
        }
    }

    let regions_dir = match read_dir(world_path) {
        Ok(regions) => regions,
        Err(e) => {
            eprintln!("failed to read overworld regions. is the world valid?");
            exit(e.raw_os_error().unwrap_or(1));
        }
    };

    let mut chunks: Vec<Chunk> = Vec::new();

    for region_file in regions_dir.flatten() {
        let path = region_file.path();
        if let Some(extension) = path.extension()
            && extension == "mca"
        {
            println!("reading {}", path.display());

            let file = match File::open(&path) {
                Ok(file) => file,
                Err(_e) => {
                    eprintln!("failed to read {}, skipping", path.display());
                    continue;
                }
            };

            let mut region = match Region::from_stream(file) {
                Ok(region) => region,
                Err(_e) => {
                    eprintln!("failed to read region {}, skipping", path.display());
                    continue;
                }
            };

            for x in 0..32 {
                for z in 0..32 {
                    let chunk = match region.read_chunk(x, z) {
                        Ok(Some(chunk)) => chunk,
                        Ok(None) => continue,
                        Err(_) => {
                            eprintln!("data of chunk ({x},{z}) in {} is invalid", path.display());
                            continue;
                        }
                    };

                    let parsed: Chunk = match fastnbt::from_bytes(&chunk) {
                        Ok(parsed) => parsed,
                        Err(e) => {
                            eprintln!("failed to parse chunk ({x},{z}): {e:?}");
                            continue;
                        }
                    };

                    chunks.push(parsed);
                }
            }
        }
    }

    println!("read {} chunks", chunks.len());

    /*let mut searching = true;
    let mut found_chunk = &Chunk { data_version: 0, x: 0, z: 0, y: 0, sections: Vec::new() };
    for chunk in &chunks {
        for section in &chunk.sections {
            if let Some(block_states) = &section.block_states {
                for palette in &block_states.palette {
                    if let Some(name) = palette.name()
                        && name.contains("stone")
                    {
                        found_chunk = chunk;
                        searching = false;
                        break;
                    }
                }
            }
            if !searching {
                break;
            }
        }
        if !searching {
            break;
        }
    }*/

    for chunk in chunks {
        if chunk.heightmaps.motion_blocking.is_none() {
            continue;
        }

        let mut heights = Vec::new();
        for z in 0..16 {
            let mut row = Vec::new();
            for x in 0..16 {
                row.push(chunk.get_top_y(x, z).unwrap_or(0));
            }
            heights.push(row);
        }

        for row in heights {
            println!("{:?}", row);
        }

        break;
    }

    #[cfg(feature = "debug")]
    {
        let chunks_json = serde_json::to_string(chunk).expect("failed to serialize chunks");
        std::fs::write("chunk.json", chunks_json);
        println!("wrote chunk into chunk.json");
    }
}

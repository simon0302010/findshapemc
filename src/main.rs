use std::{
    fs::{File, read_dir},
    path::PathBuf,
    process::exit,
};

use fastanvil::Region;

use crate::chunk::Chunk;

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

    world_path.push("dimensions");
    world_path.push("minecraft");
    world_path.push("overworld");
    world_path.push("region");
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

            let mut file = match File::open(&path) {
                Ok(file) => file,
                Err(e) => {
                    eprintln!("failed to read {}, skipping", path.display());
                    continue;
                }
            };

            let mut region = match Region::from_stream(file) {
                Ok(region) => region,
                Err(e) => {
                    eprintln!("failed to read region {}, skipping", path.display());
                    continue;
                }
            };

            let file_name_parts = path
                .clone()
                .file_name()
                .expect("failed to get filename")
                .display()
                .to_string()
                .split(".")
                .map(|s| s.to_string())
                .collect::<Vec<String>>();
            let region_x = file_name_parts[1]
                .parse::<i32>()
                .expect("failed to parse region file name");
            let region_y = file_name_parts[2]
                .parse::<i32>()
                .expect("failed to parse region file name");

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

    println!("first chunk: {:?}", chunks.first());
}

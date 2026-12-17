use std::{
    fs::{File, read_dir},
    path::PathBuf,
    process::exit,
};

use fastanvil::Region;

use crate::{Range, chunk::Chunk, vec2::Vec2};

pub fn read_regions_folder(path: &String) -> PathBuf {
    let mut world_path = PathBuf::from(path);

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

    world_path
}

pub fn read_chunks(directory: PathBuf) -> Vec<Chunk> {
    let regions_dir = match read_dir(directory) {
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

    chunks
}

// Returns a heightmap of the range. Range in chunks.
pub fn load_area(chunks: &Vec<Chunk>, range_x: &Range, range_z: &Range) -> Vec2 {
    let mut heightmap = vec![
        vec![0; (range_z.high - range_z.low).abs() as usize + 1];
        (range_x.high - range_x.low).abs() as usize + 1
    ];

    for (i, chunk) in chunks.iter().enumerate() {
        // Check whether chunk is inside range
        if chunk.x >= range_x.low
            && chunk.x <= range_x.high
            && chunk.z >= range_z.low
            && chunk.z <= range_z.high
        {
            let offset_x = chunk.x * 16;
            let offset_z = chunk.z * 16;

            for x in 0..16 {
                for z in 0..16 {
                    let surface_y = chunk.get_top_y(x, z).unwrap_or(0);

                    heightmap[offset_x as usize + x][offset_z as usize + z] = surface_y;
                }
            }
        }

        if i % 100 == 0 {
            println!("processed {}/{} chunks", i + 1, chunks.len())
        }
    }

    #[cfg(feature = "debug")]
    println!(
        "loaded {} blocks",
        heightmap.iter().flatten().collect::<Vec<&i32>>().len()
    );

    heightmap
}

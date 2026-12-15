use std::{path::PathBuf, process::exit};

use crate::regions::read_chunks;

mod chunk;
mod regions;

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

    let chunks = read_chunks(world_path);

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

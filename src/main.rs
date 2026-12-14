use std::{fs::read_dir, path::PathBuf, process::exit};

fn main() {
    let args = std::env::args().collect::<Vec<String>>();

    let mut world_path = PathBuf::from(match args.get(1) {
        Some(path) => path,
        None => {
            eprintln!("usage: {} path/to/world", args.first().unwrap_or(&"findshapemc".to_string()));
            exit(1);
        }
    });

    if !world_path.exists() || !world_path.is_dir() {
        eprintln!("{} does not exist or is not a directory", world_path.display());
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

    // let mut chunks = Vec::new();

    for region_file in regions_dir.flatten() {
        let path = region_file.path();
        if let Some(extension) = path.extension() && extension == "mca" {
            println!("reading {}", path.display());
        }
    }
}

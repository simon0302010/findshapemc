use eframe::egui;

use crate::{
    chunk::Chunk,
    regions::{read_chunks, read_regions_folder},
};

mod chunk;
mod regions;

struct FindShapeApp {
    world_path: String,
    chunks: Vec<Chunk>,
}

impl Default for FindShapeApp {
    fn default() -> Self {
        Self {
            world_path: String::new(),
            chunks: Vec::new(),
        }
    }
}

impl eframe::App for FindShapeApp {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("FindShapeMC");

            ui.text_edit_singleline(&mut self.world_path);

            if ui.button("Load Chunks").clicked() {
                let regions_dir = read_regions_folder(&self.world_path);
                self.chunks = read_chunks(regions_dir);
            }
        });
    }
}

fn main() {
    /*for chunk in chunks {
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
    }*/

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default(),
        ..Default::default()
    };

    eframe::run_native(
        "FindShapeMC",
        options,
        Box::new(|_cc| Ok(Box::<FindShapeApp>::default())),
    ).expect("failed to run app");
}

// https://minecraft.wiki/w/Chunk_format

use std::collections::HashMap;

use fastnbt::LongArray;
use serde::Deserialize;
#[cfg(feature = "debug")]
use serde::Serialize;

#[allow(unused)]
#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "debug", derive(Serialize))]
pub struct Chunk {
    #[serde(rename = "DataVersion")]
    pub data_version: i32,
    #[serde(rename = "xPos")]
    pub x: i32,
    #[serde(rename = "zPos")]
    pub z: i32,
    #[serde(rename = "yPos")]
    pub y: i32,
    //pub sections: Vec<ChunkSection>,
    #[serde(rename = "Heightmaps")]
    pub heightmaps: Heightmaps,
}

impl Chunk {
    #[allow(unused)]
    pub fn get_top_y(&self, x: usize, z: usize) -> Option<i32> {
        if let Some(hm) = &self.heightmaps.motion_blocking {
            let i = z * 16 + x;
            let v = (hm[i / 7] as u64 >> ((i % 7) * 9)) & 0x1FF;
            Some(v as i32 - 1 - 64)
        } else {
            None
        }
    }
}

#[allow(unused)]
#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "debug", derive(Serialize))]
pub struct ChunkSection {
    #[serde(rename = "Y")]
    pub y: i8,
    pub block_states: Option<BlockStates>,
}

#[allow(unused)]
#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "debug", derive(Serialize))]
pub struct BlockStates {
    pub palette: Vec<PaletteEntry>,
    pub data: Option<LongArray>,
}

#[allow(unused)]
#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "debug", derive(Serialize))]
#[serde(untagged)]
pub enum PaletteEntry {
    Simple(String),
    Full {
        #[serde(rename = "Name")]
        name: String,
        #[serde(rename = "Properties", default)]
        properties: HashMap<String, String>,
    },
    Unknown(fastnbt::Value),
}

#[derive(Deserialize, Debug)]
#[cfg_attr(feature = "debug", derive(Serialize))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct Heightmaps {
    pub motion_blocking: Option<LongArray>,
}

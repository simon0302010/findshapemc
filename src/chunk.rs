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
    data_version: i32,
    #[serde(rename = "xPos")]
    x: i32,
    #[serde(rename = "zPos")]
    z: i32,
    #[serde(rename = "yPos")]
    y: i32,
    sections: Vec<ChunkSection>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "debug", derive(Serialize))]
pub struct ChunkSection {
    #[serde(rename = "Y")]
    y: i8,
    block_states: Option<BlockStates>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "debug", derive(Serialize))]
pub struct BlockStates {
    palette: Vec<PaletteEntry>,
    data: Option<LongArray>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "debug", derive(Serialize))]
#[serde(untagged)]
enum PaletteEntry {
    Simple(String),
    Full {
        #[serde(rename = "Name")]
        name: String,
        #[serde(rename = "Properties", default)]
        properties: HashMap<String, String>,
    },
    Unknown(fastnbt::Value),
}

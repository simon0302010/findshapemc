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
    pub sections: Vec<ChunkSection>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "debug", derive(Serialize))]
pub struct ChunkSection {
    #[serde(rename = "Y")]
    pub y: i8,
    pub block_states: Option<BlockStates>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "debug", derive(Serialize))]
pub struct BlockStates {
    pub palette: Vec<PaletteEntry>,
    pub data: Option<LongArray>,
}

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

impl PaletteEntry {
    /// Namespaced block name, e.g. `minecraft:stone`.
    pub fn name(&self) -> Option<&str> {
        match self {
            PaletteEntry::Simple(name) | PaletteEntry::Full { name, .. } => Some(name),
            PaletteEntry::Unknown(_) => None,
        }
    }
}

impl BlockStates {
    pub fn contains_block(&self, name: &str) -> bool {
        self.palette.iter().any(|entry| entry.name() == Some(name))
    }
}

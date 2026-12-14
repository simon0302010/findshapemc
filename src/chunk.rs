use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Chunk {
    #[serde(rename = "DataVersion")]
    data_version: i32,
    x: i32,
    z: i32,
    y: i32,
}

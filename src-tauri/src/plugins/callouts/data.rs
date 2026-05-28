use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Callout {
    pub name: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapCallouts {
    pub map: String,
    pub callouts: Vec<Callout>,
}

pub fn callouts_for_map(map_name: &str, asset_dir: &std::path::Path) -> Option<MapCallouts> {
    let filename = format!("{}.json", map_name.to_lowercase());
    let path = asset_dir.join(&filename);
    let contents = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str(&contents).ok()
}

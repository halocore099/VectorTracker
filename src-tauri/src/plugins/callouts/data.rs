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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_none_for_unknown_map() {
        let result = callouts_for_map("NotAMap", &std::path::Path::new("/nonexistent"));
        assert!(result.is_none());
    }

    #[test]
    fn loads_ascent_callouts() {
        let maps_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent().unwrap()
            .join("static/maps");
        let result = callouts_for_map("Ascent", &maps_dir);
        assert!(result.is_some());
        let data = result.unwrap();
        assert_eq!(data.map, "Ascent");
        assert!(!data.callouts.is_empty());
    }

    #[test]
    fn callout_coordinates_are_normalized() {
        let maps_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent().unwrap()
            .join("static/maps");
        let data = callouts_for_map("Ascent", &maps_dir).unwrap();
        for callout in &data.callouts {
            assert!(callout.x >= 0.0 && callout.x <= 1.0,
                "x out of range for {}: {}", callout.name, callout.x);
            assert!(callout.y >= 0.0 && callout.y <= 1.0,
                "y out of range for {}: {}", callout.name, callout.y);
        }
    }
}

#[derive(Debug, Default)]
pub struct GhostTracker {
    pub streak_site: Option<String>,
    pub streak_count: u32,
    pub threshold: u32,
}

impl GhostTracker {
    pub fn new(threshold: u32) -> Self {
        Self { threshold, ..Default::default() }
    }

    pub fn record_round(&mut self, first_death_site: Option<&str>) -> Option<String> {
        // Implemented in Task 9
        let _ = first_death_site;
        None
    }
}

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
        match first_death_site {
            None => {
                self.streak_site = None;
                self.streak_count = 0;
                None
            }
            Some(site) => {
                if self.streak_site.as_deref() == Some(site) {
                    self.streak_count += 1;
                } else {
                    self.streak_site = Some(site.to_string());
                    self.streak_count = 1;
                }
                if self.streak_count >= self.threshold {
                    Some(site.to_string())
                } else {
                    None
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_nudge_below_threshold() {
        let mut tracker = GhostTracker::new(3);
        assert!(tracker.record_round(Some("A Main")).is_none());
        assert!(tracker.record_round(Some("A Main")).is_none());
    }

    #[test]
    fn nudge_fires_at_threshold() {
        let mut tracker = GhostTracker::new(3);
        tracker.record_round(Some("A Main"));
        tracker.record_round(Some("A Main"));
        let result = tracker.record_round(Some("A Main"));
        assert_eq!(result, Some("A Main".to_string()));
    }

    #[test]
    fn resets_on_different_site() {
        let mut tracker = GhostTracker::new(3);
        tracker.record_round(Some("A Main"));
        tracker.record_round(Some("A Main"));
        tracker.record_round(Some("B Main"));
        let result = tracker.record_round(Some("A Main"));
        assert!(result.is_none());
    }

    #[test]
    fn resets_when_not_first_death() {
        let mut tracker = GhostTracker::new(3);
        tracker.record_round(Some("A Main"));
        tracker.record_round(Some("A Main"));
        tracker.record_round(None);
        let result = tracker.record_round(Some("A Main"));
        assert!(result.is_none());
    }
}

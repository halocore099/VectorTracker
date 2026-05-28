// Plugin registry — implemented in Task 4
use std::collections::HashSet;
use crate::config::UserConfig;

pub struct PluginRegistry {
    enabled: HashSet<String>,
}

impl PluginRegistry {
    pub fn from_config(config: &UserConfig) -> Self {
        let mut enabled = HashSet::new();
        if config.plugins.economy_advisor { enabled.insert("economy_advisor".into()); }
        if config.plugins.map_callouts { enabled.insert("map_callouts".into()); }
        if config.plugins.ghost_round { enabled.insert("ghost_round".into()); }
        Self { enabled }
    }

    pub fn is_enabled(&self, plugin: &str) -> bool {
        self.enabled.contains(plugin)
    }
}

pub fn default_ghost_tracker() -> crate::plugins::ghost_round::tracker::GhostTracker {
    crate::plugins::ghost_round::tracker::GhostTracker::new(3)
}

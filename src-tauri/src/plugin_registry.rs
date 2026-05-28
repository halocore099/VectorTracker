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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_enabled_plugins_from_default_config() {
        let config = UserConfig::default();
        let registry = PluginRegistry::from_config(&config);
        assert!(registry.is_enabled("economy_advisor"));
        assert!(registry.is_enabled("map_callouts"));
        assert!(registry.is_enabled("ghost_round"));
    }

    #[test]
    fn respects_disabled_plugin() {
        let mut config = UserConfig::default();
        config.plugins.economy_advisor = false;
        let registry = PluginRegistry::from_config(&config);
        assert!(!registry.is_enabled("economy_advisor"));
        assert!(registry.is_enabled("map_callouts"));
    }

    #[test]
    fn unknown_plugin_is_not_enabled() {
        let config = UserConfig::default();
        let registry = PluginRegistry::from_config(&config);
        assert!(!registry.is_enabled("nonexistent_plugin"));
    }
}

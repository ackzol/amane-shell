use std::collections::HashMap;

use super::Region;

/// Stable identifiers for widgets and windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnchorId {
    Bar,
    About,
    Workspace,
    System,
    SystemPopup,
    Custom(u64),
}

/// Stores known widget and window regions.
#[derive(Debug, Default)]
pub struct AnchorRegistry {
    regions: HashMap<AnchorId, Region>,
}

impl AnchorRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or updates a region.
    pub fn register(&mut self, id: AnchorId, region: Region) {
        self.regions.insert(id, region);
    }

    /// Retrieves a previously registered region.
    pub fn get(&self, id: AnchorId) -> Option<Region> {
        self.regions.get(&id).copied()
    }

    pub fn contains(&self, id: AnchorId) -> bool {
        self.regions.contains_key(&id)
    }

    /// Removes a registered region.
    pub fn remove(&mut self, id: AnchorId) -> Option<Region> {
        self.regions.remove(&id)
    }

    /// Updates a region only if the ID is already registered.
    pub fn update(&mut self, id: AnchorId, region: Region) -> bool {
        if let Some(existing) = self.regions.get_mut(&id) {
            *existing = region;
            true
        } else {
            false
        }
    }

    /// Returns the number of registered regions.
    pub fn len(&self) -> usize {
        self.regions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    /// Clears all registered regions.
    pub fn clear(&mut self) {
        self.regions.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_region() -> Region {
        Region::new(10.0, 20.0, 100.0, 50.0)
    }

    #[test]
    fn register_and_get_region() {
        let mut registry = AnchorRegistry::new();
        let region = sample_region();

        registry.register(AnchorId::Bar, region);

        assert_eq!(registry.get(AnchorId::Bar), Some(region));
    }

    #[test]
    fn register_replaces_existing_region() {
        let mut registry = AnchorRegistry::new();

        registry.register(AnchorId::Bar, sample_region());

        let updated = Region::new(20.0, 30.0, 200.0, 60.0);
        registry.register(AnchorId::Bar, updated);

        assert_eq!(registry.get(AnchorId::Bar), Some(updated));
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn update_only_changes_registered_regions() {
        let mut registry = AnchorRegistry::new();
        let updated = Region::new(20.0, 30.0, 200.0, 60.0);

        assert!(!registry.update(AnchorId::Bar, updated));

        registry.register(AnchorId::Bar, sample_region());

        assert!(registry.update(AnchorId::Bar, updated));
        assert_eq!(registry.get(AnchorId::Bar), Some(updated));
    }

    #[test]
    fn remove_returns_registered_region() {
        let mut registry = AnchorRegistry::new();
        let region = sample_region();

        registry.register(AnchorId::Bar, region);

        assert_eq!(registry.remove(AnchorId::Bar), Some(region));
        assert!(!registry.contains(AnchorId::Bar));
    }

    #[test]
    fn clear_removes_all_regions() {
        let mut registry = AnchorRegistry::new();

        registry.register(AnchorId::Bar, sample_region());
        registry.register(AnchorId::System, sample_region());

        registry.clear();

        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
    }
}

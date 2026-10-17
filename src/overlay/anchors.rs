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

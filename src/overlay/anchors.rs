
use std::collections::HashMap;

use super::region::Region;

#[derive(Default)]
pub struct AnchorRegistry {
    anchors: HashMap<String, Region>,
}

impl AnchorRegistry {
    pub fn register(
        &mut self,
        id: impl Into<String>,
        bounds: Region,
    ) {
        self.anchors.insert(id.into(), bounds);
    }

    pub fn get(&self, id: &str) -> Option<Region> {
        self.anchors.get(id).copied()
    }

    pub fn remove(&mut self, id: &str) {
        self.anchors.remove(id);
    }
}

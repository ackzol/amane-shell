use super::{Placement, Region, RegionMargin};

/// Calculates a widget region relative to its parent.
pub fn widget_region(parent: Region, x: f32, y: f32, width: f32, height: f32) -> Region {
    Region::new(parent.x + x, parent.y + y, width, height)}


/// Finds a child region by index in a horizontal layout.
pub fn horizontal_child_region(
    parent: Region,
    sizes: &[(f32, f32)],
    gap: f32,
    index: usize,
    padding: RegionMargin,
) -> Option<Region> {
    let content = parent.inset(padding);
    let regions = content.horizontal_children(sizes, gap);

    regions.get(index).copied()
}

/// Finds a child region without additional padding.
pub fn horizontal_child(
    parent: Region,
    sizes: &[(f32, f32)],
    gap: f32,
    index: usize,
) -> Option<Region> {
    horizontal_child_region(parent, sizes, gap, index, RegionMargin::uniform(0.0))
}

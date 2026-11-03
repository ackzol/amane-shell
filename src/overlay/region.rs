/// ./amane/src/overlay/region.rs
/// Geometry helpers for positioning floating panels and child widgets.
/// Coordinates use monitor-local logical pixels, with (0, 0) at the
/// monitor's top-left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Region {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Region {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Returns the left edge.
    #[inline]
    pub fn left(self) -> f32 {
        self.x
    }

    /// Returns the top edge.
    #[inline]
    pub fn top(self) -> f32 {
        self.y
    }

    /// Returns the right edge.
    #[inline]
    pub fn right(self) -> f32 {
        self.x + self.width
    }

    /// Returns the bottom edge.
    #[inline]
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }

    pub fn center_x(self) -> f32 {
        self.x + self.width.max(0.0) / 2.0
    }

    pub fn center_y(self) -> f32 {
        self.y + self.height.max(0.0) / 2.0
    }

    /// Checks whether a point is inside the region.
    #[inline]
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.left() && x < self.right() && y >= self.top() && y < self.bottom()
    }

    pub fn is_valid(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width >= 0.0
            && self.height >= 0.0
    }

    /// Shrinks this region by its margins.
    pub fn inset(self, margin: RegionMargin) -> Self {
        if !self.is_valid() {
            return Self::new(0.0, 0.0, 0.0, 0.0);
        }

        let margin = margin.sanitized();

        let left = margin.left.min(self.width);
        let top = margin.top.min(self.height);

        Self::new(
            self.x + left,
            self.y + top,
            (self.width - margin.left - margin.right).max(0.0),
            (self.height - margin.top - margin.bottom).max(0.0),
        )
    }

    /// Expands this region outward by its margins.
    pub fn outset(self, margin: RegionMargin) -> Self {
        if !self.is_valid() {
            return Self::new(0.0, 0.0, 0.0, 0.0);
        }

        let margin = margin.sanitized();

        Self::new(
            self.x - margin.left,
            self.y - margin.top,
            self.width + margin.left + margin.right,
            self.height + margin.top + margin.bottom,
        )
    }

    /// Returns a region inside a parent after applying margins.
    pub fn within(self, parent: Region, margin: RegionMargin) -> Self {
        if !self.is_valid() || !parent.is_valid() {
            return Self::new(0.0, 0.0, 0.0, 0.0);
        }

        let available = parent.inset(margin);

        Self::new(
            available.x,
            available.y,
            self.width.min(available.width),
            self.height.min(available.height),
        )
    }

    /// Calculates horizontal child regions with a fixed gap.
    /// Each tuple contains (width, height). Children are vertically
    /// centered within this parent region.
    pub fn horizontal_children(self, children: &[(f32, f32)], gap: f32) -> Vec<Region> {
        let gap = sanitize_non_negative(gap);
        let parent_height = self.height.max(0.0);

        let mut x = self.x;
        let mut result = Vec::with_capacity(children.len());

        for &(child_width, child_height) in children {
            let width = sanitize_non_negative(child_width);
            let height = sanitize_non_negative(child_height).min(parent_height);

            let y = self.y + (parent_height - height) / 2.0;

            result.push(Self::new(x, y, width, height));

            x += width + gap;
        }

        result
    }
    pub fn vertical_children(self, children: &[(f32, f32)], gap: f32) -> Vec<Region> {
        let gap = sanitize_non_negative(gap);
        let parent_width = self.width.max(0.0);

        let mut y = self.y;
        let mut result = Vec::with_capacity(children.len());

        for &(child_width, child_height) in children {
            let width = sanitize_non_negative(child_width).min(parent_width);

            let height = sanitize_non_negative(child_height);

            let x = self.x + (parent_width - width) / 2.0;

            result.push(Self::new(x, y, width, height));

            y += height + gap;
        }

        result
    }
}

/// Margins or inner spacing around a region.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RegionMargin {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl RegionMargin {
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    pub const fn uniform(value: f32) -> Self {
        Self::new(value, value, value, value)
    }

    pub fn sanitized(self) -> Self {
        Self {
            top: sanitize_margin(self.top),
            right: sanitize_margin(self.right),
            bottom: sanitize_margin(self.bottom),
            left: sanitize_margin(self.left),
        }
    }
}

fn sanitize_margin(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

fn sanitize_non_negative(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Placement {
    pub const fn region(self) -> Region {
        Region::new(self.x, self.y, self.width, self.height)
    }

    /// Positions a floating panel relative to its anchor.
    ///
    /// Placement behavior:
    ///
    /// 1. Prefer positioning below the anchor.
    /// 2. Flip above when the panel does not fit below.
    /// 3. If neither side has enough room, use the side with more space
    ///    and reduce the panel height.
    /// 4. Keep the panel inside the screen boundaries.
    ///
    /// Margin semantics:
    /// - `top`: gap below the anchor.
    /// - `bottom`: gap above the anchor.
    /// - `left`: horizontal offset from the anchor and screen inset.
    /// - `right`: right screen inset.
    ///
    /// All regions must use the same coordinate system.
    pub fn position(
        anchor: Region,
        screen: Region,
        width: f32,
        height: f32,
        margin: RegionMargin,
    ) -> Self {
        if !anchor.is_valid() || !screen.is_valid() {
            return Self::empty_at(screen);
        }

        let margin = margin.sanitized();

        // Safe screen boundaries.
        let safe_left = (screen.left() + margin.left).min(screen.right());
        let safe_right = (screen.right() - margin.right).max(safe_left);

        let safe_top = (screen.top() + margin.top).min(screen.bottom());
        let safe_bottom = (screen.bottom() - margin.bottom).max(safe_top);

        // Available horizontal space.
        let available_width = (safe_right - safe_left).max(0.0);
        let width = sanitize_non_negative(width).min(available_width);

        // Available vertical space below and above the anchor.
        let below_y = anchor.bottom() + margin.top;
        let above_bottom = anchor.top() - margin.bottom;

        let below_room = (safe_bottom - below_y).max(0.0);
        let above_room = (above_bottom - safe_top).max(0.0);

        let requested_height = sanitize_non_negative(height);

        let fits_below = requested_height <= below_room;
        let fits_above = requested_height <= above_room;

        // Prefer below, then above, otherwise choose the side
        // with more available space.
        let place_below = if fits_below {
            true
        } else if fits_above {
            false
        } else {
            below_room >= above_room
        };

        let (y, available_height) = if place_below {
            (below_y, below_room)
        } else {
            (above_bottom, above_room)
        };

        let height = requested_height.min(available_height);

        // Calculate the actual top position.
        let y = if place_below { y } else { y - height };

        // Align horizontally with the anchor and clamp to screen.
        let aligned_x = anchor.left() + margin.left;
        let max_x = (safe_right - width).max(safe_left);

        let x = aligned_x.clamp(safe_left, max_x);

        // Final vertical safety clamp.
        let max_y = (safe_bottom - height).max(safe_top);
        let y = y.clamp(safe_top, max_y);

        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Returns an empty placement at a safe screen origin.
    fn empty_at(screen: Region) -> Self {
        let x = if screen.x.is_finite() { screen.x } else { 0.0 };

        let y = if screen.y.is_finite() { screen.y } else { 0.0 };

        Self {
            x,
            y,
            width: 0.0,
            height: 0.0,
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_edges_are_correct() {
        let region = Region::new(10.0, 20.0, 100.0, 50.0);

        assert_eq!(region.left(), 10.0);
        assert_eq!(region.top(), 20.0);
        assert_eq!(region.right(), 110.0);
        assert_eq!(region.bottom(), 70.0);
        assert_eq!(region.center_x(), 60.0);
        assert_eq!(region.center_y(), 45.0);
    }

    #[test]
    fn contains_uses_half_open_boundaries() {
        let region = Region::new(10.0, 20.0, 100.0, 50.0);

        assert!(region.contains(10.0, 20.0));
        assert!(region.contains(109.0, 69.0));
        assert!(!region.contains(110.0, 70.0));
        assert!(!region.contains(9.0, 20.0));
    }

    #[test]
    fn invalid_region_is_rejected() {
        let region = Region::new(0.0, 0.0, f32::NAN, 100.0);

        assert!(!region.is_valid());
        assert!(!region.contains(10.0, 10.0));
    }

    #[test]
    fn inset_reduces_region_size() {
        let region = Region::new(0.0, 0.0, 100.0, 100.0);

        let result = region.inset(RegionMargin::uniform(10.0));

        assert_eq!(result, Region::new(10.0, 10.0, 80.0, 80.0));
    }

    #[test]
    fn outset_increases_region_size() {
        let region = Region::new(10.0, 10.0, 80.0, 80.0);

        let result = region.outset(RegionMargin::uniform(10.0));

        assert_eq!(result, Region::new(0.0, 0.0, 100.0, 100.0));
    }

    #[test]
    fn inset_does_not_produce_negative_dimensions() {
        let region = Region::new(0.0, 0.0, 10.0, 10.0);

        let result = region.inset(RegionMargin::uniform(20.0));

        assert_eq!(result.width, 0.0);
        assert_eq!(result.height, 0.0);
    }

    #[test]
    fn horizontal_children_are_centered() {
        let parent = Region::new(0.0, 0.0, 300.0, 100.0);

        let children = parent.horizontal_children(&[(50.0, 20.0), (60.0, 40.0)], 10.0);

        assert_eq!(children[0], Region::new(0.0, 40.0, 50.0, 20.0));
        assert_eq!(children[1], Region::new(60.0, 30.0, 60.0, 40.0));
    }

    #[test]
    fn placement_prefers_below_anchor() {
        let anchor = Region::new(100.0, 100.0, 50.0, 30.0);
        let screen = Region::new(0.0, 0.0, 1920.0, 1080.0);

        let result = Placement::position(anchor, screen, 300.0, 200.0, RegionMargin::uniform(8.0));

        assert_eq!(result.x, 108.0);
        assert_eq!(result.y, 138.0);
        assert_eq!(result.width, 300.0);
        assert_eq!(result.height, 200.0);
    }

    #[test]
    fn placement_flips_above_anchor() {
        let anchor = Region::new(100.0, 900.0, 50.0, 30.0);
        let screen = Region::new(0.0, 0.0, 1920.0, 1080.0);

        let result = Placement::position(anchor, screen, 300.0, 200.0, RegionMargin::uniform(8.0));

        assert!(result.y + result.height <= anchor.top() - 8.0);
    }

    #[test]
    fn placement_shrinks_when_neither_side_fits() {
        let anchor = Region::new(100.0, 500.0, 50.0, 30.0);
        let screen = Region::new(0.0, 0.0, 1920.0, 600.0);

        let result = Placement::position(anchor, screen, 300.0, 500.0, RegionMargin::uniform(8.0));

        assert!(result.height < 500.0);
        assert!(result.height >= 0.0);
    }

    #[test]
    fn placement_clamps_horizontal_position() {
        let anchor = Region::new(1850.0, 100.0, 50.0, 30.0);
        let screen = Region::new(0.0, 0.0, 1920.0, 1080.0);

        let result = Placement::position(anchor, screen, 500.0, 200.0, RegionMargin::uniform(8.0));

        assert!(result.x >= screen.left());
        assert!(result.x + result.width <= screen.right());
    }

    #[test]
    fn placement_rejects_invalid_anchor() {
        let anchor = Region::new(0.0, 0.0, f32::NAN, 100.0);
        let screen = Region::new(0.0, 0.0, 1920.0, 1080.0);

        let result = Placement::position(anchor, screen, 300.0, 200.0, RegionMargin::default());

        assert_eq!(result.width, 0.0);
        assert_eq!(result.height, 0.0);
    }
}

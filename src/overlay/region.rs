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

    pub fn left(self) -> f32 {
        self.x
    }

    pub fn top(self) -> f32 {
        self.y
    }

    pub fn right(self) -> f32 {
        self.x + self.width.max(0.0)
    }

    pub fn bottom(self) -> f32 {
        self.y + (self.height.max(0.0) / 2.0)
    }

    pub fn center_x(self) -> f32 {
        self.x + self.width.max(0.0) / 2.0
    }

    pub fn center_y(self) -> f32 {
        self.y + self.height.max(0.0) / 2.0
    }

    pub fn contains(self, x: f32, y: f32) -> bool {
        self.is_valid()
            && x >= self.left()
            && x < self.right()
            && y >= self.top()
            && y < self.bottom()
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
        let left = margin.left.max(0.0);
        let right = margin.right.max(0.0);
        let top = margin.top.max(0.0);
        let bottom = margin.bottom.max(0.0);

        Self::new(
            self.x + left,
            self.y + top,
            (self.width - left - right).max(0.0),
            (self.height - top - bottom).max(0.0),
        )
    }

    /// Expands this region outward by its margins.
    pub fn outset(self, margin: RegionMargin) -> Self {
        let left = margin.left.max(0.0);
        let right = margin.right.max(0.0);
        let top = margin.top.max(0.0);
        let bottom = margin.bottom.max(0.0);

        Self::new(
            self.x - left,
            self.y - top,
            self.width + left + right,
            self.height + top + bottom,
        )
    }

    /// Returns a region inside a parent after applying margins.
    pub fn within(self, parent: Region, margin: RegionMargin) -> Self {
        let available = parent.inset(margin);

        Self::new(
            available.x,
            available.y,
            self.width.max(0.0).min(available.width),
            self.height.max(0.0).min(available.height),
        )
    }

    /// Calculates horizontal child regions with a fixed gap.
    ///
    /// Each tuple contains (width, height). Children are vertically
    /// centered within this parent region.
    pub fn horizontal_children(self, children: &[(f32, f32)], gap: f32) -> Vec<Region> {
        let gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };

        let mut x = self.x;
        let mut result = Vec::with_capacity(children.len());

        for &(child_width, child_height) in children {
            let width = if child_width.is_finite() {
                child_width.max(0.0)
            } else {
                0.0
            };

            let height = if child_height.is_finite() {
                child_height.max(0.0).min(self.height.max(0.0))
            } else {
                0.0
            };

            result.push(Self::new(
                x,
                self.y + (self.height.max(0.0) - height) / 2.0,
                width,
                height,
            ));

            x += width + gap;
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

    /// Places a floating panel underneath its anchor.
    /// `anchor` and `screen` must use the same coordinate system.
    pub fn position(
        anchor: Region,
        screen: Region,
        width: f32,
        height: f32,
        gap: f32,
    ) -> Placement {
        // Return a safe placement if the geometry is invalid.
        if !anchor.is_valid() || !screen.is_valid() {
            return Placement {
                x: screen.x,
                y: screen.y,
                width: 0.0,
                height: 0.0,
            };
        }
    
        let gap = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
    
        let screen_width = screen.width.max(0.0);
        let screen_height = screen.height.max(0.0);
    
        let width = if width.is_finite() {
            width.max(0.0).min(screen_width)
        } else {
            0.0
        };
    
        let height = if height.is_finite() {
            height.max(0.0).min(screen_height)
        } else {
            0.0
        };
    
        // Position the panel directly below the anchor.
        let below_y = anchor.bottom() - height + gap;
    
        // Alternative position above the anchor.
        let above_y = anchor.top() - height - gap;
    
        // Available vertical space.
        let room_below = (screen.bottom() - below_y).max(0.0);
        let room_above = (anchor.top() - screen.top() - gap).max(0.0);
    
        // Prefer below. Flip above only when needed and more space is available.
        let candidate_y = if below_y + height > screen.bottom() && room_above > room_below {
            above_y
        } else {
            below_y
        };
    
        // IMPORTANT FIX:
        // Align the panel's left edge with the anchor's left edge.
        let aligned_x = anchor.left();
    
        // Keep the panel inside the screen.
        let max_x = (screen.right() - width).max(screen.left());
        let max_y = (screen.bottom() - height).max(screen.top());
        let min_y = screen.top().max(10.0);
        let x = aligned_x.clamp(screen.left(), max_x);
        let y = candidate_y.clamp(min_y, max_y.max(min_y));
        Placement {
            x,
            y,
            width,
            height,
        }
    }

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_panel_left_edge_with_anchor() {
        let anchor = Region::new(202.0, 12.5, 35.0, 35.0);
        let screen = Region::new(0.0, 0.0, 1920.0, 1080.0);

        let result = Placement::position(anchor, screen, 370.0, 450.0, 8.0);

        assert_eq!(
            result,
            Placement {
                x: 202.0,
                y: 55.5,
                width: 370.0,
                height: 450.0,
            }
        );
    }

    #[test]
    fn flips_above_when_below_does_not_fit() {
        let anchor = Region::new(202.0, 900.0, 35.0, 35.0);
        let screen = Region::new(0.0, 0.0, 1920.0, 1080.0);

        let result = Placement::position(anchor, screen, 370.0, 450.0, 8.0);

        assert_eq!(result.x, 202.0);
        assert_eq!(result.y, 442.0);
    }

    #[test]
    fn clamps_panel_to_right_screen_edge() {
        let anchor = Region::new(1800.0, 100.0, 35.0, 35.0);
        let screen = Region::new(0.0, 0.0, 1920.0, 1080.0);

        let result = Placement::position(anchor, screen, 370.0, 450.0, 8.0);

        assert_eq!(result.x, 1550.0);
    }

    #[test]
    fn respects_nonzero_screen_origin() {
        let anchor = Region::new(1200.0, 200.0, 35.0, 35.0);
        let screen = Region::new(1000.0, 100.0, 800.0, 600.0);

        let result = Placement::position(anchor, screen, 370.0, 450.0, 8.0);

        assert_eq!(result.x, 1200.0);
        assert_eq!(result.y, 243.0);
    }
}

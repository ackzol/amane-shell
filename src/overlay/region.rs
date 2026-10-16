
#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Region {
    pub fn right(self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(self) -> f32 {
        self.y + self.height
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

pub fn place_popover(
    anchor: Region,
    screen: Region,
    width: f32,
    height: f32,
    gap: f32,
) -> Placement {
    // Center the popover under its anchor.
    let mut x = anchor.x + (anchor.width - width) / 2.0;
    let mut y = anchor.bottom() + gap;

    // Flip above the anchor if necessary.
    if y + height > screen.bottom() {
        y = anchor.y - height - gap;
    }

    // Keep the popover inside the screen.
    let max_x = (screen.right() - width).max(screen.x);
    let max_y = (screen.bottom() - height).max(screen.y);

    x = x.clamp(screen.x, max_x);
    y = y.clamp(screen.y, max_y);

    Placement {
        x,
        y,
        width,
        height,
    }
}

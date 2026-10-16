
pub mod anchors;
pub mod region;

use region::Region;

pub fn position_below(
    anchor: Region,
    screen_width: f32,
    screen_height: f32,
    popup_width: f32,
    popup_height: f32,
) -> Region {
    let gap = 8.0;

    let x = (anchor.x + (anchor.width - popup_width) / 2.0)
        .clamp(0.0, (screen_width - popup_width).max(0.0));

    let mut y = anchor.bottom() + gap;

    if y + popup_height > screen_height {
        y = anchor.y - popup_height - gap;
    }

    y = y.clamp(0.0, (screen_height - popup_height).max(0.0));

    Region {
        x,
        y,
        width: popup_width,
        height: popup_height,
    }
}

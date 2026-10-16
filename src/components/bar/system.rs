
use amane::{Center, Color, Rectangle, Text};

use crate::theme::colour::ThemeMode;

pub fn view() -> Rectangle {
    let theme = ThemeMode::new();

    Rectangle::new()
        .width(35.0)
        .height(35.0)
        .fill(theme.colours.surface.as_str())
        .radius(24.0)
        .padding(8.0)
        .align_child(Center, Center)
        .child(Text::new("i").color(Color::WHITE))
}

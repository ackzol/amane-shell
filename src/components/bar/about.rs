// src/components/bar/about.rs
use amane::{Center, Text, Rectangle,Color};
use crate::theme::colour::ThemeMode;

pub fn view() -> Rectangle {
    let theme = ThemeMode::new();
    Rectangle::new()
        .width(35.0)
        .height(35.0)
        .fill(theme.colours.background.as_str())
        .radius(48.0)
        .align_child(Center, Center)
        .child(Text::new("Logo").color(Color::WHITE))
}

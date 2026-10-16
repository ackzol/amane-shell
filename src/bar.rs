use crate::theme::colour::ThemeMode;
use crate::components::*;
use amane::{
    Align, Center, Full, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle, Row,
    Stack, Start, Vertical, Zone, children,
};

fn section(content: Row, align: impl Into<Align>) -> Rectangle {
    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .align_child(align, Center)
        .child(content)
}

pub fn reserved() -> f32 {
    50.0
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let theme = ThemeMode::new();

    let background = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .radius(8.0)
        .fill(theme.colours.background.as_str());

    let content = Row::new(children![
        section(bar::left::view(monitor), Start),
    ]);

    let bar_content = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .padding(Padding {
            top: 7.0,
            right: 16.0,
            bottom: 7.0,
            left: 16.0,
        })
        .child(content);

    LayerWindow::new()
        .width(Full)
        .height(50.0)
        .space(Zone::Reserve)
        .layer(Layer::Top)
        .anchor_vertical(Vertical::Top)
        .margin(Margin {
            top: 5,
            right: 15,
            bottom: 7,
            left: 15,
        })
        .child(Stack::new(children![
            background,
            bar_content,
        ]))
}

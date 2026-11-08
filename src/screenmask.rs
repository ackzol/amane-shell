use amane::{Full, Layer, LayerWindow, Mask, Monitor, Parent, Rectangle, Zone};

pub fn view(_monitor: &Monitor) -> LayerWindow {
    let hole = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .radius(12.0)
        .fill(Mask);

    LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Top)
        .space(Zone::Respect)
        .namespace("screen-mask")
        .click_through()
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill("#000000")
                .child(hole),
        )
}

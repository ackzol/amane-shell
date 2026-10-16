use amane::{
    Center, Color, Column, Full, Keyboard, Layer, LayerWindow, Margin, Monitor, Padding, Parent,
    Rectangle, Row, Shadow, Stack, Text, Vertical, Zone, children, Service
};

use crate::components::bar::system::QuickSettingsState;
use crate::theme::colour::ThemeMode;

const PANEL_WIDTH: f32 = 370.0;
const PANEL_HEIGHT: f32 = 450.0;

pub fn view(_monitor: &Monitor) -> LayerWindow {
    let theme = ThemeMode::new();
    let c = &theme.colours;
    let is_open = QuickSettingsState::read().open;

    let background = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .radius(24.0)
        .fill(c.background.as_str())
        .border(1.0, c.border.as_str())
        .shadow(Shadow::drop("#000000").blur(28.0).offset(0.0, 10.0).opacity(0.32));

    let header = Row::new(children![
        Rectangle::new()
            .width(42.0)
            .height(42.0)
            .radius(14.0)
            .fill(c.primary.as_str())
            .align_child(Center, Center)
            .child(Text::new("A").size(20.0).color(Color::WHITE)),
        Column::new(children![
            Text::new("Quick Settings").size(19.0).color(Color::WHITE),
            Text::new("Control centre").size(12.0).color(Color::WHITE),
        ])
        .gap(3.0),
        Rectangle::new()
            .width(30.0)
            .height(30.0)
            .radius(15.0)
            .fill(c.surface.as_str())
            .align_child(Center, Center)
            .child(Text::new("×").size(20.0).color(Color::WHITE))
            .on_click(|_| {
                QuickSettingsState::write().open = false;
            }),
    ])
    .gap(12.0);

    let network_card = setting_card("◉", "Wi-Fi", "Connected", c.primary.as_str(), true);
    let bluetooth_card = setting_card("ᛒ", "Bluetooth", "Ready to pair", c.surface.as_str(), false);
    let do_not_disturb = setting_card("☾", "Do not disturb", "Notifications paused", c.surface.as_str(), false);
    let night_light = setting_card("☼", "Night light", "Display comfort", c.surface.as_str(), false);

    let section_title = Text::new("QUICK CONTROLS")
        .size(11.0)
        .color(Color::WHITE);

    let controls = Column::new(children![
        Row::new(vec![Box::new(network_card), Box::new(bluetooth_card)]).gap(10.0),
        Row::new(vec![Box::new(do_not_disturb), Box::new(night_light)]).gap(10.0),
    ])
    .gap(10.0);

    let brightness = slider_row("☀", "Brightness", "80%", c.accent.as_str());
    let volume = slider_row("♫", "Output volume", "55%", c.secondary.as_str());

    let footer = Row::new(children![
        Text::new("AMANE DESKTOP").size(10.0).color(Color::WHITE),
        Text::new("Settings  ·  Power").size(11.0).color(Color::WHITE),
    ]);

    let content = Column::new(children![
        header,
        Rectangle::new().width(Parent).height(1.0).fill(c.border.as_str()),
        section_title,
        controls,
        Rectangle::new().width(Parent).height(1.0).fill(c.border.as_str()),
        brightness,
        volume,
        Rectangle::new().width(Parent).height(1.0).fill(c.border.as_str()),
        footer,
    ])
    .gap(16.0);

    let padded_content = Rectangle::new()
        .width(Parent)
        .height(Parent)
        .padding(Padding { top: 20.0, right: 20.0, bottom: 18.0, left: 20.0 })
        .child(content);

    LayerWindow::new()
        .width(PANEL_WIDTH)
        .height(PANEL_HEIGHT)
        .layer(Layer::Overlay)
        .anchor_vertical(Vertical::Top)
        .margin(Margin { top: 62, right: 18, bottom: 0, left: 0 })
        .space(Zone::Respect)
        .keyboard(Keyboard::OnDemand)
        .visible(is_open)
        .child(Stack::new(children![background, padded_content]))
}

fn setting_card(
    icon: &str,
    title: &str,
    subtitle: &str,
    accent: &str,
    selected: bool,
) -> Rectangle {
    let theme = ThemeMode::new();
    let fill = if selected { theme.colours.selected.as_str() } else { theme.colours.surface.as_str() };
    let icon = icon.to_owned();
    let title = title.to_owned();
    let subtitle = subtitle.to_owned();
    let accent = accent.to_owned();

    Rectangle::new()
        .width(Parent)
        .height(88.0)
        .radius(17.0)
        .fill(fill)
        .padding(12.0)
        .child(Column::new(children![
            Row::new(children![
                Rectangle::new()
                    .width(28.0)
                    .height(28.0)
                    .radius(10.0)
                    .fill(accent.as_str())
                    .align_child(Center, Center)
                    .child(Text::new(icon).size(15.0).color(Color::WHITE)),
                Text::new(if selected { "●" } else { "○" }).size(12.0).color(Color::WHITE),
            ]),
            Text::new(title).size(13.0).color(Color::WHITE),
            Text::new(subtitle).size(10.0).color(Color::WHITE),
        ])
        .gap(4.0))
}

fn slider_row(icon: &str, title: &str, value: &str, accent: &str) -> Row {
    Row::new(children![
        Rectangle::new()
            .width(30.0)
            .height(30.0)
            .radius(10.0)
            .fill(accent)
            .align_child(Center, Center)
            .child(Text::new(icon).size(15.0).color(Color::WHITE)),
        Column::new(children![
            Text::new(title).size(13.0).color(Color::WHITE),
            Rectangle::new()
                .width(Parent)
                .height(5.0)
                .radius(Full)
                .fill("#41414D")
                .child(Rectangle::new().width(205.0).height(5.0).radius(Full).fill(accent)),
        ])
        .gap(7.0),
        Text::new(value).size(11.0).color(Color::WHITE),
    ])
    .gap(10.0)
}

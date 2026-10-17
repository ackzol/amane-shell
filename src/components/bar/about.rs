// src/components/bar/about.rs

use super::left::*;

use crate::service::system;
use crate::theme::colour::ThemeMode;

use amane::{Center, Column, Color, LayerWindow,Padding, Monitor, Pointer, Rectangle, Service, Text};

use std::time::Duration;
use super::left::{LeftSection, LeftWidget, ABOUT_SIZE};

use crate::overlay::Region;
use crate::panels::Panel;



pub struct About {
    panel:bool,
}

impl Service for About {
    fn new() -> Self {
        Self { panel: false }
    }
    fn interval() -> Duration {
        Duration::from_secs(3600)
    }
}


impl About {
    pub fn new() -> Self {
        <Self as Service>::new()
    }

    pub fn toggle() {
        let mut state = Self::write();
        state.panel = !state.panel;
    }

    pub fn is_open() -> bool {
        Self::read().panel
    }
    
    pub fn view(&self) -> Rectangle {
        let theme = ThemeMode::new();
        Rectangle::new()
            .width(ABOUT_SIZE.0)
            .height(ABOUT_SIZE.1)
            .fill(theme.colours.background.as_str())
            .radius(48.0)
            .padding(Padding {
                top: 0.0,
                right: 6.0,
                bottom: 0.0,
                left: 0.0,
            })
            .align_child(Center, Center)
            .child(
                Text::new(format!("{}", system::System::new().distro_icon()))
                    .size(18.0)
                    .font("Symbols Nerd Font")
                    .color(Color::WHITE),
            )
            .on_click(move |_| {
                Self::toggle();
            })
    }

    fn region(&self) -> Region {
        LeftSection::new().position(
            crate::bar::Bar::new().region(),
            LeftWidget::System,
        )
    }

    pub fn panel(&self, monitor: &Monitor) -> LayerWindow {
        let Content: Column = Column::new(vec![Box::new(Text::new("Teaklkdhiug")),]);
        Panel::new(Some(370.0), Some(450.0))
            .visible(Self::is_open())
            .layer(self.region(),Content)
            .view(monitor)
    }
}

impl Default for About {
    fn default() -> Self {
        Self::new()
    }
}

use std::path::PathBuf;

use crate::components::bar::left::LeftSection;

use amane::{
    Align, Center, Color, Full, Layer, LayerWindow, Margin, Monitor, Padding, Parent, Rectangle,
    Row, Stack, Start, Vertical, Zone, children,
};

use amane_panels::overlay::{Region, RegionMargin};

use amane_service::config::{
    Config, ConfigService, ShaderSelection, ShaderThemeType, ShaderValue,
};

use amane_theme::{shader,ThemeVariant};

const HEIGHT: f32 = 50.0;
const RADIUS: f32 = 8.0;

const MARGIN: Margin = Margin {
    top: 5,
    right: 15,
    bottom: 7,
    left: 15,
};

const PADDING: RegionMargin = RegionMargin::new(7.0, 16.0, 7.0, 16.0);

pub const BAR_POSITION: Region = Region::new(15.0, 5.0, 1890.0, HEIGHT);

pub struct Bar;

impl Bar {
    #[inline]
    pub const fn new() -> Self {
        Self
    }

    #[inline]
    pub const fn reserved(&self) -> f32 {
        HEIGHT
    }

    #[inline]
    pub fn region(&self) -> Region {
        BAR_POSITION.inset(PADDING)
    }

    fn background() -> Rectangle {
        let config: Config = ConfigService::load();
        let shader_config = config.shader;

        let background = Rectangle::new().width(Parent).height(Parent).radius(RADIUS);
        if !shader_config.use_shader {
            return background.fill(Color::TRANSPARENT);
        }

        match shader_config.r#type {
            ShaderThemeType::ShaderPreset => {
                let (shader_source, values) = match shader_config.shader {
                    ShaderSelection::Glass => (shader::glass(), shader::GLASS_VALUES.to_vec()),

                    ShaderSelection::Blur => (shader::blur(), shader::GLASS_VALUES.to_vec()),

                    ShaderSelection::Wave => (shader::wave(), shader::GLASS_VALUES.to_vec()),

                    ShaderSelection::Custom => {
                        return Self::custom_background(
                            background,
                            shader_config.path,
                            shader_config.values,
                            shader_config.opacity,
                        );
                    }
                };

                let Some(shader_path) = shader_source.into_path() else {

                    return background.fill(Color::TRANSPARENT);
                };

                background
                    .fill(Color::TRANSPARENT)
                    .shader(shader_path)
                    .shader_values(values)
                    .opacity(shader_config.opacity)
            }

            // Keep your remaining match branches here.
            ShaderThemeType::Shader => Self::custom_background(
                background,
                shader_config.path,
                shader_config.values,
                shader_config.opacity,
            ),

            ShaderThemeType::WallPaper => background.fill(Color::TRANSPARENT),

            ShaderThemeType::Solid => background.fill(match shader_config.theme {
                ThemeVariant::Dark => Color::BLACK,
                ThemeVariant::Light => Color::WHITE,
            }),
        }
    }

    fn custom_background(
        background: Rectangle,
        path: Option<PathBuf>,
        values: Vec<ShaderValue>,
        opacity: f32,
    ) -> Rectangle {
        let Some(path) = path else {
            return background.fill(Color::TRANSPARENT);
        };

        let values = values.into_iter().map(ShaderValue::into_array).collect();

        background
            .fill(Color::TRANSPARENT)
            .shader(path)
            .shader_values(values)
            .opacity(opacity)
    }

    fn section(content: Row, horizontal: impl Into<Align>) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .align_child(horizontal, Center)
            .child(content)
    }

    fn content(content: Row) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .padding(Padding {
                top: PADDING.top,
                right: PADDING.right,
                bottom: PADDING.bottom,
                left: PADDING.left,
            })
            .child(content)
    }

    fn layout(monitor: &Monitor) -> Stack {
        let left = Self::section(LeftSection::new().view(monitor), Start);

        let sections = Row::new(children![left]);

        Stack::new(children![Self::background(), Self::content(sections),])
    }

    pub fn view(&self, monitor: &Monitor) -> LayerWindow {
        LayerWindow::new()
            .width(Full)
            .height(HEIGHT)
            .anchor_vertical(Vertical::Top)
            .margin(MARGIN)
            .layer(Layer::Top)
            .space(Zone::Reserve)
            .child(Self::layout(monitor))
    }
}

impl Default for Bar {
    fn default() -> Self {
        Self::new()
    }
}

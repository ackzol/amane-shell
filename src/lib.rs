pub mod app;
pub mod manage;

mod bar;
mod components;
mod core;
mod overlay;
mod panels;
mod screenmask;
mod settings;
mod theme;

pub use app::App;

pub mod config {
    pub use crate::core::config::{
        Config,
        EffectiveTheme,
    };

    pub use crate::core::service::ConfigService;
}
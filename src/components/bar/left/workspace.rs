use std::process::Command;

use amane::{
    Center, Color, Monitor, Parent, Rectangle, Row, Service, Text, Workspace as AmaneWorkspace,
    Workspaces,
};

use crate::theme::colour::ThemeMode;

use super::WORKSPACE_SIZE;

const BUTTON_SIZE: f32 = 30.0;
const BUTTON_RADIUS: f32 = 15.0;
const PANEL_RADIUS: f32 = 18.0;
const BUTTON_GAP: f32 = 6.0;

const PREVIOUS_LABEL: &str = "‹";
const NEXT_LABEL: &str = "›";

/// Workspace component.
pub struct Workspace;

impl Workspace {
    // --------------------------------------------------
    // Public API
    // --------------------------------------------------

    pub fn view(monitor: &Monitor) -> Rectangle {
        let theme = ThemeMode::new();

        let workspaces = Workspaces::read();

        let current = workspaces.list().into_iter().find(|workspace| {
            workspace.output() == Some(monitor.name.as_str()) && workspace.focused()
        });

        let Some(workspace) = current else {
            return Self::empty(&theme);
        };

        Self::build(&workspace, &theme)
    }

    // --------------------------------------------------
    // Workspace Container
    // --------------------------------------------------

    fn build(workspace: &AmaneWorkspace, theme: &ThemeMode) -> Rectangle {
        let id = workspace.id();

        Rectangle::new()
            .width(WORKSPACE_SIZE.0)
            .height(WORKSPACE_SIZE.1)
            .radius(PANEL_RADIUS)
            .fill(theme.colours.background.as_str())
            .align_child(Center, Center)
            .child(
                Row::new(vec![
                    Box::new(Self::navigation(
                        PREVIOUS_LABEL,
                        id.saturating_sub(1),
                        theme.colours.surface.as_str(),
                    )),
                    Box::new(Self::active(workspace, theme)),
                    Box::new(Self::navigation(
                        NEXT_LABEL,
                        id.saturating_add(1),
                        theme.colours.surface.as_str(),
                    )),
                ])
                .gap(BUTTON_GAP),
            )
    }

    // --------------------------------------------------
    // Empty Workspace
    // --------------------------------------------------

    fn empty(theme: &ThemeMode) -> Rectangle {
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .fill(theme.colours.background.as_str())
    }

    // --------------------------------------------------
    // Active Workspace
    // --------------------------------------------------

    fn active(workspace: &AmaneWorkspace, theme: &ThemeMode) -> Rectangle {
        let id = workspace.id();
        let index = workspace.index();

        let surface = theme.colours.surface.as_str().to_owned();

        Rectangle::new()
            .width(BUTTON_SIZE)
            .height(BUTTON_SIZE)
            .radius(BUTTON_RADIUS)
            .padding(8.0)
            .align_child(Center, Center)
            .on_click(move |_| {
                Self::focus(id);
            })
            .child(Text::new(index.to_string()).color(Color::WHITE))
    }

    // --------------------------------------------------
    // Navigation Button
    // --------------------------------------------------

    fn navigation(label: &str, target_id: i64, fill: &str) -> Rectangle {
        let label = label.to_owned();
        let fill = fill.to_owned();

        Rectangle::new()
            .width(BUTTON_SIZE)
            .height(BUTTON_SIZE)
            .radius(BUTTON_RADIUS)
            .padding(8.0)
            .align_child(Center, Center)
            .on_click(move |_| {
                Self::focus(target_id);
            })
            .child(Text::new(label).color(Color::WHITE))
    }

    // --------------------------------------------------
    // Workspace Dispatcher
    // --------------------------------------------------

    fn focus(id: i64) {
        if id < 1 {
            return;
        }

        let dispatcher = format!("hl.dsp.focus({{ workspace = {id} }})");

        if let Err(error) = Command::new("hyprctl")
            .args(["dispatch", dispatcher.as_str()])
            .spawn()
        {
            eprintln!("[Amane::Workspace] Failed to focus workspace {id}: {error}");
        }
    }
}

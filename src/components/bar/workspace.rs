
use amane::{
    Center, Color, Monitor, Parent, Rectangle, Row, Text, Workspace, Workspaces, Service
};

use crate::theme::colour::ThemeMode;

pub fn view(monitor: &Monitor) -> Rectangle {
    let workspaces = Workspaces::read();
    let theme = ThemeMode::new();

    let current = workspaces
        .list()
        .into_iter()
        .find(|workspace| {
            workspace.output() == Some(monitor.name.as_str())
                && workspace.focused()
        });

    let Some(workspace) = current else {
        return Rectangle::new()
            .width(Parent)
            .height(Parent)
            .fill(theme.colours.background.as_str());
    };

    let id = workspace.id();

    Rectangle::new()
        .width(120.0)
        .height(38.0)
        .radius(18.0)
        .align_child(Center, Center)
        .fill(theme.colours.background.as_str())
        .child(
            Row::new(vec![
                Box::new(navigation_button(
                    "‹",
                    id - 1,
                    theme.colours.surface.as_str(),
                )),
                Box::new(button(&workspace)),
                Box::new(navigation_button(
                    "›",
                    id + 1,
                    theme.colours.surface.as_str(),
                )),
            ])
            .gap(6.0),
        )
}

fn focus_workspace(id: i64) {
    if id < 1 {
        return;
    }

    let dispatcher = format!("hl.dsp.focus({{ workspace = {id} }})");

    if let Err(error) = std::process::Command::new("hyprctl")
        .args(["dispatch", dispatcher.as_str()])
        .spawn()
    {
        eprintln!("Failed to focus workspace {id}: {error}");
    }
}

fn button(workspace: &Workspace) -> Rectangle {
    let theme = ThemeMode::new();
    let id = workspace.id();
    let index = workspace.index();

    Rectangle::new()
        .width(30.0)
        .height(30.0)
        .fill(theme.colours.surface.as_str())
        .radius(48.0)
        .padding(8.0)
        .align_child(Center, Center)
        .on_click(move |_| {
            if id < 1 {
                return;
            }
        
            let dispatcher = format!("hl.dsp.focus({{ workspace = 1 }})");
        
            if let Err(error) = std::process::Command::new("hyprctl")
                .args(["dispatch", dispatcher.as_str()])
                .spawn()
            {
                eprintln!("Failed to focus workspace {id}: {error}");
            }
        })
        .child(Text::new(index.to_string()).color(Color::WHITE))
}

fn navigation_button(
    label: &str,
    target_id: i64,
    fill: &str,
) -> Rectangle {
    let label = label.to_owned();
    let fill = fill.to_owned();

    Rectangle::new()
        .width(30.0)
        .height(30.0)
        .fill(fill.as_str())
        .radius(24.0)
        .padding(8.0)
        .align_child(Center, Center)
        .on_click(move |_| focus_workspace(target_id))
        .child(Text::new(label).color(Color::WHITE))
}

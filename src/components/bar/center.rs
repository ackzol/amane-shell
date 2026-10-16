use amane::{
    Button, Center, Color, End, Gradient, Monitor, Parent, Rectangle, Row, Service, Text, Widget,
    Workspace, Workspaces,
};

use crate::theme::colour::ThemeMode;

pub fn view(monitor: &Monitor) -> Row {
    let workspaces = Workspaces::read();

    let mut buttons: Vec<Box<dyn Widget>> = Vec::new();

    for workspace in workspaces.list() {
        // only this monitor's workspaces
        if workspace.output() != Some(monitor.name.as_str()) {
            continue;
        }

        buttons.push(Box::new(button(workspace)));
    }

    Row::new(buttons).gap(8.0)
}

fn button(workspace: &Workspace) -> Rectangle {
    let fill = if workspace.focused() { "" } else { "#323232a6" };

    let id: i64 = workspace.id();
    let theme = ThemeMode::new();

    Rectangle::new()
        .width(35.0)
        .height(35.0)
        .fill(if workspace.focused() {
            theme.colours.surface.as_str()
        } else {
            "#323232a6"
        })
        .radius(12.0)
        .padding(12.0)
        .align_child(Center, Center)
        .on_click(move |_| {
            std::process::Command::new("hyprctl")
                .args([
                    "dispatch",
                    &format!("hl.dsp.focus({{ workspace = {} }})", &id),
                ])
                .spawn()
                .expect("Failed To execute process");
        })
        .child(Text::new(workspace.index().to_string()).color(Color::WHITE))
}

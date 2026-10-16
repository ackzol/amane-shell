// src/components/bar/left.rs
use amane::{Monitor, Row};

use super::{about, system, workspace};

pub fn view(monitor: &Monitor) -> Row {
    Row::new(vec![
        Box::new(about::view()),
        Box::new(workspace::view(monitor)),
        Box::new(system::view()),
    ])
    .gap(8.0)
}

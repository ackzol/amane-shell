// crates/amane-wallx/src/animation/transition.rs

use std::time::Duration;

/// Coordinate can be expressed as a pixel value or a screen percentage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Coord {
    Pixel(f64),
    Percent(f64),
}

/// Transition origin or reference position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: Coord,
    pub y: Coord,
}

impl Position {
    pub const fn new(x: Coord, y: Coord) -> Self {
        Self { x, y }
    }

    pub const fn center() -> Self {
        Self::new(Coord::Percent(0.5), Coord::Percent(0.5))
    }
}

/// Available transition effects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionType {
    None,
    Simple,
    Fade,
    Wipe,
    Outer,
    Grow,
    Wave,
}

/// User-facing transition selection.
///
/// `Right`, `Top`, `Left`, and `Bottom` are directional wipe shortcuts.
/// `Center` is a centered grow transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionKind {
    None,
    Simple,
    Fade,
    Wipe,
    Outer,
    Grow,
    Wave,
    Right,
    Top,
    Left,
    Bottom,
    Center,
    Any,
    Random,
}

/// Position supplied by the configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConfigCoord {
    Percent(f64),
    Pixel(f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfigPosition {
    pub x: ConfigCoord,
    pub y: ConfigCoord,
}

/// Input configuration used to construct a transition.
#[derive(Debug, Clone)]
pub struct TransitionConfig {
    pub duration: Duration,
    pub step: u32,
    pub fps: u32,
    pub bezier: [f64; 4],
    pub angle: f64,
    pub position: ConfigPosition,
    pub transition_type: TransitionKind,
    pub wave: (f32, f32),
    pub invert_y: bool,
}

/// Fully resolved transition configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct Transition {
    pub duration: Duration,
    pub step: u32,
    pub fps: u32,
    pub bezier: [f64; 4],
    pub angle: f64,
    pub position: Position,
    pub transition_type: TransitionType,
    pub wave: (f32, f32),
    pub invert_y: bool,
}

impl Default for ConfigPosition {
    fn default() -> Self {
        Self {
            x: ConfigCoord::Percent(0.5),
            y: ConfigCoord::Percent(0.5),
        }
    }
}

fn resolve_coord(coord: ConfigCoord, axis: &str) -> Coord {
    match coord {
        ConfigCoord::Percent(value) => {
            if !(0.0..=1.0).contains(&value) {
                eprintln!("Warning: {axis} percentage is outside [0, 1]: {value}");
            }

            Coord::Percent(value)
        }
        ConfigCoord::Pixel(value) => Coord::Pixel(value),
    }
}

/// Converts the user configuration into a resolved transition.
pub fn make_transition(config: &TransitionConfig) -> Transition {
    let mut angle = config.angle;
    let mut wave = config.wave;

    let mut position = Position::new(
        resolve_coord(config.position.x, "x"),
        resolve_coord(config.position.y, "y"),
    );

    let transition_type = match config.transition_type {
        TransitionKind::None => TransitionType::None,

        TransitionKind::Simple => TransitionType::Simple,

        TransitionKind::Fade => TransitionType::Fade,

        TransitionKind::Wipe => {
            wave = (0.0, 0.0);
            TransitionType::Wipe
        }

        TransitionKind::Outer => TransitionType::Outer,

        TransitionKind::Grow => TransitionType::Grow,

        TransitionKind::Wave => TransitionType::Wave,

        // Directional wipe shortcuts.
        TransitionKind::Right => {
            angle = 0.0;
            TransitionType::Wipe
        }

        TransitionKind::Top => {
            angle = 90.0;
            TransitionType::Wipe
        }

        TransitionKind::Left => {
            angle = 180.0;
            TransitionType::Wipe
        }

        TransitionKind::Bottom => {
            angle = 270.0;
            TransitionType::Wipe
        }

        // Grow from the center of the screen.
        TransitionKind::Center => {
            position = Position::center();
            TransitionType::Grow
        }

        // Randomly choose Grow or Outer.
        TransitionKind::Any => {
            position = Position::new(
                Coord::Percent(fastrand::f64()),
                Coord::Percent(fastrand::f64()),
            );

            if fastrand::bool() {
                TransitionType::Grow
            } else {
                TransitionType::Outer
            }
        }

        // Randomly choose a transition and its parameters.
        TransitionKind::Random => {
            position = Position::new(
                Coord::Percent(fastrand::f64()),
                Coord::Percent(fastrand::f64()),
            );

            angle = fastrand::f64() * 360.0;

            wave = (fastrand::f32() * 100.0, fastrand::f32() * 100.0);

            match fastrand::u8(0..4) {
                0 => TransitionType::Fade,
                1 => TransitionType::Wave,
                2 => TransitionType::Outer,
                3 => TransitionType::Grow,
                _ => unreachable!(),
            }
        }
    };

    let transition = Transition {
        duration: config.duration,
        step: config.step,
        fps: config.fps,
        bezier: config.bezier,
        angle,
        position,
        transition_type,
        wave,
        invert_y: config.invert_y,
    };

    log::debug!("WallX transition: {transition:#?}");

    transition
}

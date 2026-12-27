pub mod engine;
pub mod processing;
pub mod transition;

pub use engine::{FrameProgress, TransitionEngine};

pub use transition::{
    ConfigCoord, ConfigPosition, Coord, Position, Transition, TransitionConfig, TransitionKind,
    TransitionType, make_transition,
};

#[cfg(test)]
mod tests;

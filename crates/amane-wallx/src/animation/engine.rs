// crates/amane-wallx/src/animation/engine.rs

use std::time::{Duration, Instant};

use super::transition::{Transition, TransitionType};

/// Information produced for one transition frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameProgress {
    /// Raw progress from 0.0 to 1.0.
    pub progress: f64,

    /// Progress after applying the Bezier easing curve.
    pub eased_progress: f64,

    /// Whether this is the final frame.
    pub finished: bool,
}

/// Internal state of a running transition.
#[derive(Debug)]
struct ActiveTransition {
    started_at: Instant,
    last_frame_at: Instant,
    transition: Transition,
}

/// WallX transition engine.
///
/// Responsible for:
/// - Starting and cancelling transitions.
/// - Tracking elapsed time.
/// - Applying FPS limits.
/// - Calculating eased progress.
///
/// It does not decode images or present frames.
#[derive(Debug, Default)]
pub struct TransitionEngine {
    active: Option<ActiveTransition>,
}

impl TransitionEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start a new transition.
    ///
    /// Starting another transition replaces the currently active one.
    pub fn start(&mut self, transition: Transition) {
        let now = Instant::now();

        if transition.transition_type == TransitionType::None {
            self.active = None;
            return;
        }

        self.active = Some(ActiveTransition {
            started_at: now,
            last_frame_at: now,
            transition,
        });
    }

    /// Cancel the current transition.
    pub fn cancel(&mut self) {
        self.active = None;
    }

    /// Check whether a transition is currently active.
    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// Get the active transition configuration.
    pub fn transition(&self) -> Option<&Transition> {
        self.active.as_ref().map(|active| &active.transition)
    }

    /// Get the configured frame interval.
    pub fn frame_interval(&self) -> Option<Duration> {
        self.active.as_ref().map(|active| {
            let fps = active.transition.fps.max(1);

            Duration::from_secs_f64(1.0 / fps as f64)
        })
    }

    /// Calculate the next frame's progress.
    ///
    /// Returns `None` when:
    /// - No transition is active.
    /// - The next frame is not due yet.
    ///
    /// The final frame is always emitted.
    pub fn tick(&mut self) -> Option<FrameProgress> {
        let active = self.active.as_mut()?;

        let now = Instant::now();
        let elapsed = now.duration_since(active.started_at);

        let duration = active.transition.duration;

        let progress = if duration.is_zero() {
            1.0
        } else {
            (elapsed.as_secs_f64() / duration.as_secs_f64()).clamp(0.0, 1.0)
        };

        let finished = progress >= 1.0;

        let frame_interval = Duration::from_secs_f64(1.0 / active.transition.fps.max(1) as f64);

        // Don't render faster than the configured FPS.
        // Always allow the final frame through.
        if !finished && now.duration_since(active.last_frame_at) < frame_interval {
            return None;
        }

        active.last_frame_at = now;

        let eased_progress = cubic_bezier(progress, active.transition.bezier);

        Some(FrameProgress {
            progress,
            eased_progress,
            finished,
        })
    }
}

/// Evaluate a cubic Bezier easing curve.
///
/// The four values represent:
/// [x1, y1, x2, y2]
///
/// Input and output are normalized between 0.0 and 1.0.
fn cubic_bezier(progress: f64, bezier: [f64; 4]) -> f64 {
    let [x1, y1, x2, y2] = bezier;

    let x1 = x1.clamp(0.0, 1.0);
    let x2 = x2.clamp(0.0, 1.0);

    let target_x = progress.clamp(0.0, 1.0);

    // Find the curve parameter that produces the requested X.
    let mut low = 0.0;
    let mut high = 1.0;
    let mut t = target_x;

    for _ in 0..16 {
        let x = bezier_value(t, x1, x2);

        if (x - target_x).abs() < 0.00001 {
            break;
        }

        if x < target_x {
            low = t;
        } else {
            high = t;
        }

        t = (low + high) * 0.5;
    }

    bezier_value(t, y1, y2).clamp(0.0, 1.0)
}

/// Calculate one axis of a cubic Bezier curve.
fn bezier_value(t: f64, p1: f64, p2: f64) -> f64 {
    let inverse = 1.0 - t;

    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
}

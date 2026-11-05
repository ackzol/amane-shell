use std::time::{Duration, Instant};

use amane::{Animation, Blend, Easing, Service};

use super::animations::AnimationPreset;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationFrame {
    pub opacity: f32,

    pub translate_x: f32,
    pub translate_y: f32,

    pub rotate_x: f32,
    pub rotate_y: f32,
    pub rotate_z: f32,

    pub scale_x: f32,
    pub scale_y: f32,

    pub skew_x: f32,
    pub skew_y: f32,
}

impl AnimationFrame {
    pub const IDENTITY: Self = Self {
        opacity: 1.0,

        translate_x: 0.0,
        translate_y: 0.0,

        rotate_x: 0.0,
        rotate_y: 0.0,
        rotate_z: 0.0,

        scale_x: 1.0,
        scale_y: 1.0,

        skew_x: 0.0,
        skew_y: 0.0,
    };

    pub fn interpolate(from: Self, to: Self, amount: f32) -> Self {
        <Self as Blend>::blend(from, to, amount)
    }
}

impl Default for AnimationFrame {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Blend for AnimationFrame {
    fn blend(from: Self, to: Self, amount: f32) -> Self {
        let t = amount.clamp(0.0, 1.0);
        let lerp = |a: f32, b: f32| a + (b - a) * t;

        Self {
            opacity: lerp(from.opacity, to.opacity),

            translate_x: lerp(from.translate_x, to.translate_x),
            translate_y: lerp(from.translate_y, to.translate_y),

            rotate_x: lerp(from.rotate_x, to.rotate_x),
            rotate_y: lerp(from.rotate_y, to.rotate_y),
            rotate_z: lerp(from.rotate_z, to.rotate_z),

            scale_x: lerp(from.scale_x, to.scale_x),
            scale_y: lerp(from.scale_y, to.scale_y),

            skew_x: lerp(from.skew_x, to.skew_x),
            skew_y: lerp(from.skew_y, to.skew_y),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationDirection {
    In,
    Out,
}

pub struct PanelAnimation {
    pub preset: AnimationPreset,
    pub direction: AnimationDirection,

    animation: Animation<AnimationFrame>,

    to: AnimationFrame,

    started_at: Instant,
    duration: Duration,
}

impl PanelAnimation {
    pub fn new(preset: AnimationPreset, direction: AnimationDirection) -> Self {
        let spec = preset.spec();

        Self::with_spec(preset, direction, spec)
    }

    fn with_spec(
        preset: AnimationPreset,
        direction: AnimationDirection,
        spec: super::animations::AnimationSpec,
    ) -> Self {
        let (from, to) = match direction {
            AnimationDirection::In => (spec.hidden, spec.visible),
            AnimationDirection::Out => (spec.visible, spec.hidden),
        };

        let easing = match direction {
            AnimationDirection::In => spec.easing_in,
            AnimationDirection::Out => spec.easing_out,
        };

        let mut animation = Animation::new(from).duration(spec.duration).easing(easing);

        animation.to(to);

        Self {
            preset,
            direction,
            animation,
            to,
            started_at: Instant::now(),
            duration: spec.duration,
        }
    }

    pub fn with_duration(
        preset: AnimationPreset,
        direction: AnimationDirection,
        duration: Duration,
    ) -> Self {
        let mut spec = preset.spec();
        spec.duration = duration;

        Self::with_spec(preset, direction, spec)
    }

    /// Returns the current interpolated animation frame.
    pub fn sample(&self) -> AnimationFrame {
        self.animation.value()
    }

    /// Returns whether the animation has completed.
    pub fn is_finished(&self) -> bool {
        self.progress() >= 1.0
    }

    /// Reverses the animation from its current interpolated frame.
    ///
    /// The remaining duration is proportional to the unfinished
    /// portion of the current animation.
    pub fn reverse(&mut self) {
        let current = self.sample();

        let progress = self.progress();

        if progress >= 1.0 {
            return;
        }

        let spec = self.preset.spec();

        let (target, direction, easing) = match self.direction {
            AnimationDirection::In => (spec.hidden, AnimationDirection::Out, spec.easing_out),
            AnimationDirection::Out => (spec.visible, AnimationDirection::In, spec.easing_in),
        };

        let remaining = self.duration.mul_f32(1.0 - progress);

        let mut animation = Animation::new(current).duration(remaining).easing(easing);

        animation.to(target);

        self.animation = animation;
        self.to = target;
        self.direction = direction;
        self.started_at = Instant::now();
        self.duration = remaining;
    }

    pub fn progress(&self) -> f32 {
        self.progress_at(Instant::now())
    }

    pub fn progress_at(&self, now: Instant) -> f32 {
        if self.duration.is_zero() {
            return 1.0;
        }

        (now.saturating_duration_since(self.started_at).as_secs_f32() / self.duration.as_secs_f32())
            .clamp(0.0, 1.0)
    }

    pub fn frame(&self) -> AnimationFrame {
        self.sample()
    }

    pub fn is_exiting(&self) -> bool {
        self.direction == AnimationDirection::Out
    }

    pub fn target(&self) -> AnimationFrame {
        self.to
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PanelAnimationConfig {
    pub preset: AnimationPreset,
    pub duration: Duration,
}

impl PanelAnimationConfig {
    pub const fn new(preset: AnimationPreset, duration: Duration) -> Self {
        Self { preset, duration }
    }
}

impl Default for PanelAnimationConfig {
    fn default() -> Self {
        Self {
            preset: AnimationPreset::NoAnimation,
            duration: Duration::from_millis(650),
        }
    }
}

impl super::Panels {
    pub(super) fn start_motion(
        panels: &mut Self,
        id: usize,
        direction: AnimationDirection,
        config: PanelAnimationConfig,
    ) {
        panels.motions.insert(
            id,
            PanelAnimation::with_duration(config.preset, direction, config.duration),
        );
    }

    pub fn motion_frame(id: usize) -> Option<AnimationFrame> {
        let panels = Self::read();

        panels.motions.get(&id).map(PanelAnimation::sample)
    }

    pub fn motion_finished(id: usize) -> bool {
        let panels = Self::read();

        panels
            .motions
            .get(&id)
            .is_some_and(PanelAnimation::is_finished)
    }

    pub(super) fn configure_animation(panels: &mut Self, id: usize, config: PanelAnimationConfig) {
        panels.animation_configs.insert(id, config);
    }

    pub(super) fn animation_config(panels: &Self, id: usize) -> PanelAnimationConfig {
        panels
            .animation_configs
            .get(&id)
            .copied()
            .unwrap_or_default()
    }

    pub(super) fn start_configured_motion(
        panels: &mut Self,
        id: usize,
        direction: AnimationDirection,
    ) {
        let config = Self::animation_config(panels, id);

        Self::start_motion(panels, id, direction, config);
    }
}

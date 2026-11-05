use std::time::Duration;

use amane::Easing;

use super::animation::AnimationFrame;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationPreset {
    NoAnimation,

    TiltInTR,
    TiltInTL,
    TiltInBR,
    TiltInBL,

    FadeIn,
    FadeInTop,
    FadeInBottom,
    FadeInLeft,
    FadeInRight,

    SlideInTop,
    SlideInBottom,
    SlideInLeft,
    SlideInRight,

    ScaleInCenter,
    ScaleInTop,
    ScaleInBottom,

    FlipInX,
    FlipInY,

    SwingInRight,
    BounceIn,
    RollIn,
    SwirlIn,
}

#[derive(Debug, Clone, Copy)]
pub struct AnimationSpec {
    pub hidden: AnimationFrame,
    pub visible: AnimationFrame,
    pub duration: Duration,
    pub easing_in: Easing,
    pub easing_out: Easing,
}

impl AnimationFrame {
    const fn new(
        opacity: f32,
        translate_x: f32,
        translate_y: f32,
        rotate_x: f32,
        rotate_y: f32,
        rotate_z: f32,
        scale_x: f32,
        scale_y: f32,
        skew_x: f32,
        skew_y: f32,
    ) -> Self {
        Self {
            opacity,
            translate_x,
            translate_y,
            rotate_x,
            rotate_y,
            rotate_z,
            scale_x,
            scale_y,
            skew_x,
            skew_y,
        }
    }

    const fn identity() -> Self {
        Self::new(1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0)
    }
}

impl AnimationPreset {
    pub fn spec(self) -> AnimationSpec {
        use AnimationPreset::*;

        let duration = Duration::from_millis(450);

        let (hidden, visible, easing_in, easing_out) = match self {
            TiltInTR => (
                AnimationFrame::new(0.0, 250.0, -250.0, 20.0, -35.0, 0.0, 1.0, 1.0, -12.0, -15.0),
                AnimationFrame::identity(),
                Easing::InOut,
                Easing::InOut,
            ),

            TiltInTL => (
                AnimationFrame::new(0.0, -250.0, -250.0, 20.0, 35.0, 0.0, 1.0, 1.0, 12.0, -15.0),
                AnimationFrame::identity(),
                Easing::InOut,
                Easing::InOut,
            ),

            TiltInBR => (
                AnimationFrame::new(
                    0.0, 250.0, 250.0, -20.0, 35.0, 12.0, 0.75, 0.75, -12.0, 15.0,
                ),
                AnimationFrame::identity(),
                Easing::InOut,
                Easing::InOut,
            ),

            TiltInBL => (
                AnimationFrame::new(0.0, -250.0, 250.0, -20.0, 35.0, 0.0, 1.0, 1.0, 12.0, 15.0),
                AnimationFrame::identity(),
                Easing::InOut,
                Easing::InOut,
            ),

            FadeIn => (
                AnimationFrame::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            FadeInTop => (
                AnimationFrame::new(0.0, 0.0, -35.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            FadeInBottom => (
                AnimationFrame::new(0.0, 0.0, 35.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            FadeInLeft => (
                AnimationFrame::new(0.0, -35.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            FadeInRight => (
                AnimationFrame::new(0.0, 35.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            SlideInTop => (
                AnimationFrame::new(1.0, 0.0, -300.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            SlideInBottom => (
                AnimationFrame::new(1.0, 0.0, 300.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            SlideInLeft => (
                AnimationFrame::new(1.0, -300.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            SlideInRight => (
                AnimationFrame::new(1.0, 300.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            ScaleInCenter => (
                AnimationFrame::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.75, 0.75, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            ScaleInTop => (
                AnimationFrame::new(0.0, 0.0, -25.0, 0.0, 0.0, 0.0, 0.85, 0.85, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            ScaleInBottom => (
                AnimationFrame::new(0.0, 0.0, 25.0, 0.0, 0.0, 0.0, 0.85, 0.85, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            FlipInX => (
                AnimationFrame::new(0.0, 0.0, 0.0, -90.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::InOut,
                Easing::InOut,
            ),

            FlipInY => (
                AnimationFrame::new(0.0, 0.0, 0.0, 0.0, -90.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::InOut,
                Easing::InOut,
            ),

            SwingInRight => (
                AnimationFrame::new(0.0, 80.0, 0.0, 0.0, -30.0, 0.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::InOut,
                Easing::InOut,
            ),

            BounceIn => (
                AnimationFrame::new(0.0, 0.0, 80.0, 0.0, 0.0, 0.0, 0.65, 0.65, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::Out,
                Easing::Out,
            ),

            RollIn => (
                AnimationFrame::new(0.0, -250.0, 0.0, 0.0, 0.0, -120.0, 1.0, 1.0, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::InOut,
                Easing::InOut,
            ),

            SwirlIn => (
                AnimationFrame::new(0.0, 0.0, 0.0, 0.0, 0.0, -180.0, 0.5, 0.5, 0.0, 0.0),
                AnimationFrame::identity(),
                Easing::InOut,
                Easing::InOut,
            ),

            NoAnimation => {
                let identity = AnimationFrame::identity();

                (identity, identity, Easing::Linear, Easing::Linear)
            }
        };

        AnimationSpec {
            hidden,
            visible,
            duration,
            easing_in,
            easing_out,
        }
    }
}

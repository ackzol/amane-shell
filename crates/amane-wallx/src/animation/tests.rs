use std::{thread, time::Duration};

use image::{DynamicImage, Rgba, RgbaImage};

use super::{
    ConfigCoord, ConfigPosition, TransitionConfig, TransitionEngine,
    TransitionKind, TransitionType, make_transition,
    processing::{Filter, ImageProcessor},
};

/// Test loading a wallpaper from disk and preparing it for display.
#[test]
fn test_load_and_process_wallpaper() {
    let path = std::env::temp_dir().join(format!(
        "amane-wallx-test-{}.png",
        std::process::id()
    ));

    let source = RgbaImage::from_pixel(
        1920,
        1080,
        Rgba([30, 30, 30, 255]),
    );

    source.save(&path).expect("Failed to create test wallpaper");

    let image = ImageProcessor::load(&path)
        .expect("Failed to load wallpaper");

    let processed = ImageProcessor::process(
        &image,
        1920,
        1080,
        Filter::cover(),
    );

    assert_eq!(processed.width(), 1920);
    assert_eq!(processed.height(), 1080);

    std::fs::remove_file(path).ok();
}

/// Test creating a wallpaper transition.
#[test]
fn test_create_wallpaper_transition() {
    let config = TransitionConfig {
        duration: Duration::from_millis(100),
        step: 1,
        fps: 60,
        bezier: [0.25, 0.1, 0.25, 1.0],
        angle: 0.0,
        position: ConfigPosition {
            x: ConfigCoord::Percent(0.5),
            y: ConfigCoord::Percent(0.5),
        },
        transition_type: TransitionKind::Fade,
        wave: (0.0, 0.0),
        invert_y: false,
    };

    let transition = make_transition(&config);

    assert_eq!(transition.transition_type, TransitionType::Fade);
    assert_eq!(transition.duration, Duration::from_millis(100));
}

/// Test the transition engine reaching its final frame.
#[test]
fn test_wallpaper_transition_engine() {
    let config = TransitionConfig {
        duration: Duration::from_millis(10),
        step: 1,
        fps: 60,
        bezier: [0.0, 0.0, 1.0, 1.0],
        angle: 0.0,
        position: ConfigPosition::default(),
        transition_type: TransitionKind::Fade,
        wave: (0.0, 0.0),
        invert_y: false,
    };

    let transition = make_transition(&config);

    let mut engine = TransitionEngine::new();

    engine.start(transition);

    assert!(engine.is_active());

    thread::sleep(Duration::from_millis(20));

    let frame = engine.tick().expect("Expected final transition frame");

    assert!(frame.finished);
    assert!((frame.progress - 1.0).abs() < f64::EPSILON);

    engine.cancel();

    assert!(!engine.is_active());
}

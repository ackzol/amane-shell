
use amane::{
    Center, Color, Column, Image, LayerWindow, Monitor, Parent, Pointer, Rectangle, Row,
    ScrollArea, Service, Text, Widget, children,
};

use amane_panels::{
    Panels,
    animation::{AnimationFrame, PanelAnimationConfig},
    overlay::{Region, RegionMargin},
};

use super::service::WallX;
use amane_service::config::{Config, ConfigService, PanelTheme, WallpaperLayout};

use super::Wallpaper;
use super::browser::{WALLPAPERS_PER_PAGE, WallpaperBrowser};

// ============================================================
// Constants
// ============================================================

const WALLPAPER_PANEL_ID: usize = 2;

// Window: 7:5
const WALLPAPER_PANEL_SIZE: (f32, f32) = (840.0, 600.0);

const WALLPAPER_PANEL_NAMESPACE: &str = "amane-wallpaper-launcher";

const PANEL_PADDING: f32 = 18.0;
const PANEL_GAP: f32 = 12.0;

// Grid
const GRID_COLUMNS: usize = 5;

const CARD_WIDTH: f32 = 140.0;
const CARD_HEIGHT: f32 = 100.0;

const CARD_IMAGE_HEIGHT: f32 = 79.0;
const CARD_GAP: f32 = 12.0;

// Horizontal
const HORIZONTAL_CARD_WIDTH: f32 = 280.0;
const HORIZONTAL_CARD_HEIGHT: f32 = 200.0;

// Collage
const COLLAGE_LARGE_WIDTH: f32 = 280.0;
const COLLAGE_SMALL_WIDTH: f32 = 140.0;
const COLLAGE_CARD_HEIGHT: f32 = 100.0;

// Appearance
const CARD_RADIUS: f32 = 5.0;
const CARD_BACKGROUND: &str = "#20232C";
const IMAGE_PLACEHOLDER: &str = "#28242B";

// ============================================================
// WallX Window
// ============================================================

impl WallX {
    // --------------------------------------------------------
    // Animation
    // --------------------------------------------------------

    pub fn animation_frame() -> AnimationFrame {
        Panels::motion_frame(WALLPAPER_PANEL_ID).unwrap_or_default()
    }

    // --------------------------------------------------------
    // Panel Position
    // --------------------------------------------------------

    fn region(monitor: &Monitor) -> Region {
        let panel_width = WALLPAPER_PANEL_SIZE.0;

        let x = ((monitor.width as f32 - panel_width) / 2.0).max(0.0);

        Region::new(x, 65.0, 0.0, 0.0)
    }

    // --------------------------------------------------------
    // Window
    // --------------------------------------------------------

    pub fn window(monitor: &Monitor) -> LayerWindow {
        Self::panel_window(monitor)
            .unwrap_or_else(|| Panels::hidden(WALLPAPER_PANEL_NAMESPACE))
    }

    pub fn panel_window(monitor: &Monitor) -> Option<LayerWindow> {
        if !Self::is_shown(monitor) {
            return None;
        }

        let config: Config = ConfigService::load();

        Panels::set_animation(
            WALLPAPER_PANEL_ID,
            PanelAnimationConfig::new(
                config.animation_preset(),
                config.animation_duration(),
            ),
        );

        let frame = Self::animation_frame();

        let mut panel = Rectangle::new()
            .width(Parent)
            .height(Parent)
            .padding(PANEL_PADDING)
            .radius(config.appearance.round)
            .opacity(frame.opacity)
            .rotate(frame.rotate_z)
            .scale((frame.scale_x + frame.scale_y) * 0.5)
            .translate(frame.translate_x, frame.translate_y);

        match config.resolve_panel_theme() {
            PanelTheme::Shader { path, values } => {
                panel = panel.shader(&path).shader_values(values);
            }

            PanelTheme::Solid { colour } => {
                panel = panel.fill(colour.as_str());
            }
        }

        panel = panel.child(Self::content(&config));

        Some(
            Panels::window(
                Self::region(monitor),
                WALLPAPER_PANEL_SIZE,
                WALLPAPER_PANEL_NAMESPACE,
                monitor,
                RegionMargin::default(),
                frame,
            )
            .child(panel),
        )
    }

    // ========================================================
    // Content
    // ========================================================

    fn content(config: &Config) -> Column {
        let page = WallpaperBrowser::read().page;

        let total = Self::total();
        let pages = WallpaperBrowser::page_count(total);

        let wallpapers = Self::page_wallpapers();

        let layout = config.wallpaper.layout;

        let first_item = if wallpapers.is_empty() {
            0
        } else {
            page * WALLPAPERS_PER_PAGE + 1
        };

        let last_item = page * WALLPAPERS_PER_PAGE + wallpapers.len();

        // ----------------------------------------------------
        // Header
        // ----------------------------------------------------

        let heading = Text::new("Wallpaper Library")
            .size(19.0)
            .color(Color::WHITE);

        let subtitle = Text::new(format!(
            "{} layout  •  {}–{} of {} wallpapers",
            Self::layout_name(layout),
            first_item,
            last_item.min(total),
            total,
        ))
        .size(11.0)
        .color("#A8ADBA".into());

        let header = Column::new(children![
            heading,
            subtitle,
        ])
        .gap(4.0);

        // ----------------------------------------------------
        // Gallery
        // ----------------------------------------------------

        let gallery_content = if wallpapers.is_empty() {
            Self::empty_state()
        } else {
            Self::gallery(&wallpapers, layout)
        };

        let gallery = ScrollArea::new(
            "wallx-gallery",
            gallery_content,
        )
        .width(Parent)
        .height(Parent);

        // ----------------------------------------------------
        // Pagination
        // ----------------------------------------------------

        let pagination = Self::pagination(page, pages);

        Column::new(children![
            header,
            gallery,
            pagination,
        ])
        .width(Parent)
        .height(Parent)
        .gap(PANEL_GAP)
    }

    // ========================================================
    // Page Data
    // ========================================================

    fn page_wallpapers() -> Vec<Wallpaper> {
        Self::wallpapers()
    }

    // ========================================================
    // Empty State
    // ========================================================

    fn empty_state() -> Column {
        let title = Text::new("No wallpapers found")
            .size(16.0)
            .color(Color::WHITE);

        let description = Text::new(
            "Add images to your configured wallpaper directory.",
        )
        .size(11.0)
        .color("#9299A8".into());

        Column::new(children![
            title,
            description,
        ])
        .width(Parent)
        .height(Parent)
        .align(Center)
        .gap(8.0)
    }

    // ========================================================
    // Layout Dispatcher
    // ========================================================

    fn gallery(
        wallpapers: &[Wallpaper],
        layout: WallpaperLayout,
    ) -> Column {
        match layout {
            WallpaperLayout::Grid => Self::grid(wallpapers),
            WallpaperLayout::Horizontal => Self::horizontal(wallpapers),
            WallpaperLayout::Vertical => Self::vertical(wallpapers),
            WallpaperLayout::Collage => Self::collage(wallpapers),
            WallpaperLayout::SideAngle => Self::side_angle(wallpapers),
        }
    }

    // ========================================================
    // Grid Layout
    // ========================================================

    fn grid(wallpapers: &[Wallpaper]) -> Column {
        let mut rows: Vec<Box<dyn Widget>> = Vec::new();

        for chunk in wallpapers.chunks(GRID_COLUMNS) {
            let mut cards: Vec<Box<dyn Widget>> = Vec::new();

            for wallpaper in chunk {
                cards.push(Self::card(
                    wallpaper,
                    CARD_WIDTH,
                    CARD_HEIGHT,
                    0.0,
                    false,
                ));
            }

            rows.push(Box::new(
                Row::new(cards)
                    .gap(CARD_GAP)
                    .align(Center),
            ));
        }

        Column::new(rows)
            .width(Parent)
            .gap(CARD_GAP)
    }

    // ========================================================
    // Horizontal Layout
    // ========================================================

    fn horizontal(wallpapers: &[Wallpaper]) -> Column {
        let mut rows: Vec<Box<dyn Widget>> = Vec::new();

        for chunk in wallpapers.chunks(2) {
            let mut cards: Vec<Box<dyn Widget>> = Vec::new();

            for wallpaper in chunk {
                cards.push(Self::card(
                    wallpaper,
                    HORIZONTAL_CARD_WIDTH,
                    HORIZONTAL_CARD_HEIGHT,
                    0.0,
                    true,
                ));
            }

            rows.push(Box::new(
                Row::new(cards)
                    .gap(CARD_GAP)
                    .align(Center),
            ));
        }

        Column::new(rows)
            .width(Parent)
            .gap(CARD_GAP)
    }

    // ========================================================
    // Vertical Layout
    // ========================================================

    fn vertical(wallpapers: &[Wallpaper]) -> Column {
        let mut cards: Vec<Box<dyn Widget>> = Vec::new();

        for wallpaper in wallpapers {
            cards.push(Self::card(
                wallpaper,
                HORIZONTAL_CARD_WIDTH,
                HORIZONTAL_CARD_HEIGHT,
                0.0,
                true,
            ));
        }

        Column::new(cards)
            .width(Parent)
            .gap(CARD_GAP)
    }

    // ========================================================
    // Collage Layout
    // ========================================================

    fn collage(wallpapers: &[Wallpaper]) -> Column {
        let mut rows: Vec<Box<dyn Widget>> = Vec::new();

        for (row_index, chunk) in wallpapers.chunks(3).enumerate() {
            let mut cards: Vec<Box<dyn Widget>> = Vec::new();

            for (position, wallpaper) in chunk.iter().enumerate() {
                let large = position == 0 && row_index % 2 == 0;

                let width = if large {
                    COLLAGE_LARGE_WIDTH
                } else {
                    COLLAGE_SMALL_WIDTH
                };

                cards.push(Self::card(
                    wallpaper,
                    width,
                    COLLAGE_CARD_HEIGHT,
                    0.0,
                    false,
                ));
            }

            rows.push(Box::new(
                Row::new(cards)
                    .gap(CARD_GAP)
                    .align(Center),
            ));
        }

        Column::new(rows)
            .width(Parent)
            .gap(CARD_GAP)
    }

    // ========================================================
    // Side Angle Layout
    // ========================================================

    fn side_angle(wallpapers: &[Wallpaper]) -> Column {
        let mut rows: Vec<Box<dyn Widget>> = Vec::new();

        for (row_index, chunk) in wallpapers.chunks(GRID_COLUMNS).enumerate() {
            let mut cards: Vec<Box<dyn Widget>> = Vec::new();

            for (column_index, wallpaper) in chunk.iter().enumerate() {
                let index = row_index * GRID_COLUMNS + column_index;

                let angle = if index % 2 == 0 {
                    -2.0
                } else {
                    2.0
                };

                cards.push(Self::card(
                    wallpaper,
                    CARD_WIDTH,
                    CARD_HEIGHT,
                    angle,
                    false,
                ));
            }

            rows.push(Box::new(
                Row::new(cards)
                    .gap(CARD_GAP)
                    .align(Center),
            ));
        }

        Column::new(rows)
            .width(Parent)
            .gap(16.0)
    }

    // ========================================================
    // Wallpaper Card
    // ========================================================

    fn card(
        wallpaper: &Wallpaper,
        width: f32,
        height: f32,
        angle: f32,
        horizontal: bool,
    ) -> Box<dyn Widget> {
        // ----------------------------------------------------
        // Image Dimensions
        // ----------------------------------------------------

        let image_height = if horizontal {
            height * 0.56
        } else {
            height * 0.79
        };

        // ----------------------------------------------------
        // Thumbnail
        // ----------------------------------------------------

        let thumbnail = Rectangle::new()
            .width(width)
            .height(image_height)
            .radius(CARD_RADIUS)
            .clip();

        let mut thumbnail = if wallpaper.is_video {
            thumbnail.fill(IMAGE_PLACEHOLDER)
        } else if let Some(path) = Self::thumbnail_path(wallpaper) {
            // Asynchronous image loading.
            // A placeholder is displayed until decoding finishes.

            if Image::loaded(&path) {
                thumbnail.fill(
                    Image::cover(&path).thumbnail(
                        width.max(1.0) as u32,
                        image_height.max(1.0) as u32,
                    ),
                )
            } else {
                thumbnail.fill(IMAGE_PLACEHOLDER)
            }
        } else {
            thumbnail.fill(IMAGE_PLACEHOLDER)
        };

        if angle != 0.0 {
            thumbnail = thumbnail.rotate(angle);
        }

        // ----------------------------------------------------
        // Wallpaper Name
        // ----------------------------------------------------

        let name = Text::new(wallpaper.name.clone())
            .size(12.0)
            .color(Color::WHITE)
            .elide();

        // ----------------------------------------------------
        // Horizontal Card
        // ----------------------------------------------------

        if horizontal {
            Box::new(
                Rectangle::new()
                    .width(width)
                    .height(height)
                    .radius(CARD_RADIUS)
                    .fill(CARD_BACKGROUND)
                    .padding(8.0)
                    .child(
                        Row::new(children![
                            thumbnail,

                            Rectangle::new()
                                .width(Parent)
                                .height(Parent)
                                .align_child(Center, Center)
                                .child(name),
                        ])
                        .gap(10.0),
                    ),
            )
        } else {
            // ------------------------------------------------
            // Standard Card
            // ------------------------------------------------

            Box::new(
                Column::new(children![
                    thumbnail,
                    name,
                ])
                .width(width)
                .gap(5.0),
            )
        }
    }

    // ========================================================
    // Pagination
    // ========================================================

    fn pagination(page: usize, pages: usize) -> Row {
        let previous = Rectangle::new()
            .width(90.0)
            .height(32.0)
            .radius(8.0)
            .fill("#292D38")
            .align_child(Center, Center)
            .cursor(Pointer)
            .on_click(|_| {
                WallpaperBrowser::previous();
            })
            .child(
                Text::new("Previous")
                    .size(11.0)
                    .color(Color::WHITE),
            );

        let next = Rectangle::new()
            .width(90.0)
            .height(32.0)
            .radius(8.0)
            .fill("#292D38")
            .align_child(Center, Center)
            .cursor(Pointer)
            .on_click(|_| {
                WallpaperBrowser::next();
            })
            .child(
                Text::new("Next")
                    .size(11.0)
                    .color(Color::WHITE),
            );

        let indicator = Text::new(if pages == 0 {
            "Page 0 / 0".to_owned()
        } else {
            format!("Page {} / {}", page + 1, pages)
        })
        .size(11.0)
        .color("#B7BDCA".into());

        Row::new(children![
            previous,
            indicator,
            next,
        ])
        .width(Parent)
        .gap(14.0)
        .align(Center)
    }

    // ========================================================
    // Layout Name
    // ========================================================

    fn layout_name(layout: WallpaperLayout) -> &'static str {
        match layout {
            WallpaperLayout::Grid => "Grid",
            WallpaperLayout::Horizontal => "Horizontal",
            WallpaperLayout::Vertical => "Vertical",
            WallpaperLayout::Collage => "Collage",
            WallpaperLayout::SideAngle => "Side Angle",
        }
    }
}

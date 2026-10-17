use amane::{
    Column, Horizontal, Keyboard, Layer, LayerWindow, Margin, Monitor, Parent, Rectangle, Vertical,
    Widget, Zone,Text
};

use crate::overlay::{Placement, Region};
use crate::theme::colour::ThemeMode;

const PANEL_RADIUS: f32 = 24.0;
const PANEL_GAP: f32 = 8.0;

pub struct Panel {
    width: f32,
    height: f32,
    visible: bool,
    anchor: Option<Region>,
    layers: Vec<Box<dyn Widget>>,
}

impl Panel {
    pub fn new(width: Option<f32>, height: Option<f32>) -> Self {
        Self {
            width: width.unwrap_or(100.0),
            height: height.unwrap_or(100.0),
            visible: true,
            anchor: None,
            layers: Vec::new(),
        }
    }

    pub const fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn layer<W: Widget + 'static>(mut self, anchor: Region, widget: W) -> Self {
        self.anchor = Some(anchor);
        self.layers.push(Box::new(widget));
        self
    }

    pub fn position(&self, anchor: Region, monitor: &Monitor) -> Region {
        Placement::position(
            anchor,
            Region::new(0.0, 0.0, monitor.width as f32, monitor.height as f32),
            self.width,
            self.height,
            PANEL_GAP,
        )
        .region()
    }

    fn background(theme: &ThemeMode, content: Column) -> Rectangle {
        
        println!("Background");
        Rectangle::new()
            .width(500.0)
            .height(500.0)
            .radius(PANEL_RADIUS)
            .fill(theme.colours.background.as_str())
            .border(1.0, theme.colours.border.as_str())
            .child(content)
            
    }

    pub fn view(self, monitor: &Monitor) -> LayerWindow {
        if !self.visible || self.anchor.is_none() {
            println!("Visible {}, Anchor {:?} ",self.visible,self.anchor);
            return LayerWindow::new()
                .width(1.0)
                .height(1.0)
                .layer(Layer::Overlay)
                .visible(false)
                .child(Rectangle::new().width(1.0).height(1.0));
        }
    
        let position = self.position(self.anchor.unwrap(), monitor);
        println!("Position {:?} Visible {}",position,self.visible);
        let theme = ThemeMode::new();
    
        let content = Column::new(self.layers);
    
        LayerWindow::new()
            .width(position.width)
            .height(position.height)
            .layer(Layer::Overlay)
            .anchor_horizontal(Horizontal::Left)
            .anchor_vertical(Vertical::Top)
            .margin(Margin {
                top: position.y.round() as i32,
                right: 0,
                bottom: 0,
                left: position.x.round() as i32,
            })
            .space(Zone::Respect)
            .visible(self.visible)
            .child(Self::background(&theme, content))
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            width: 100.0,
            height: 100.0,
            visible: true,
            anchor: None,
            layers: Vec::new(),
        }
    }
}
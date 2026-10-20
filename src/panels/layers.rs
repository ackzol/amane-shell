use amane::{Rectangle, Widget};
use std::collections::HashMap;

pub struct Layout {
    pub layout: HashMap<String, Rectangle>,
    pub layers: Vec<Box<dyn Widget>>,
}

impl Layout {
    pub fn new() -> Self {
        Self {
            layout: HashMap::new(),
            layers: Vec::new(),
        }
    }

    pub fn add(
        mut self,
        name: impl Into<String>,
        rectangle: Rectangle,
    ) -> Self {
        self.layout.insert(name.into(), rectangle);
        self
    }

    pub fn add_layer<W: Widget + 'static>(
        mut self,
        widget: W,
    ) -> Self {
        self.layers.push(Box::new(widget));
        self
    }

    pub fn add_named_layer<W: Widget + 'static>(
        mut self,
        name: impl Into<String>,
        rectangle: Rectangle,
        widget: W,
    ) -> Self {
        self.layout.insert(name.into(), rectangle);
        self.layers.push(Box::new(widget));
        self
    }
}

impl Default for Layout {
    fn default() -> Self {
        Self::new()
    }
}
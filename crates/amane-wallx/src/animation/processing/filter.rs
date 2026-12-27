#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    Cover,
    Contain,
    Fill,
    Center,
    Tile,
    ScaleDown,
}

#[derive(Debug, Clone, Copy)]
pub struct Filter {
    pub mode: FilterMode,
}

impl Filter {
    pub const fn new(mode: FilterMode) -> Self {
        Self { mode }
    }

    pub const fn cover() -> Self {
        Self::new(FilterMode::Cover)
    }

    pub const fn contain() -> Self {
        Self::new(FilterMode::Contain)
    }

    pub const fn fill() -> Self {
        Self::new(FilterMode::Fill)
    }

    pub const fn center() -> Self {
        Self::new(FilterMode::Center)
    }
}

impl Default for Filter {
    fn default() -> Self {
        Self::cover()
    }
}

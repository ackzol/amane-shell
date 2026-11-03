use amane::{Animation, Monitor, Service};

use crate::theme::{ColourScheme, ThemeMode};

use super::Panels;

impl Panels {
    pub(super) fn fresh_fade() -> Animation {
        Animation::new(0.0).duration(super::state::PANEL_FADE_DURATION)
    }

    pub(super) fn sync_fades(panels: &mut Self, previous: &std::collections::HashMap<usize, bool>) {
        for (&id, &is_open) in &panels.open {
            let was_open = previous.get(&id).copied().unwrap_or(false);

            if was_open == is_open {
                continue;
            }

            let mut animation = Self::fresh_fade();

            if is_open {
                animation.to(1.0);
            }

            panels.fades.insert(id, animation);
        }
    }

    pub fn look(id: usize, monitor: &Monitor) -> Option<ColourScheme> {
        let fade = {
            let panels = Self::read();

            if !Self::is_visible_on(&panels, id, monitor) {
                return None;
            }

            panels.fades.get(&id).map(Animation::value).unwrap_or(1.0)
        };

        Some(ThemeMode::new().colours.faded(fade))
    }
}

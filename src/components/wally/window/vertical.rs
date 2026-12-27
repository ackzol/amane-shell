
use super::*;

const HORIZONTAL_CARD_WIDTH: f32 = 280.0;
const HORIZONTAL_CARD_HEIGHT: f32 = 200.0;

const CARD_GAP: f32 = 12.0;

pub(super) fn build(wallpapers: &[Wallpaper]) -> Column {
    let mut cards: Vec<Box<dyn Widget>> = Vec::new();

    for wallpaper in wallpapers {
        cards.push(WallX::card(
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

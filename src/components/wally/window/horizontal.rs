
use super::*;

const HORIZONTAL_CARD_WIDTH: f32 = 280.0;
const HORIZONTAL_CARD_HEIGHT: f32 = 200.0;

const CARD_GAP: f32 = 12.0;

pub(super) fn build(wallpapers: &[Wallpaper]) -> Column {
    let mut rows: Vec<Box<dyn Widget>> = Vec::new();

    for chunk in wallpapers.chunks(2) {
        let mut cards: Vec<Box<dyn Widget>> = Vec::new();

        for wallpaper in chunk {
            cards.push(WallX::card(
                wallpaper,
                HORIZONTAL_CARD_WIDTH,
                HORIZONTAL_CARD_HEIGHT,
                0.0,
                true,
            ));
        }

        rows.push(Box::new(
            Row::new(cards).gap(CARD_GAP).align(Center),
        ));
    }

    Column::new(rows)
        .width(Parent)
        .gap(CARD_GAP)
}

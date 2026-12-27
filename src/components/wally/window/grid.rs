
use super::*;

const GRID_COLUMNS: usize = 5;

const CARD_WIDTH: f32 = 140.0;
const CARD_HEIGHT: f32 = 100.0;

const CARD_GAP: f32 = 12.0;

pub(super) fn build(wallpapers: &[Wallpaper]) -> Column {
    let mut rows: Vec<Box<dyn Widget>> = Vec::new();

    for chunk in wallpapers.chunks(GRID_COLUMNS) {
        let mut cards: Vec<Box<dyn Widget>> = Vec::new();

        for wallpaper in chunk {
            cards.push(WallX::card(
                wallpaper,
                CARD_WIDTH,
                CARD_HEIGHT,
                0.0,
                false,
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


use super::*;

const GRID_COLUMNS: usize = 5;

const CARD_WIDTH: f32 = 140.0;
const CARD_HEIGHT: f32 = 100.0;

const CARD_GAP: f32 = 12.0;

pub(super) fn build(wallpapers: &[Wallpaper]) -> Column {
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

            cards.push(WallX::card(
                wallpaper,
                CARD_WIDTH,
                CARD_HEIGHT,
                angle,
                false,
            ));
        }

        rows.push(Box::new(
            Row::new(cards).gap(CARD_GAP).align(Center),
        ));
    }

    Column::new(rows)
        .width(Parent)
        .gap(16.0)
}

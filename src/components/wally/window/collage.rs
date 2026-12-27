
use super::*;

const COLLAGE_LARGE_WIDTH: f32 = 280.0;
const COLLAGE_SMALL_WIDTH: f32 = 140.0;
const COLLAGE_CARD_HEIGHT: f32 = 100.0;

const CARD_GAP: f32 = 12.0;

pub(super) fn build(wallpapers: &[Wallpaper]) -> Column {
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

            cards.push(WallX::card(
                wallpaper,
                width,
                COLLAGE_CARD_HEIGHT,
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

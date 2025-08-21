mod board;
mod graphics;

use macroquad::prelude::next_frame;
use board::{Board, char_to_piece, TranspositionTable, min_max};
use graphics::{draw_grids, draw_background, loop_input_board, draw_output_board};

#[macroquad::main("Ägg Schack Solver")]
async fn main() {
    let mut input_board = Board::new(
        [
            [char_to_piece('.'), char_to_piece('.'), char_to_piece('.')],
            [char_to_piece('.'), char_to_piece('.'), char_to_piece('.')],
            [char_to_piece('.'), char_to_piece('.'), char_to_piece('.')]
        ],
    );
    let mut transposition_table = TranspositionTable::new();

    loop {
        draw_background();
        draw_grids();
        loop_input_board(&mut input_board);
        let min_max_result = min_max(&input_board, true, &mut transposition_table);
        let output_board = min_max_result.get_board();
        draw_output_board(&output_board);
        next_frame().await;
    }
}

mod board;
mod graphics;

use macroquad::prelude::next_frame;
use board::{Board, char_to_piece, TranspositionTable, MinMaxResult, min_max};
use graphics::{draw_grids, draw_background, draw_board, update_board, loop_input_board, draw_output_board};

#[macroquad::main("Ägg Schack Solver")]
async fn main() {
    let mut input_board = Board::new(
        [
            [char_to_piece('s'), char_to_piece('.'), char_to_piece('.')],
            [char_to_piece('h'), char_to_piece('.'), char_to_piece('s')],
            [char_to_piece('.'), char_to_piece('.'), char_to_piece('H')]
        ],
    );
    let mut output_board = Board::new([[None; 3]; 3]);

    let mut transposition_table = TranspositionTable::new();

    let mut min_max_result: MinMaxResult = MinMaxResult::new();

    loop {
        draw_background();
        draw_grids();
        loop_input_board(&mut input_board);
        min_max_result = min_max(&input_board, true, &mut transposition_table);
        output_board = min_max_result.get_board();
        draw_output_board(&output_board);
        next_frame().await;
    }
    /*
    let mut transposition_table = TranspositionTable::new();
    let child = min_max(&board, true, &mut transposition_table);
    print_board(&child.board);
    println!("{}", child.score);
    */
}

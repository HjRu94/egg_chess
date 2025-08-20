use macroquad::prelude::*;
use crate::board::{Board,Piece};

const SQUARE_SIZE:   f32 = 200.0;
const MARGIN:        f32 = 100.0;
const LINE_THICKNESS: f32 = 2.0;

pub fn draw_background() {
    clear_background(WHITE);
}
pub fn draw_grids() {
    draw_grid(MARGIN, MARGIN);
    draw_grid(MARGIN * 2.0 + SQUARE_SIZE * 3.0, MARGIN)
}

pub fn loop_input_board(board: &mut Board) {
    update_board(MARGIN, MARGIN, board);
    draw_board(MARGIN, MARGIN, board);
}

pub fn draw_output_board(board: &Board) {
    draw_board(MARGIN * 2.0 + SQUARE_SIZE * 3.0, MARGIN, board);
}

fn draw_grid(x: f32, y: f32) {
    for i in 1..3 {
        draw_line(x + i as f32 * SQUARE_SIZE, y, x + i as f32 * SQUARE_SIZE, y + 3.0 * SQUARE_SIZE, LINE_THICKNESS, BLACK);
        draw_line(x,y + i as f32 * SQUARE_SIZE, x + 3.0 * SQUARE_SIZE, y + i as f32 * SQUARE_SIZE, LINE_THICKNESS, BLACK);
    }
}

pub fn update_board(x: f32, y: f32, board: &mut Board) {
    if !is_mouse_button_pressed(MouseButton::Left) {
        return;
    }
    let mouse_pos = mouse_position();
    let mouse_x = mouse_pos.0;
    let mouse_y = mouse_pos.1;
    let mut row: Option<usize> = None;
    let mut col: Option<usize> = None;

    for i in 0..3 {
        for j in 0..3 {
            if y + i as f32 * SQUARE_SIZE <= mouse_y && mouse_y <= y + (i as f32 + 1.0) * SQUARE_SIZE {
                if x + j as f32 * SQUARE_SIZE <= mouse_x && mouse_x <= x + (j as f32 + 1.0) * SQUARE_SIZE {
                    row = Some(i);
                    col = Some(j);
                }
            }
        }
    }
    if row == None || col == None {
        return
    }
    let current_piece = board.get(row.expect("this shouldn't happen"), col.expect("this shouldn't happen"));
    board.set(row.expect("this shouldn't happen"),col.expect("this shouldn't happen"), Piece::next(current_piece));
}

pub fn draw_board(x: f32, y: f32, board: &Board) {
    for i in 0..3 {
        for j in 0..3 {
            let piece_x = x + (j as f32 + 0.5) * SQUARE_SIZE;
            let piece_y = y + (i as f32 + 0.5) * SQUARE_SIZE;
            if board.get(i, j) == Some(Piece::Whole){
                draw_whole(piece_x, piece_y);
            }
            if board.get(i, j) == Some(Piece::Half){
                draw_half(piece_x, piece_y);
            }
            if board.get(i, j) == Some(Piece::Shell){
                draw_shell(piece_x, piece_y);
            }
        }
    }
}

fn draw_shell(x: f32, y: f32) {
    draw_circle(x, y, SQUARE_SIZE * 0.4, BLACK);
}

fn draw_half(x: f32, y: f32) {
    draw_circle(x, y, SQUARE_SIZE * 0.4, BLACK);
    draw_circle(x, y, SQUARE_SIZE * 0.3, WHITE);
}

fn draw_whole(x: f32, y: f32) {
    draw_circle(x, y, SQUARE_SIZE * 0.4, BLACK);
    draw_circle(x, y, SQUARE_SIZE * 0.3, WHITE);
    draw_circle(x, y, SQUARE_SIZE * 0.2, YELLOW);
}

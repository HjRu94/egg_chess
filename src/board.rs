
#[derive(Eq, PartialEq, Hash, Copy, Clone)]
pub enum Piece {
    Whole,
    Half,
    Shell
}

impl Piece {
    pub fn next(piece: Option<Piece>) -> Option<Piece> {
        match piece {
            Some(Piece::Whole) => Some(Piece::Half),
            Some(Piece::Half) => Some(Piece::Shell),
            Some(Piece::Shell) => None,
            None => Some(Piece::Whole),
        }
    }
}

#[derive(Eq, Hash, PartialEq, Copy,Clone)]
pub struct Board {
    board: [[Option<Piece>; 3]; 3],
    turn: bool
}

impl Board {
    pub fn new(board: [[Option<Piece>; 3]; 3]) -> Board {
        return Board {
            board: board,
            turn: true,
        }
    }
    pub fn get(&self, row: usize, col: usize) -> Option<Piece> {
        self.board[row][col]
    }
    pub fn set(&mut self, row: usize, col: usize, piece: Option<Piece>) {
        self.board[row][col] = piece;
    }
    pub fn flip_turn(&mut self) {
        self.turn = !self.turn;
    }
}

fn is_win(board: &Board) -> bool {
    // check rows
    for i in 0..3 {
        if board.get(i, 0) == board.get(i, 1) && board.get(i, 0) == board.get(i, 2) && board.get(i, 0) != None{
            return true;
        }
    }
    // check cols
    for i in 0..3 {
        if board.get(0, i) == board.get(1, i) && board.get(0, i) == board.get(2, i) && board.get(0, i) != None{
            return true;
        }
    }
    //check diagonals

    if board.get(0, 0) == board.get(1, 1) && board.get(0, 0) == board.get(2, 2) && board.get(0, 0) != None{
        return true;
    }
    if board.get(0, 2) == board.get(1, 1) && board.get(0, 2) == board.get(2, 0) && board.get(0, 2) != None{
        return true;
    }

    false
}

fn possible_moves(board: &Board) -> Vec<Board> {
    let mut moves: Vec<Board> = vec![];
    for i in 0..3 {
        for j in 0..3 {
            if board.get(i, j) == None {
                let mut move1 = board.clone();
                move1.set(i, j, Some(Piece::Whole));
                move1.flip_turn();
                moves.push(move1);

                let mut move2 = board.clone();
                move2.set(i, j, Some(Piece::Half));
                move2.flip_turn();
                moves.push(move2);

                let mut move3 = board.clone();
                move3.set(i, j, Some(Piece::Shell));
                move3.flip_turn();
                moves.push(move3);
            }
            if board.get(i, j) == Some(Piece::Whole) {
                let mut move4 = board.clone();
                move4.set(i, j, Some(Piece::Half));
                move4.flip_turn();
                moves.push(move4);

                let mut move5 = board.clone();
                move5.set(i, j, Some(Piece::Shell));
                move5.flip_turn();
                moves.push(move5);
            }

            if board.get(i, j) == Some(Piece::Half) {
                let mut move6 = board.clone();
                move6.set(i, j, Some(Piece::Shell));
                move6.flip_turn();
                moves.push(move6);
            }
        }
    }
    moves
}

fn print_board(board: &Board) {
    for i in 0..3 {
        for j in 0..3 {
            if board.board[i][j] == Some(Piece::Whole) {
                print!("H");
            }
            if board.board[i][j] == Some(Piece::Half) {
                print!("h");
            }
            if board.board[i][j] == Some(Piece::Shell) {
                print!("s");
            }
            if board.board[i][j] == None {
                print!(".");
            }
            print!(" ")
        }
        println!("")
    }
}

#[derive(Clone, Copy)]
pub struct MinMaxResult {
    board: Board,
    score: bool
}
impl MinMaxResult {
    pub fn new() -> Self {
        return MinMaxResult{
            board: Board::new([[None; 3]; 3]),
            score: true
        }
    }
    pub fn get_board(&self) -> Board {
        return self.board;
    }
}
use std::collections::HashMap;
pub struct TranspositionTable {
    table: HashMap<Board, MinMaxResult>
}

impl TranspositionTable {
    pub fn new() -> Self {
        return TranspositionTable {
            table: HashMap::new()
        }
    }

    fn get(&self, board: &Board) -> Option<MinMaxResult> {
        self.table.get(board).copied()
    }

    fn insert(&mut self, board: Board, value: MinMaxResult) {
        self.table.insert(board, value);
    }
}


pub fn min_max(board: &Board, turn: bool, transposition_table: &mut TranspositionTable) -> MinMaxResult {
    if let Some(result) = transposition_table.get(board){
        return result;
    }

    if is_win(board) {
        return MinMaxResult {
            board: *board,
            score: !turn
        }
    }
    for child in possible_moves(board) {
        let result = min_max(&child, !turn, transposition_table);
        if result.score == turn {
            let best_move = MinMaxResult {
                board: result.board,
                score: turn
            };
            transposition_table.insert(board.clone(), best_move);
            return best_move;
        }
    }
    let this_result = MinMaxResult {
        board: *board,
        score: !turn
    };
    transposition_table.insert(board.clone(), this_result);
    return this_result

}

pub fn char_to_piece(c: char) -> Option<Piece> {
    match c {
        'H' => Some(Piece::Whole),
        'h' => Some(Piece::Half),
        's' => Some(Piece::Shell),
        '.' => None,
        _ => None
    }
}

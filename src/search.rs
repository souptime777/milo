use milo_core::{
    Board,
    Move,
    config::{
        MAX_SEARCH_PLIES,
        MATE_SCORE,
        INF,
    }
};

use crate::{
    movepicker::{
        SearchMovePicker,
        QuiesceMovePicker
    },

    evaluation::evaluate,
    thread_state::ThreadState,
};
use crate::movepicker::MovePicker;

pub fn search<
    const PV_NODE: bool,
>(
    td: &mut ThreadState,
    board: &Board,
    alpha: i16,
    beta: i16,
    depth: u8,
    ply: u8,
) -> i16 {
    
    if depth == 0 {
        return evaluate(board);
    }
    
    let mut picker = SearchMovePicker::new(board, None);
    let mut best_score = 0;
    
    if let Some(first_mv) = picker.next() {
        
    } else {
        // Is terminal state!
        
    }

    while let Some(mv) = picker.next() {
        let mut board = board.clone();
        board.make_move(mv);
        let score = -search::<false>(td, &board, -beta, -alpha, depth - 1, ply + 1);
    }
    best_score
}
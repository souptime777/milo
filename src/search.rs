use milo_core::{
    Board,
    Move,
    config::{
        MAX_SEARCH_PLIES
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

pub fn search(
    td: &mut ThreadState,
    alpha: i16,
    beta: i16
) -> i16 {

    let mut picker = SearchMovePicker::new(&td.board, None);
    let mut best_score = 0;

    // while let Some(mv) = picker.next() {
    //     td.board.make_move(mv);
    // }
    best_score
}
use milo_core::*;
use milo_core::config::MAX_SEARCH_PLIES;
use crate::search_data::SearchData;
use crate::util::BatchedAtomicCounter;

use std::array;
#[derive(Debug, Clone)]
pub struct Position {
    boards: [Board; MAX_SEARCH_PLIES as usize],
    ptr: usize,
    last_reversible: [usize; MAX_SEARCH_PLIES as usize],
}

impl Position {
    pub fn new(board: Board) -> Self {
        Self {
            boards: array::from_fn(|_| board.clone()),
            ptr: 0,
            last_reversible: [0; MAX_SEARCH_PLIES as usize],
        }
    }

    #[inline(always)]
    pub fn board(&self) -> &Board {
        unsafe { self.boards.get_unchecked(self.ptr) }
    }

    #[inline(always)]
    pub fn make_move(&mut self, mv: Move) {
        debug_assert!(self.ptr < MAX_SEARCH_PLIES as usize);
        let mut board = self.board().clone();
        let irreversible = mv.is_capture() || board.piece_on(mv.from()).unwrap().piece_type() == PieceType::Pawn;
        board.make_move(mv);

        self.ptr += 1;

        self.last_reversible[self.ptr] = if irreversible {
            self.ptr
        } else {
            self.last_reversible[self.ptr - 1]
        };

        unsafe { *self.boards.get_unchecked_mut(self.ptr) = board };
    }

    #[inline(always)]
    pub fn unmake_move(&mut self) {
        debug_assert!(self.ptr != 0);
        self.ptr -= 1;
    }

    /// Check whether the current position repeated x times previously (not including current position)
    ///
    /// 2-fold repetition (for use in search) -> reps == 1
    ///
    /// 3-fold repetition -> reps == 2
    #[inline(always)]
    pub fn is_repetition(&self, reps: usize) -> bool {
        debug_assert!(reps > 0);

        let hash = self.board().hash();

        let mut reps_so_far = 0;

        for idx in (self.last_reversible[self.ptr]..self.ptr).rev().step_by(2) {
            if self.boards[idx].hash() == hash {
                reps_so_far += 1;
                if reps_so_far == reps {
                    return true;
                }
            }
        }

        false
    }
}

#[derive(Debug)]
pub struct ThreadData<'a> {
    pub thread_id: usize,
    pub node_counter: BatchedAtomicCounter<'a>,
    pub sd: &'a SearchData,
    pub pos: Position,
}

impl<'a> ThreadData<'a> {
    pub fn new(id: usize, sd: &'a SearchData) -> Self {

        Self {
            thread_id: id,
            node_counter: BatchedAtomicCounter::new(&sd.nodes),
            pos: sd.root_pos.clone(),
            sd,
        }
    }
}




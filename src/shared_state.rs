use std::sync::atomic::AtomicU64;
use milo_core::Board;

#[derive(Debug)]
pub struct SharedState {
    pub root_board: Board,
    pub nodes: AtomicU64,
}

impl SharedState {
    pub fn new(root_board: Board) -> Self {
        Self {
            root_board,
            nodes: AtomicU64::new(0),
        }
    }
}
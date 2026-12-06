use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64};
use milo_core::Board;

#[derive(Debug)]
pub struct SearchData {
    pub root_board: Board,
    pub print_search_info: bool,
    
    pub nodes: AtomicU64,
}

impl Default for SearchData {
    fn default() -> Self {
        Self::new(Board::default(), true)
    }
}

impl SearchData {
    pub fn new(
        root_board: Board,
        print_search_info: bool,
    ) -> Self {
        Self {
            root_board,
            print_search_info,
            nodes: AtomicU64::new(0),
        }
    }
}
use std::sync::atomic::AtomicU64;
use crate::chess::Board;
use crate::time_management::TimeManager;

#[derive(Debug)]
pub struct SearchData {
    pub nodes: AtomicU64,

    pub board: Board,
    pub time_manager: TimeManager,
    
    // Search options
    pub print_uci_info: bool,
    pub do_nmp: bool,
}

impl SearchData {
    pub fn new(
        board: Board,
        print_uci_info: bool,
        time_manager: TimeManager,
        do_nmp: bool,
    ) -> Self {
        Self {
            nodes: AtomicU64::new(0),
            board,
            print_uci_info,
            time_manager,
            do_nmp,
        }
    }
}
use std::sync::atomic::{AtomicBool, AtomicU64};
use milo_core::Board;
use crate::time_management::TimeManager;
use crate::thread_data::Position;

#[derive(Debug)]
pub struct SearchData {
    pub nodes: AtomicU64,

    pub root_pos: Position,
    pub time_manager: TimeManager,
    
    // Search options
    pub print_uci_info: bool,
    pub do_nmp: bool,
}

impl SearchData {
    pub fn new(
        root_pos: Position,
        print_uci_info: bool,
        time_manager: TimeManager,
        do_nmp: bool,
    ) -> Self {
        Self {
            nodes: AtomicU64::new(0),
            root_pos,
            print_uci_info,
            time_manager,
            do_nmp,
        }
    }
}
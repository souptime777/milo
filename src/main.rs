

pub mod chess;
// pub mod uci_loop;
pub mod util;
pub mod movepicker;
pub mod evaluation;
// pub mod search;
pub mod thread_data;
pub mod search_data;
pub mod time_management;
pub mod config;

// use uci_loop::uci_loop;

fn main() {
    println!("{}", crate::chess::movegen_perft::nps_test(6));
}
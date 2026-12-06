mod uci_loop;
pub mod util;
pub mod movepicker;
pub mod evaluation;
pub mod search;
pub mod thread_state;
pub mod shared_state;

use milo_core::{Board, movegen_perft::nps_test};
use uci_loop::*;

fn main() {
    let _= uci_loop();
}
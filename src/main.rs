use crate::uci_loop::uci_loop;

mod uci_loop;
pub mod util;
pub mod movepicker;
pub mod evaluation;
pub mod search;
pub mod thread_data;
pub mod search_data;
pub mod parameters;
pub mod time_management;



fn main() {
    let _ = uci_loop();
}
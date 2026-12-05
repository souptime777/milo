mod uci_loop;
pub mod util;
pub mod movepicker;
pub mod eval;

use uci_loop::*;

fn main() {
    let _ = uci_loop();
}
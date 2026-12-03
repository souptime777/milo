mod uci_loop;
mod util;
use milo_core::perft::nps_test;

use uci_loop::uci_loop;
fn main() {
    println!("{:.0}", nps_test(6));
}

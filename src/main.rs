mod uci_loop;
mod util;
use milo_core::perft::nps_test;

fn main() {
    println!("{:.0}", nps_test(6));
}

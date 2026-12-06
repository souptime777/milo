
use milo_core::uci::*;
use milo_core::*;
use std::io::{self, BufRead};
use crate::search::iterative_deepening;
use crate::search_data::SearchData;
use crate::thread_data::ThreadData;

pub fn uci_loop() -> io::Result<()> {
    let mut board = Board::default();

    let stdin = io::stdin();
    for line in stdin.lock().lines() {

        let input = line?;

        let cmd = input.parse::<UciCommand>();

        match cmd {
            Ok(UciCommand::Quit) => {
                break;
            }
            Ok(UciCommand::Uci) => {
                println!("{}", UciResponse::Id { name: "Milo".to_string(), author: "Souptime".to_string() });
                println!("{}", UciResponse::UciOk);
            }
            Ok(UciCommand::IsReady) => {
                println!("{}", UciResponse::ReadyOk);
            }
            Ok(UciCommand::UciNewGame) => {
                board = Board::default();
            }
            Ok(UciCommand::Position(pos)) => {
                board = pos;
            }
            Ok(UciCommand::Go(_)) => {
                let depth = 8;
                let state = SearchData::new(board.clone(), true);
                let mut td = ThreadData::new(3, false, &state);

                let mv = iterative_deepening(&mut td, depth);
                println!("bestmove {}", mv);
            }
            _ => continue,

        }
    }
    Ok(())
}
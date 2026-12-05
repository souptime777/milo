use crate::movepicker::{MovePicker, SearchMovePicker};
use milo_core::chess::uci::*;
use milo_core::*;
use std::io::{self, BufRead};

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
                let mut picker = SearchMovePicker::new(&board, None);
                println!("{}", UciBestMove::new(picker.next().expect("no legal moves")));
            }
            _ => continue,

        }
    }
    Ok(())
}

use milo_core::uci::*;
use milo_core::*;
use std::io::{self, BufRead};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::{
    search::iterative_deepening,
    search_data::SearchData,
    thread_data::{ThreadData, Position},
    time_management::TimeManager, 
};

pub fn uci_loop() -> io::Result<()> {
    let mut pos = Position::new(Board::default());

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
                pos = Position::new(Board::default());
            }
            Ok(UciCommand::Position {board, moves}) => {
                pos = Position::new(board);
                if let Some(moves) = moves {
                    for mv in moves {
                        pos.make_move(mv);
                    }
                }

            }
            Ok(UciCommand::Go(args)) => {
                let stop_flag = Arc::new(AtomicBool::new(false));
                let (time, inc) = match pos.board().side_to_move() {
                    Color::White => (args.wtime, args.winc),
                    Color::Black => (args.btime, args.binc),
                };
                let time_manager = TimeManager::new(
                    args.nodes,
                    args.move_time,
                    time,
                    inc,
                    args.infinite,
                    stop_flag.clone(),
                );
                let depth = args.depth.unwrap_or(255);

                let state = SearchData::new(pos.clone(), true, time_manager, true);
                let mut td = ThreadData::new(0, &state);

                let mv = iterative_deepening(&mut td, depth).0.expect("given a position with no moves");
                println!("bestmove {}", mv);
            }
            _ => continue,

        }
    }
    Ok(())
}
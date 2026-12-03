use std::io::{self, BufRead};
use milo_core::{*, uci::*};
use rand::random_range;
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
                let mut moves = MoveList::new();
                board.generate_moves::<{GenType::All as u8}>(|mv| {
                    moves.push_move(mv);
                });

                let rand = random_range(0..moves.len());
                println!("bestmove {}", moves.get_move(rand).unwrap());
            }
            _ => continue,

        }
    }
    Ok(())
}
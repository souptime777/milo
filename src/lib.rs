pub mod chess;
pub mod uci;

pub use chess::{
    board::movegen::{MoveReceiver, GenType},
    bitboard::*,
    board::*,
    board::movegen::GenType,
    color::*,
    file::*,
    piece::*,
    r#move::*,
    rank::*,
    square::*,
    perft,
};

pub mod config {
    pub const MAX_SEARCH_PLIES: u8 = 255;
    pub const HALFMOVE_RULE: u8 = 100;
}
pub mod chess;

pub use chess::{
    bitboard::*,
    board::movegen::GenType,
    board::*,
    color::*,
    file::*,
    movegen_perft,
    piece::*,
    r#move::*,
    rank::*,
    square::*,
};

pub mod config {
    pub const MAX_SEARCH_PLIES: u8 = 255;
    pub const HALFMOVE_RULE: u8 = 100;
}
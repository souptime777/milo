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
    uci,
};

pub mod config {
    use std::ops::RangeInclusive;

    pub const MAX_SEARCH_PLIES: u8 = 255;
    pub const MAX_QUIESCE_PLIES: u8 = 16;
    pub const HALFMOVE_RULE: u8 = 100;
    pub const MATE_SCORE: i16 = 31000;
    pub const MATE_BOUND: i16 = 32000;
    pub const INF: i16 = 32001;
}
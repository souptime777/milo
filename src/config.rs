
pub const MAX_SEARCH_PLIES: u8 = 255;
pub const HALFMOVE_RULE: u8 = 100;
pub const MATE_BOUND: i16 = 31000;
pub const MATE_SCORE: i16 = 32000;
pub const INF: i16 = 32001;

pub mod parameters {
    pub const MVVLVA_BADNESS_THRESHOLD: i16 = -60;
}

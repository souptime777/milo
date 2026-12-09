mod fen;
pub mod movegen;
mod position;

use crate::chess::*;

use std::{fmt};
pub use position::*;
pub use movegen::MoveList;
pub use fen::FenParseError;
use crate::config::HALFMOVE_RULE;

/// A chess board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    // Inner values
    history: [Position; 1024],

    // The index into history for the current position
    ply: usize,

    // The amount of full moves that have been played by both players
    fullmove_clock: u16,
}

impl From<Position> for Board {
    fn from(pos: Position) -> Self {
        let mut history = [Position::EMPTY; 1024];
        history[0] = pos;

        Self { history, ply: 0, fullmove_clock: 0 }
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for rank in Rank::ALL {
            for file in File::ALL {
                let square = Square::new(file, rank);
                let char = match self.piece_on(square) {
                    Some(piece) => {
                        piece.image_char()
                    }
                    None => '.'
                };
                write!(f, "{} ", char)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

impl Default for Board {
    fn default() -> Self {
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
            .parse::<Self>()
            .unwrap()
    }
}

impl Board {

    /// Get the current [Position].
    #[inline(always)]
    pub fn position(&self) -> &Position {
        unsafe { self.history.get_unchecked(self.ply) }
    }

    /// Get the [Piece] on a [Square].
    #[inline(always)]
    pub fn piece_on(&self, sq: Square) -> Option<Piece> {
        self.position().mailbox[sq as usize]
    }

    /// Get the [Bitboard] of a [Color].
    #[inline(always)]
    pub fn colors(&self, color: Color) -> Bitboard {
        self.position().colors[color as usize]
    }

    /// Get the [Bitboard] of a [Piece].
    #[inline(always)]
    pub fn pieces(&self, piece: Piece) -> Bitboard {
        self.position().pieces(piece)
    }

    #[inline(always)]
    pub fn pieces_of_type(&self, piece_type: PieceType) -> Bitboard {
        self.position().pieces_of_type(piece_type)
    }

    #[inline(always)]
    pub fn colored_pieces(&self, color: Color, piece_type: PieceType) -> Bitboard {
        self.position().colored_pieces(color, piece_type)
    }

    /// Get the [Bitboard] of all pieces.
    #[inline(always)]
    pub fn occupancy(&self) -> Bitboard {
        self.position().occupancy
    }

    /// Get the [CastlingRights] of a [Board].
    #[inline(always)]
    pub fn castling_rights(&self) -> CastlingRights {
        self.position().castling_rights
    }

    /// Get the optional en passant [Square] of a [Board].
    #[inline(always)]
    pub fn en_passant(&self) -> Option<File> {
        self.position().en_passant
    }

    /// Get the side to move.
    #[inline(always)]
    pub fn side_to_move(&self) -> Color {
        self.position().side_to_move
    }

    /// Get the halfmove clock of a [Board]
    #[inline(always)]
    pub fn halfmove_clock(&self) -> u8 {
        self.position().halfmove_clock
    }

    /// Get the fullmove clock of a [Board]
    #[inline(always)]
    pub fn fullmove_clock(&self) -> u16 {
        self.fullmove_clock
    }

    #[inline(always)]
    pub fn in_check(&self) -> bool {
        !self.checkers().is_empty()
    }

    /// Get the incrementally updated hash of the board
    #[inline(always)]
    pub fn hash(&self) -> u64 {
        self.position().hash
    }

    #[inline(always)]
    pub fn compute_full_hash(&self) -> u64 {
        self.position().compute_full_hash()
    }

    /// Check whether a board is exactly equal 
    /// 
    /// Slower than comparing hash, but guarantees no collisions.
    /// Only counts position, not clocks.
    #[inline(always)]
    pub fn position_is_equal(&self, other: &Board) -> bool {
        self.position().is_equal(&other.position())
    }

    /// Get a Bitboard of the checking pieces.
    #[inline(always)]
    pub fn checkers(&self) -> Bitboard {
        self.position().checkers
    }

    /// Get a Bitboard of the pinned pieces
    #[inline(always)]
    pub fn pinned(&self) -> Bitboard {
        self.position().pinned
    }

    #[inline(always)]
    pub fn king_square(&self, color: Color) -> Square {
        self.position().king_square(color)
    }

    #[inline(always)]
    pub fn halfmove_rule_applies(&self) -> bool {
        self.position().halfmove_clock >= HALFMOVE_RULE
    }

    pub fn is_repetition(&self, reps: usize) -> bool {
        if self.ply < reps * 2 {
            return false;
        }
        let last_reversible = self.ply - (self.halfmove_clock() as usize);
        let hash = self.hash();

        let mut count: usize = 0;

        for i in (last_reversible..=(self.ply - 2)).rev().step_by(2) {

            // SAFETY: all values in the range must be valid.
            if unsafe { self.history.get_unchecked(i).hash } == hash {
                count += 1;
                if count == reps {
                    return true;
                }
            }
        }
        false
    }

    #[inline(always)]
    pub fn make_move(&mut self, mv: Move) {
        debug_assert!(self.ply < 1023);
        let mut pos = *self.position();
        pos.make_move(mv);

        self.ply += 1;

        unsafe { *self.history.get_unchecked_mut(self.ply) = pos };
    }

    #[inline(always)]
    pub fn try_null_move(&mut self) -> bool {
        debug_assert!(self.ply < 1023);
        let mut pos = *self.position();
        if !pos.try_null_move() {
            return false;
        };

        self.ply += 1;

        unsafe { *self.history.get_unchecked_mut(self.ply) = pos };
        true
    }

    #[inline(always)]
    pub fn unmake_move(&mut self) {
        debug_assert!(self.ply > 0);
        self.ply -= 1;
    }
}
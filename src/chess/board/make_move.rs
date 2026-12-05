use crate::*;
use config::MAX_SEARCH_PLIES;

use crate::*;

/// Contains all information to reconstruct a previous position.
///
/// 48 Total bits used out of 64:
/// - 16 bits: the [Move],
/// - 8 bits: the captured [Piece],
/// - 8 bits: previous [CastlingRights],
/// - 8 bits: previous optional en passant [File],
/// - 8 bits: previous halfmove clock,
/// - (16 bits: padding)
/// Since we use u64 anyways, we prefer to byte-align.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct PastMove(u64);

const _: () = assert!(std::mem::size_of::<PastMove>() == 8);

impl PastMove {
    #[inline(always)]
    pub fn new(
        mv: Move,
        captured: Option<Piece>,
        rights: CastlingRights,
        en_passant: Option<File>,
        halfmove_clock: u8,
    ) -> Self {
        // Compile time check to ensure Ferris did his job.
        const _: () = assert!(std::mem::size_of::<Option<File>>() == 1);
        const _: () = assert!(std::mem::size_of::<Option<Piece>>() == 1);
        Self(

            (mv.0 as u64)
                | (( unsafe{ std::mem::transmute::<Option<Piece>, u8>(captured) } as u64) << 16)
                | ((rights.0 as u64) << 24)
                | (( unsafe{ std::mem::transmute::<Option<File>, u8>(en_passant) } as u64) << 32)
                | ((halfmove_clock as u64) << 40)
        )
    }

    #[inline(always)]
    pub const fn mv(&self) -> Move {
        Move(self.0 as u16)
    }

    #[inline(always)]
    pub const fn from(&self) -> Square {
        Square::from_index(((self.0 >> 6) & 0x3F) as u8)
    }

    #[inline(always)]
    pub const fn to(self) -> Square {
        Square::from_index((self.0 & 0x3F) as u8)
    }

    #[inline(always)]
    pub const fn flag(&self) -> MoveFlag {
        unsafe { std::mem::transmute(((self.0 >> 12) & 0xF) as u8) }
    }

    #[inline(always)]
    pub const fn is_capture(&self) -> bool {
        (self.0 & (1 << 14)) != 0
    }

    #[inline(always)]
    pub const fn is_promotion(&self) -> bool {
        (self.0 & (1 << 15)) != 0
    }

    #[inline(always)]
    pub const fn promotion_piece(&self) -> PieceType {
        PieceType::ALL[((self.0 >> 12) & 0b11) as usize + 1]
    }

    #[inline(always)]
    pub const fn captured_piece(self) -> Option<Piece> {
        unsafe { std::mem::transmute(((self.0) >> 16) as u8) }
    }

    #[inline(always)]
    pub const fn castling_rights(self) -> CastlingRights {
        CastlingRights(((self.0 >> 24) & 0b1111) as u8)
    }

    #[inline(always)]
    pub const fn en_passant(&self) -> Option<File> {
        unsafe { std::mem::transmute((self.0 >> 32) as u8) }
    }

    #[inline(always)]
    pub const fn halfmove_clock(&self) -> u8 {
        (self.0 >> 40) as u8
    }
}



impl Board {
    pub fn make_move(&mut self, mv: Move) {
        let from = mv.from();
        let to = mv.to();
        let flag = mv.flag();
        let color = self.inner.side_to_move;
        let moved = self
            .piece_on(from)
            .expect("No piece on move's from square.");
        let captured = self.piece_on(to);

        let past_move = PastMove::new(
            mv,
            captured,
            self.castling_rights(),
            self.en_passant(),
            self.halfmove_clock()
        );

        debug_assert!(self.move_history.len() < MAX_SEARCH_PLIES as usize);
        // SAFETY: Engine should never play beyond `MAX_SEARCH_PLIES`
        unsafe {
            self.move_history.push_unchecked(past_move);
            self.pin_check_history.push_unchecked(
                (
                    self.pinned(),
                    self.checkers(),
                )  
            ); 
        }

        // Default to none, but can be reset by double pawn push.
        let mut new_en_passant: Option<File> = None;
        // Remove the piece at from square
        self.inner.xor_square(moved, from);

        if mv.is_capture() {
            if flag == MoveFlag::EnPassant {
                // Remove enemy pawn
                let ep_file = self.en_passant().unwrap();
                let ep_square = Square::new(ep_file, Rank::Fifth.from_perspective(color));
                let victim_pawn = Piece::new(PieceType::Pawn, !color);
                self.inner.xor_square(victim_pawn, ep_square);
            } else {
                // Remove captured piece
                let victim = captured.unwrap();
                self.inner.xor_square(victim, to);
            }
            // Reset halfmove clock
            self.halfmove_clock = 0;
        } else {
            if moved.piece_type() == PieceType::Pawn {
                // Reset halfmove clock
                self.halfmove_clock = 0;
                if flag == MoveFlag::DoublePawn {
                    new_en_passant = Some(to.file());
                }
            } else {
                self.halfmove_clock += 1;
                if flag == MoveFlag::KingCastle {
                    let rook = Piece::new(PieceType::Rook, color);

                    self.inner.xor_square(rook, Square::H1.from_perspective(color));
                    self.inner.xor_square(rook, Square::F1.from_perspective(color));

                } else if flag == MoveFlag::QueenCastle {
                    let rook = Piece::new(PieceType::Rook, color);

                    self.inner.xor_square(rook, Square::A1.from_perspective(color));
                    self.inner.xor_square(rook, Square::D1.from_perspective(color));
                }
            }
        }

        if mv.is_promotion() {
            let promo = Piece::new(mv.promotion_piece(), color);
            self.inner.xor_square(promo, to);
        } else {
            // Only set new square once we know it's not promo
            self.inner.xor_square(moved, to);
        }

        // Update en passant
        self.inner.set_en_passant(new_en_passant);
        // Update turn 
        self.inner.toggle_side_to_move();
        // Update castling rights
        self.inner.update_castling_rights(from, to);
        // Update checkers (crucially after updating side to move!)
        self.update_checkers_and_pinned();
        // Increment fullmove clock if black (branchless)
        self.fullmove_clock += (color == Color::Black) as u16;
        debug_assert_eq!(
            self.hash(),
            self.compute_full_hash(),
            "Hash mismatch AFTER make_move({})",
            mv
        );
    }

    /// Undo the previous move.
    pub fn unmake_move(&mut self) {
        
        let p_mv = self.move_history.pop().expect("Attempted to unmake with no move history.");

        let from = p_mv.from();
        let to = p_mv.to();
        let flag = p_mv.flag();
        self.inner.toggle_side_to_move();
        self.inner.set_castling_rights(p_mv.castling_rights());
        self.inner.set_en_passant(p_mv.en_passant());
        self.halfmove_clock = p_mv.halfmove_clock();
        
        let color = self.side_to_move();
        self.fullmove_clock -= (color == Color::Black) as u16;

        if p_mv.is_promotion() {
            let promo_piece = Piece::new(p_mv.promotion_piece(), color);
            let pawn = Piece::new(PieceType::Pawn, color);
            self.inner.xor_square(promo_piece, to);
            self.inner.xor_square(pawn, from);
        } else {
            let moved_piece = self
                .piece_on(to)
                .expect("No piece on move's to square.");
            self.inner.xor_square(moved_piece, to);
            self.inner.xor_square(moved_piece, from);

            if flag == MoveFlag::KingCastle {
                let rook = Piece::new(PieceType::Rook, color);
                
                self.inner.xor_square(rook, Square::F1.from_perspective(color));
                self.inner.xor_square(rook, Square::H1.from_perspective(color));
            } else if flag == MoveFlag::QueenCastle {
                let rook = Piece::new(PieceType::Rook, color);
                
                self.inner.xor_square(rook, Square::A1.from_perspective(color));
                self.inner.xor_square(rook, Square::D1.from_perspective(color));
            } else if flag == MoveFlag::EnPassant {
                let their_pawn = Piece::new(PieceType::Pawn, !color);
                let ep_file = self.en_passant().unwrap(); // We've already set it!
                let victim_square = Square::new(ep_file, Rank::Fifth.from_perspective(color));

                self.inner.xor_square(their_pawn, victim_square);
            }
        }

        if let Some(captured) = p_mv.captured_piece() {
            self.inner.xor_square(captured, to);
        }

        
        (self.pinned, self.checkers) = self.pin_check_history.pop().unwrap();
        
        debug_assert_eq!(
            self.hash(),
            self.compute_full_hash(),
            "Hash mismatch AFTER unmake_move({})",
            p_mv.mv()
        );
    }

    /// Attempt to make a null move, returning true if successful.
    pub fn try_make_null(&mut self) -> bool {
        if !self.checkers.is_empty() {
            return false;
        }
        
        true
    }

    /// Unmake a null move.
    pub fn unmake_null(&mut self) {

    }
}

#[cfg(test)]
mod tests {
    use crate::{*, movegen_perft::perft};
    #[test]
    fn perft_test() {
        let expected: [u64; 5] = [
            20,
            400,
            8_902,
            197_281,
            4_865_609,
        ];
        for (depth, expected) in expected.into_iter().enumerate() {
            let mut board = Board::default();
            assert_eq!(perft(&mut board, (depth + 1) as u8), expected);
        }
    }
}

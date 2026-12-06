use crate::*;

use crate::*;

impl Board {
    pub fn make_move(&mut self, mv: Move) {
        let from = mv.from();
        let to = mv.to();
        let flag = mv.flag();
        let color = self.state.side_to_move;
        let moved = self
            .piece_on(from)
            .expect("No piece on move's from square.");
        let captured = self.piece_on(to);

        // Default to none, but can be reset by double pawn push.
        let mut new_en_passant: Option<File> = None;
        // Remove the piece at from square
        self.state.xor_square(moved, from);

        if mv.is_capture() {
            if flag == MoveFlag::EnPassant {
                // Remove enemy pawn
                let ep_file = self.en_passant().unwrap();
                let ep_square = Square::new(ep_file, Rank::Fifth.from_perspective(color));
                let victim_pawn = Piece::new(PieceType::Pawn, !color);
                self.state.xor_square(victim_pawn, ep_square);
            } else {
                // Remove captured piece
                let victim = captured.unwrap();
                self.state.xor_square(victim, to);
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

                    self.state.xor_square(rook, Square::H1.from_perspective(color));
                    self.state.xor_square(rook, Square::F1.from_perspective(color));

                } else if flag == MoveFlag::QueenCastle {
                    let rook = Piece::new(PieceType::Rook, color);

                    self.state.xor_square(rook, Square::A1.from_perspective(color));
                    self.state.xor_square(rook, Square::D1.from_perspective(color));
                }
            }
        }

        if mv.is_promotion() {
            let promo = Piece::new(mv.promotion_piece(), color);
            self.state.xor_square(promo, to);
        } else {
            // Only set new square once we know it's not promo
            self.state.xor_square(moved, to);
        }

        // Update en passant
        self.state.set_en_passant(new_en_passant);
        // Update turn 
        self.state.toggle_side_to_move();
        // Update castling rights
        self.state.update_castling_rights(from, to);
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

    /// Attempt to make a null move, returning true if successful.
    pub fn make_null(&mut self) -> Option<Self> {
        if !self.checkers.is_empty() {
            return None;
        }
        
        let null_board = self.clone();
        
        // TODO: actually implement the thing!
        Some(null_board)
    }
}

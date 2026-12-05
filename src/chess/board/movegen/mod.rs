mod moves;
mod magic_data;

use crate::*;

pub use crate::chess::movelist::*;
pub use moves::*;



pub trait GenType {
    const QUIETS: bool;
    const CAPTURES: bool;

    // Promotion Flags
    const SKIP_PROMO: bool = false;
    const ALWAYS_INCLUDE_PROMO: bool = false;
    const QUEEN_PROMO: bool = true;
    const UNDER_PROMO: bool = true;
}

pub mod gen_type {
    use crate::GenType;

    pub struct All;
    impl GenType for All {
        const QUIETS: bool = true;
        const CAPTURES: bool = true;
    }
    pub struct Captures;
    impl GenType for Captures {
        const QUIETS: bool = false;
        const CAPTURES: bool = true;
    }
    pub struct Quiets;
    impl GenType for Quiets {
        const QUIETS: bool = true;
        const CAPTURES: bool = false;
    }
}

impl Board {
    /// Gets a bitboard of the locations of attacking pieces
    pub fn attackers_to(&self, sq: Square, enemy_color: Color) -> Bitboard {
        let mut attackers = Bitboard::EMPTY;

        // Pawn attacks
        attackers |= get_pawn_attacks(sq, !enemy_color) & self.piece_bitboard(Piece::new(PieceType::Pawn, enemy_color));

        // Knight attacks
        attackers |= get_knight_attacks(sq) & self.piece_bitboard(Piece::new(PieceType::Knight, enemy_color));

        // Bishop-like attacks
        attackers |= get_bishop_attacks(sq, self.occupancy()) & (
            self.piece_bitboard(Piece::new(PieceType::Bishop, enemy_color))
            | self.piece_bitboard(Piece::new(PieceType::Queen, enemy_color))
        );

        // Rook-like attacks
        attackers |= get_rook_attacks(sq, self.occupancy()) & (
            self.piece_bitboard(Piece::new(PieceType::Rook, enemy_color))
            | self.piece_bitboard(Piece::new(PieceType::Queen, enemy_color))
        );

        // King attacks
        attackers |= get_king_attacks(sq) & self.piece_bitboard(Piece::new(PieceType::King, enemy_color));
        attackers
    }
    #[inline(always)]
    fn target_squares<const IN_CHECK: bool, T: GenType>(&self) -> Bitboard {
        let color = self.side_to_move();

        let targets = if IN_CHECK {
            let checker = self.checkers.first_square_unchecked();
            let our_king = self.king_square(color);
            get_between_rays(checker, our_king) | checker.bitboard()
        } else {
            Bitboard::FULL
        };

        let mut gen_type_mask = Bitboard::EMPTY;
        if T::CAPTURES {
            gen_type_mask |= self.color_bitboard(!color);
        }
        if T::QUIETS {
            gen_type_mask |= !self.occupancy();
        }

        targets & gen_type_mask
    }

    fn add_pawn_moves<
        const IN_CHECK: bool, T: GenType, F
    >(&self, mut callback: F)
    where F: FnMut(Move), {
        let color = self.side_to_move();
        let piece = Piece::new(PieceType::Pawn, color);
        let pieces = self.piece_bitboard(piece);
        let our_king = self.king_square(color);
        let their_pieces = self.color_bitboard(!color);
        let pinned = self.pinned;
        let blockers = self.occupancy();
        let targets = self.target_squares::<IN_CHECK, T>();
        let our_seventh = Rank::Seventh.from_perspective(color).bitboard();

        // Generate non-promotions for non-pinned pawns
        for piece in pieces & !pinned & !our_seventh {
            if T::CAPTURES {
                let targets = targets & their_pieces;
                let to_squares = get_pawn_attacks(piece, color) & targets;

                for to in to_squares {
                    callback(Move::new(piece, to, MoveFlag::Capture))
                }

            }
            if T::QUIETS {
                let targets = targets & !their_pieces;
                let to_squares = get_pawn_quiets(piece, color, blockers) & targets;
                for to in to_squares {
                    let flag = if (piece as u8).abs_diff(to as u8) == 16 {
                        MoveFlag::DoublePawn
                    } else {
                        MoveFlag::Quiet
                    };
                    callback(Move::new(piece, to, flag));
                }
            }
        }

        // Generate promotions for non-pinned pawns
        if !T::SKIP_PROMO {
            for piece in pieces & !pinned & our_seventh {
                if T::CAPTURES || T::ALWAYS_INCLUDE_PROMO {
                    let targets = targets & their_pieces;
                    let to_squares = get_pawn_attacks(piece, color) & targets;
                    for to in to_squares {
                        if T::QUEEN_PROMO {
                            callback(Move::new(piece, to, MoveFlag::QueenPromoCapture));
                        }
                        if T::UNDER_PROMO {
                            callback(Move::new(piece, to, MoveFlag::KnightPromoCapture));
                            callback(Move::new(piece, to, MoveFlag::BishopPromoCapture));
                            callback(Move::new(piece, to, MoveFlag::RookPromoCapture));
                        }
                    }
                }

                if T::QUIETS || T::ALWAYS_INCLUDE_PROMO {
                    let targets = targets & !their_pieces;
                    let to_squares = get_pawn_quiets(piece, color, blockers) & targets;
                    for to in to_squares {
                        if T::QUEEN_PROMO {
                            callback(Move::new(piece, to, MoveFlag::QueenPromo));
                        }
                        if T::UNDER_PROMO {
                            callback(Move::new(piece, to, MoveFlag::KnightPromo));
                            callback(Move::new(piece, to, MoveFlag::BishopPromo));
                            callback(Move::new(piece, to, MoveFlag::RookPromo));
                        }
                    }
                }
            }
        }


        if !IN_CHECK {
            // Pinned pawns can't block checks
            for piece in pieces & pinned & !our_seventh {
                let targets = targets & get_line_rays(our_king, piece);
                if T::CAPTURES {
                    let to_squares = get_pawn_attacks(piece, color) & their_pieces & targets;

                    for to in to_squares {
                        callback(Move::new(piece, to, MoveFlag::Capture));
                    }

                }
                if T::QUIETS {
                    let to_squares = get_pawn_quiets(piece, color, blockers) & targets;
                    for to in to_squares {
                        let flag = if (piece as u8).abs_diff(to as u8) == 16 {
                            MoveFlag::DoublePawn
                        } else {
                            MoveFlag::Quiet
                        };
                        callback(Move::new(piece, to, flag));
                    }
                }
            }

            if !T::SKIP_PROMO {
                for piece in pieces & pinned & our_seventh {
                    let targets = targets & get_line_rays(our_king, piece);
                    if T::CAPTURES || T::ALWAYS_INCLUDE_PROMO {
                        let to_squares = get_pawn_attacks(piece, color) & their_pieces & targets;

                        for to in to_squares {
                            if T::QUEEN_PROMO {
                                callback(Move::new(piece, to, MoveFlag::QueenPromoCapture));
                            }
                            if T::UNDER_PROMO {
                                callback(Move::new(piece, to, MoveFlag::KnightPromoCapture));
                                callback(Move::new(piece, to, MoveFlag::BishopPromoCapture));
                                callback(Move::new(piece, to, MoveFlag::RookPromoCapture));
                            }
                        }
                    }
                    if T::QUIETS || T::ALWAYS_INCLUDE_PROMO {
                        let to_squares = get_pawn_quiets(piece, color, blockers) & targets;
                        for to in to_squares {
                            if T::QUEEN_PROMO {
                                callback(Move::new(piece, to, MoveFlag::QueenPromo));
                            }
                            if T::UNDER_PROMO {
                                callback(Move::new(piece, to, MoveFlag::KnightPromo));
                                callback(Move::new(piece, to, MoveFlag::BishopPromo));
                                callback(Move::new(piece, to, MoveFlag::RookPromo));
                            }
                        }
                    }
                }
            }
        }

        if T::CAPTURES && let Some(en_passant) = self.en_passant() {

            let dest = Square::new(en_passant, Rank::Sixth.from_perspective(color));
            let victim = Square::new(en_passant, Rank::Fifth.from_perspective(color));

            if IN_CHECK { // Make sure EP is valid if we're in check
                let checker = self.checkers().first_square_unchecked();

                if checker != victim
                    && (get_between_rays(checker, our_king) & dest.bitboard()).is_empty()
                {
                    return;
                }
            }

            let their_queen = Piece::new(PieceType::Queen, !color);
            let their_bishop_likes = 
                self.piece_bitboard(Piece::new(PieceType::Bishop, !color)) |
                self.piece_bitboard(their_queen);
            let their_rook_likes =
                self.piece_bitboard(Piece::new(PieceType::Rook, !color)) |
                self.piece_bitboard(their_queen);
            
            for piece in get_pawn_attacks(dest, !color) & pieces {
                // Simulate the en passant, doing a ray check first to avoid magic lookups.

                let blockers = blockers ^ victim.bitboard() ^ piece.bitboard() | dest.bitboard();
                let on_ray = !(get_bishop_rays(our_king) & their_bishop_likes).is_empty();
                if on_ray && !(get_bishop_attacks(our_king, blockers) & their_bishop_likes).is_empty() {
                    continue;
                };
                let on_ray = !(get_rook_rays(our_king) & their_rook_likes).is_empty();
                if on_ray && !(get_rook_attacks(our_king, blockers) & their_rook_likes).is_empty() {
                    continue;
                };

                callback(Move::new(piece, dest, MoveFlag::EnPassant));
            }
        }
    }

    #[inline(always)]
    fn add_knight_moves<
        const IN_CHECK: bool, T: GenType, F
    >(&self, mut callback: F)
    where F: FnMut(Move), {
        let color = self.side_to_move();
        let piece = Piece::new(PieceType::Knight, color);
        let pieces = self.piece_bitboard(piece);
        let pinned = self.pinned;
        let targets = self.target_squares::<IN_CHECK, T>();
        let their_pieces = self.color_bitboard(!color);

        for piece in pieces & !pinned {
            let to_squares = get_knight_attacks(piece) & targets;
            if T::CAPTURES {
                let capture_squares = to_squares & their_pieces;
                for to in capture_squares {
                    let flag = MoveFlag::Capture;

                    let mv = Move::new(piece, to, flag);
                    callback(mv);
                }
            }
            if T::QUIETS {
                let quiet_squares = to_squares & !their_pieces;
                for to in quiet_squares {
                    let flag = MoveFlag::Quiet;

                    let mv = Move::new(piece, to, flag);
                    callback(mv);
                }
            }
        }
    }
    #[inline]
    fn add_bishop_moves<
        const IN_CHECK: bool, T: GenType, F
    >(&self, mut callback: F)
    where F: FnMut(Move), {
        let color = self.side_to_move();
        let piece = Piece::new(PieceType::Bishop, color);
        let pieces = self.piece_bitboard(piece);
        let their_pieces = self.color_bitboard(!color);
        let our_king = self.king_square(color);
        let pinned = self.pinned;
        let blockers = self.occupancy();
        let targets = self.target_squares::<IN_CHECK, T>();

        // Generate for non-pinned pieces

        for piece in pieces & !pinned {
            let to_squares = get_bishop_attacks(piece, blockers) & targets;
            if T::CAPTURES {
                let capture_squares = to_squares & their_pieces;
                for to in capture_squares {
                    let flag = MoveFlag::Capture;

                    let mv = Move::new(piece, to, flag);
                    callback(mv);
                }
            }
            if T::QUIETS {
                let quiet_squares = to_squares & !their_pieces;
                for to in quiet_squares {
                    let flag = MoveFlag::Quiet;

                    let mv = Move::new(piece, to, flag);
                    callback(mv);
                }
            }
        }

        if !IN_CHECK {
            // Pinned piece can't move if in check
            for piece in pieces & pinned {
                let targets = targets & get_line_rays(our_king, piece);
                let to_squares = get_bishop_attacks(piece, blockers) & targets;

                if T::CAPTURES {
                    let capture_squares = to_squares & their_pieces;
                    for to in capture_squares {
                        let flag = MoveFlag::Capture;

                        let mv = Move::new(piece, to, flag);
                        callback(mv);
                    }
                }
                if T::QUIETS {
                    let quiet_squares = to_squares & !their_pieces;
                    for to in quiet_squares {
                        let flag = MoveFlag::Quiet;

                        let mv = Move::new(piece, to, flag);
                        callback(mv);
                    }
                }
            }
        }
    }
    #[inline]
    fn add_rook_moves<
        const IN_CHECK: bool, T: GenType, F
    >(&self, mut callback: F)
    where F: FnMut(Move), {
        let color = self.side_to_move();
        let piece = Piece::new(PieceType::Rook, color);
        let pieces = self.piece_bitboard(piece);
        let their_pieces = self.color_bitboard(!color);
        let our_king = self.king_square(color);
        let pinned = self.pinned;
        let blockers = self.occupancy();
        let targets = self.target_squares::<IN_CHECK, T>();

        // Generate for non-pinned pieces

        for piece in pieces & !pinned {
            let to_squares = get_rook_attacks(piece, blockers) & targets;
            if T::CAPTURES {
                let capture_squares = to_squares & their_pieces;
                for to in capture_squares {
                    let flag = MoveFlag::Capture;

                    let mv = Move::new(piece, to, flag);
                    callback(mv);
                }
            }
            if T::QUIETS {
                let quiet_squares = to_squares & !their_pieces;
                for to in quiet_squares {
                    let flag = MoveFlag::Quiet;

                    let mv = Move::new(piece, to, flag);
                    callback(mv);
                }
            }
        }

        if !IN_CHECK {
            // Pinned piece can't move if in check
            for piece in pieces & pinned {
                let targets = targets & get_line_rays(our_king, piece);
                let to_squares = get_rook_attacks(piece, blockers) & targets;

                if T::CAPTURES {
                    let capture_squares = to_squares & their_pieces;
                    for to in capture_squares {
                        let flag = MoveFlag::Capture;

                        let mv = Move::new(piece, to, flag);
                        callback(mv);
                    }
                }
                if T::QUIETS {
                    let quiet_squares = to_squares & !their_pieces;
                    for to in quiet_squares {
                        let flag = MoveFlag::Quiet;

                        let mv = Move::new(piece, to, flag);
                        callback(mv);
                    }
                }
            }
        }
    }
    #[inline]
    fn add_queen_moves<
        const IN_CHECK: bool, T: GenType, F
    >(&self, mut callback: F)
    where F: FnMut(Move), {
        let color = self.side_to_move();
        let piece = Piece::new(PieceType::Queen, color);
        let pieces = self.piece_bitboard(piece);
        let their_pieces = self.color_bitboard(!color);
        let our_king = self.king_square(color);
        let pinned = self.pinned;
        let blockers = self.occupancy();
        let targets = self.target_squares::<IN_CHECK, T>();

        // Generate for non-pinned pieces

        for piece in pieces & !pinned {
            let to_squares = get_queen_attacks(piece, blockers) & targets;
            if T::CAPTURES {
                let capture_squares = to_squares & their_pieces;
                for to in capture_squares {
                    let flag = MoveFlag::Capture;

                    let mv = Move::new(piece, to, flag);
                    callback(mv);
                }
            }
            if T::QUIETS {
                let quiet_squares = to_squares & !their_pieces;
                for to in quiet_squares {
                    let flag = MoveFlag::Quiet;

                    let mv = Move::new(piece, to, flag);
                    callback(mv);
                }
            }
        }

        if !IN_CHECK {
            // Pinned piece can't move if in check
            for piece in pieces & pinned {
                let targets = targets & get_line_rays(our_king, piece);
                let to_squares = get_queen_attacks(piece, blockers) & targets;

                if T::CAPTURES {
                    let capture_squares = to_squares & their_pieces;
                    for to in capture_squares {
                        let flag = MoveFlag::Capture;

                        let mv = Move::new(piece, to, flag);
                        callback(mv);
                    }
                }
                if T::QUIETS {
                    let quiet_squares = to_squares & !their_pieces;
                    for to in quiet_squares {
                        let flag = MoveFlag::Quiet;

                        let mv = Move::new(piece, to, flag);
                        callback(mv);
                    }
                }
            }
        }
    }

    #[inline(always)]
    fn is_king_safe(&self, square: Square) -> bool {
        let color = self.side_to_move();
        let blockers = self.occupancy() 
            ^ self.piece_bitboard(Piece::new(PieceType::King, color))
            | square.bitboard();
            if !(get_pawn_attacks(square, color)
            & self.piece_bitboard(Piece::new(PieceType::Pawn, !color))).is_empty() {
                return false;
            }
            if !(get_knight_attacks(square) 
            & self.piece_bitboard(Piece::new(PieceType::Knight, !color))).is_empty() {
                return false;
            }
            if !(get_bishop_attacks(square, blockers) & (
                self.piece_bitboard(Piece::new(PieceType::Bishop, !color))
                | self.piece_bitboard(Piece::new(PieceType::Queen, !color))
            )).is_empty() {
                return false;
            }
            if !(get_rook_attacks(square, blockers) & (
                self.piece_bitboard(Piece::new(PieceType::Rook, !color))
                | self.piece_bitboard(Piece::new(PieceType::Queen, !color))
            )).is_empty() {
                return false;
            }
            if !(get_king_attacks(square)
            & self.piece_bitboard(Piece::new(PieceType::King, !color))).is_empty() {
                return false
            }

        true
    }
    #[inline(always)]
    fn can_castle(&self, rook: File, king_dest: File) -> bool {
        let color = self.side_to_move();
        let backrank = Rank::First.from_perspective(color);
        let rook = Square::new(rook, backrank);
        let king = self.king_square(color);
        let king_dest = Square::new(king_dest, backrank);
        let blockers = self.occupancy() ^ king.bitboard() ^ rook.bitboard();
        let king_to_rook = get_between_rays(king, rook);
        let king_to_dest = get_between_rays(king, king_dest);

        let must_be_safe = king_to_dest | king_dest.bitboard();
        let must_be_empty = must_be_safe | king_to_rook;

        (blockers & must_be_empty).is_empty()
        && (must_be_safe.into_iter().all(|square| self.is_king_safe(square)))
    }
    #[inline]
    fn add_king_moves<
        const IN_CHECK: bool, T: GenType, F
    >(&self, mut callback: F)
    where F: FnMut(Move), {
        let color = self.side_to_move();
        let our_king = self.king_square(color);
        let their_pieces = self.color_bitboard(!color);

        let mut targets = Bitboard::EMPTY;
        if T::CAPTURES {
            targets |= their_pieces;
        }
        if T::QUIETS {
            targets |= !self.occupancy();
        }
        let to_squares = get_king_attacks(our_king) & targets;

        if T::CAPTURES {
            let capture_squares = to_squares & their_pieces;

            for to in capture_squares {
                if self.is_king_safe(to) {
                    callback(Move::new(our_king, to, MoveFlag::Capture))
                }
            }
        }
        if T::QUIETS {
            let quiet_squares = to_squares & !their_pieces;

            for to in quiet_squares {
                if self.is_king_safe(to) {
                    callback(Move::new(our_king, to, MoveFlag::Quiet))
                }
            }
        }

        let rights = self.castling_rights().color_rights(color);
        if T::QUIETS && !IN_CHECK && rights.any() {
            let back_rank = Rank::First.from_perspective(color);
            if rights.kingside {
                let rook = File::H;
                let king_dest = File::G;
                if self.can_castle(rook, king_dest) {
                    callback(Move::new(
                        our_king,
                        Square::new(king_dest, back_rank), 
                        MoveFlag::KingCastle,
                    ));
                }
            }
            if rights.queenside {
                let rook = File::A;
                let king_dest = File::C;
                if self.can_castle(rook, king_dest) {
                    callback(Move::new(
                        our_king,
                        Square::new(king_dest, back_rank), 
                        MoveFlag::QueenCastle,
                    ));
                }
            }
        }
    }

    fn add_all_moves<
        const IN_CHECK: bool, T: GenType, F
    >(&self, mut callback: F)
    where F: FnMut(Move), {
        self.add_pawn_moves::<IN_CHECK, T, _>(&mut callback);
        self.add_knight_moves::<IN_CHECK, T, _>(&mut callback);
        self.add_bishop_moves::<IN_CHECK, T, _>(&mut callback);
        self.add_rook_moves::<IN_CHECK, T, _>(&mut callback);
        self.add_queen_moves::<IN_CHECK, T, _>(&mut callback);
        self.add_king_moves::<IN_CHECK, T, _>(&mut callback);
    }

    /// Generate legal moves with a [GenType] into a Movelist
    pub fn generate_moves<
        T: GenType
    >(&self, mut callback: impl FnMut(Move)) {

        match self.checkers().len() {
            0 => self.add_all_moves::<false, T, _>(&mut callback),
            1 => self.add_all_moves::<true, T, _>(&mut callback),
            2 => self.add_king_moves::<true, T, _>(&mut callback),
            _ => unreachable!("more than 2 checkers")
        }
    }



    /// Check that a move is legal for a certain position.
    pub fn is_legal(&self, mv: Move) -> bool {
        todo!();
    }
}
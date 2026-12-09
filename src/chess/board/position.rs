use std::fmt;
use std::str::FromStr;
use crate::chess::*;
use crate::chess::movegen::{get_between_rays, get_bishop_rays, get_knight_attacks, get_pawn_attacks, get_rook_rays};

const WHITE_KINGSIDE: u8 = 0b0001;
const WHITE_QUEENSIDE: u8 = 0b0010;
const BLACK_KINGSIDE: u8 = 0b0100;
const BLACK_QUEENSIDE: u8 = 0b1000;

const CASTLING_MASKS: [u8; 64] = [
    0b0111, 0b1111, 0b1111, 0b1111, 0b0011, 0b1111, 0b1111, 0b1011, 0b1111, 0b1111, 0b1111, 0b1111,
    0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111,
    0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111,
    0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111,
    0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1111, 0b1101, 0b1111, 0b1111, 0b1111,
    0b1100, 0b1111, 0b1111, 0b1110,
];

/// A small struct to hold a board's castling rights.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CastlingRights(pub u8);

impl CastlingRights {
    /// Create new castling rights
    #[inline(always)]
    pub const fn new(
        white_kingside: bool,
        white_queenside: bool,
        black_kingside: bool,
        black_queenside: bool,
    ) -> Self {
        let mut inner: u8 = 0;
        if white_kingside {
            inner |= WHITE_KINGSIDE
        };
        if white_queenside {
            inner |= WHITE_QUEENSIDE
        };
        if black_kingside {
            inner |= BLACK_KINGSIDE
        };
        if black_queenside {
            inner |= BLACK_QUEENSIDE
        };

        Self(inner)
    }
    /// Update castling rights
    #[inline(always)]
    pub const fn update(&mut self, from: Square, to: Square) {
        self.0 &= CASTLING_MASKS[from as usize];
        self.0 &= CASTLING_MASKS[to as usize];
    }
    /// Get the white kingside castling rights
    #[inline(always)]
    pub const fn white_kingside(&self) -> bool {
        self.0 & WHITE_KINGSIDE != 0
    }

    /// Get the white queenside castling rights
    #[inline(always)]
    pub const fn white_queenside(&self) -> bool {
        self.0 & WHITE_QUEENSIDE != 0
    }

    /// Get the black kingside castling rights
    #[inline(always)]
    pub const fn black_kingside(&self) -> bool {
        self.0 & BLACK_KINGSIDE != 0
    }

    /// Get the black queenside castling rights
    #[inline(always)]
    pub const fn black_queenside(&self) -> bool {
        self.0 & BLACK_QUEENSIDE != 0
    }

    /// Get if there are any castling rights at all
    #[inline(always)]
    pub const fn any(&self) -> bool {
        self.0 != 0
    }

    /// Get the castling rights of the selected color
    #[inline(always)]
    pub const fn color_rights(&self, color: Color) -> ColorRights {
        let kingside = (self.0 >> (color as u8 * 2) & 0b0001) != 0;
        let queenside = (self.0 >> (color as u8 * 2) & 0b0010) != 0;
        ColorRights { kingside, queenside }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ColorRights {
    pub kingside: bool,
    pub queenside: bool,
}

impl ColorRights {
    pub fn any(&self) -> bool {
        self.kingside || self.queenside
    }
}

#[derive(Debug)]
pub struct ZobristConstants {
    pieces: [[u64; 64]; 12],
    en_passant: [u64; 8],
    castle_rights: [u64; 16],
    black_to_move: u64
}

const ZOBRIST: ZobristConstants = {
    // Simple Pcg64Mcg impl
    let mut state = 0x7369787465656E2062797465206E756Du128 | 1;
    macro_rules! rand {
        () => {{
            state = state.wrapping_mul(0x2360ED051FC65DA44385DF649FCCF645);
            let rot = (state >> 122) as u32;
            let xsl = (state >> 64) as u64 ^ state as u64;
            xsl.rotate_right(rot)
        }};
    }

    macro_rules! fill_array {
        ($array:ident: $expr:expr) => {{
            let mut i = 0;
            while i < $array.len() {
                $array[i] = $expr;
                i += 1;
            }
        }};
    }

    let mut en_passant = [0; 8];
    fill_array!(en_passant: rand!());

    let mut castle_rights = [0; 16];
    fill_array!(castle_rights: rand!());

    let mut pieces = [[0; 64]; 12];
    fill_array!(pieces: {
        let mut squares = [0; 64];
        fill_array!(squares: rand!());
        squares
    });

    let black_to_move = rand!();

    ZobristConstants {
        pieces,
        en_passant,
        black_to_move,
        castle_rights,
    }
};

/// The irreversible board state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    // Bitboard for each PieceType and Color.
    pub pieces: [Bitboard; 12],
    pub colors: [Bitboard; 2],

    // Bitboard to hold colors.
    pub occupancy: Bitboard,

    /*
    An array that holds the same information as the bitboards.
    It is technically redundant information, but is faster to index in some cases
    */
    pub mailbox: [Option<Piece>; 64],

    // The color of the player who will play the next turn.
    pub side_to_move: Color,

    // Holds kingside + queenside castling rights for both players.
    pub castling_rights: CastlingRights,

    // The square behind a pawn if it were pushed two squares in the last move.
    pub en_passant: Option<File>,

    // The incrementally updated hash.
    pub hash: u64,

    // A bitboard of the pieces checking the king.
    pub checkers: Bitboard,

    // A bitboard of pinned pieces
    pub pinned: Bitboard,

    // The amount moves since the last capture or pawn move.
    pub halfmove_clock: u8,
}

// Compile time check to ensure that the position is the expected size
const _: () = assert!(std::mem::size_of::<Position>() == 216);

impl fmt::Display for Position {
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

impl FromStr for Position {
    type Err = FenParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut pos = Position::EMPTY;

        let mut fields = s.split_whitespace();

        let position_field = fields.next().ok_or(FenParseError::MissingField)?;
        let side_to_move_field = fields.next().ok_or(FenParseError::MissingField)?;
        let castling_rights_field = fields.next().ok_or(FenParseError::MissingField)?;
        let ep_square_field = fields.next().ok_or(FenParseError::MissingField)?;
        let halfmove_field = fields.next().ok_or(FenParseError::MissingField)?;

        let mut current_piece_idx = 0;

        for char in position_field.chars() {
            if let Ok(piece) = Piece::try_from(char) {
                let sq = Square::ALL[current_piece_idx];

                pos.xor_square(piece, sq);

                current_piece_idx += 1;
            } else if let Some(digit) = char.to_digit(9) {
                current_piece_idx += digit as usize;
            }
        }

        let side_to_move = side_to_move_field
            .parse::<Color>()
            .map_err(|_| FenParseError::InvalidSideToMove)?;

        if pos.side_to_move != side_to_move {
            pos.toggle_side_to_move();
        }

        let castling_rights = CastlingRights::new(
            castling_rights_field.contains('K'),
            castling_rights_field.contains('Q'),
            castling_rights_field.contains('k'),
            castling_rights_field.contains('q'),
        );

        pos.set_castling_rights(castling_rights);

        let ep_file = match ep_square_field {
            "-" => None,
            _ => Some(
                ep_square_field
                    .parse::<Square>()
                    .map_err(|_| FenParseError::InvalidEpSquare)?.file(),
            ),
        };

        pos.set_en_passant(ep_file);

        pos.halfmove_clock = halfmove_field
            .parse::<u8>()
            .map_err(|_| FenParseError::InvalidHalfmoves)?;

        pos.update_checkers_and_pinned();

        Ok(pos)
    }
}

impl Position {

    pub const EMPTY: Self = Self {
            pieces: [Bitboard::EMPTY; 12],
            colors: [Bitboard::EMPTY; 2],
            mailbox: [None; 64],
            occupancy: Bitboard::EMPTY,
            side_to_move: Color::White,
            castling_rights: CastlingRights::new(
                false,
                false,
                false,
                false
            ),
            en_passant: None,
            hash: ZOBRIST.castle_rights[0],
            checkers: Bitboard::EMPTY,
            pinned: Bitboard::EMPTY,
            halfmove_clock: 0,
        };
    

    /// Check whether this zobrist state is equal to another.
    #[inline(always)]
    pub fn is_equal(&self, other: &Self) -> bool {
        self.pieces == other.pieces
            && self.colors == other.colors
            && self.side_to_move == other.side_to_move
            && self.castling_rights == other.castling_rights
            && self.en_passant == other.en_passant
    }

    /// Run the XOR operation on relevant bb, updating hash and mailbox.
    #[inline(always)]
    pub fn xor_square(&mut self, piece: Piece, square: Square) {
        // debug check, no release overhead.
        debug_assert!(
            self.mailbox[square as usize].is_none() || self.mailbox[square as usize] == Some(piece),
            "xor_square mismatch at {:?}: mailbox had {:?}, tried to xor {:?}",
            square,
            self.mailbox[square as usize],
            piece
        );

        let square_bb = square.bitboard();
        self.pieces[piece as usize] ^= square_bb;
        self.colors[piece.color() as usize] ^= square_bb;
        self.occupancy ^= square_bb;

        let slot = &mut self.mailbox[square as usize];
        *slot = slot.xor(Some(piece));

        self.hash ^= ZOBRIST.pieces[piece as usize][square as usize];
    }

    /// Update the castling right, updating hash.
    #[inline(always)]
    pub fn update_castling_rights(&mut self, from: Square, to: Square) {
        let prev = self.castling_rights.0;
        self.castling_rights.update(from, to);
        
        self.hash ^= ZOBRIST.castle_rights[prev as usize];
        self.hash ^= ZOBRIST.castle_rights[self.castling_rights.0 as usize];
    }

    /// Set the castling right
    #[inline(always)]
    pub fn set_castling_rights(&mut self, rights: CastlingRights) {
        let prev = self.castling_rights.0;
        self.castling_rights = rights;


        self.hash ^= ZOBRIST.castle_rights[prev as usize];
        self.hash ^= ZOBRIST.castle_rights[self.castling_rights.0 as usize];
    }

    /// Set en passant value.
    #[inline(always)]
    pub fn set_en_passant(&mut self, new_en_passant: Option<File>) {
        if let Some(file) = core::mem::replace(&mut self.en_passant, new_en_passant) {
            self.hash ^= ZOBRIST.en_passant[file as usize];
        }

        if let Some(file) = self.en_passant {
            self.hash ^= ZOBRIST.en_passant[file as usize];
        }
    }

    #[inline(always)]
    pub fn toggle_side_to_move(&mut self) {
        self.side_to_move = !self.side_to_move;
        self.hash ^= ZOBRIST.black_to_move
    }

    #[inline(always)]
    pub fn compute_full_hash(&self) -> u64 {
        let mut hash = 0;

        for sq in self.occupancy {
            let piece = self.mailbox[sq as usize].expect("sq in occupancy but not in mailbox");
            hash ^= ZOBRIST.pieces[piece as usize][sq as usize];
        }

        if let Some(en_passant) = self.en_passant {
            hash ^= ZOBRIST.en_passant[en_passant as usize];
        }

        hash ^= ZOBRIST.castle_rights[self.castling_rights.0 as usize];

        if self.side_to_move == Color::Black {
            hash ^= ZOBRIST.black_to_move;
        }

        hash
    }

    #[inline(always)]
    pub const fn piece_on(&self, sq: Square) -> Option<Piece> {
        self.mailbox[sq as usize]
    }

    #[inline(always)]
    pub const fn king_square(&self, color: Color) -> Square {
        unsafe {
            std::mem::transmute(
                self.pieces[color as usize * 6 + 5]
                    .0
                    .trailing_zeros() as u8,
            )
        }
    }


    /// Get the [Bitboard] of a [Color].
    #[inline(always)]
    pub const fn colors(&self, color: Color) -> Bitboard {
        self.colors[color as usize]
    }

    /// Get the [Bitboard] of a [Piece].
    #[inline(always)]
    pub const fn pieces(&self, piece: Piece) -> Bitboard {
        self.pieces[piece as usize]
    }

    /// Same as `pieces()`, but called directly by color and piece type rather than constructing new piece
    /// Wraps pieces & colored pieces
    #[inline(always)]
    pub const fn colored_pieces(&self, color: Color, piece_type: PieceType) -> Bitboard {
        Bitboard( self.pieces_of_type(piece_type).0 & self.colors(color).0 )
    }

    #[inline(always)]
    pub const fn pieces_of_type(&self, piece_type: PieceType) -> Bitboard {
        let idx = piece_type as usize;
        Bitboard(self.pieces[idx].0 | self.pieces[idx * 2].0)
    }

    #[inline(always)]
    fn update_checkers_and_pinned(&mut self) {
        self.checkers = Bitboard::EMPTY;
        self.pinned = Bitboard::EMPTY;

        let their_color = !self.side_to_move;

        let our_king = self.king_square(!their_color);
        let their_attackers = (get_bishop_rays(our_king)
            & (self.pieces(Piece::new(PieceType::Bishop, their_color))
            | self.pieces(Piece::new(PieceType::Queen, their_color))))
            | (get_rook_rays(our_king)
            & (self.pieces(Piece::new(PieceType::Rook, their_color))
            | self.pieces(Piece::new(PieceType::Queen, their_color))));

        for square in their_attackers {
            let between = get_between_rays(square, our_king) & self.occupancy;

            match between.0.count_ones() {
                0 => self.checkers |= square.bitboard(),
                1 => self.pinned |= between,
                _ => {}
            }
        }

        self.checkers |= get_pawn_attacks(our_king, !their_color) & self.pieces(Piece::new(PieceType::Pawn, their_color));
        self.checkers |= get_knight_attacks(our_king) & self.pieces(Piece::new(PieceType::Knight, their_color));
    }
    pub fn make_move(&mut self, mv: Move) {

        let from = mv.from();
        let to = mv.to();
        let flag = mv.flag();
        let color = self.side_to_move;
        let moved = self
            .piece_on(from)
            .expect("No piece on move's from square.");
        let captured = self.piece_on(to);

        // Default to none, but can be reset by double pawn push.
        let mut new_en_passant: Option<File> = None;
        // Remove the piece at from square
        self.xor_square(moved, from);

        if mv.is_capture() {
            if flag == MoveFlag::EnPassant {
                // Remove enemy pawn
                let ep_file = self.en_passant.unwrap();
                let ep_square = Square::new(ep_file, Rank::Fifth.from_perspective(color));
                let victim_pawn = Piece::new(PieceType::Pawn, !color);
                self.xor_square(victim_pawn, ep_square);
            } else {
                // Remove captured piece
                let victim = captured.unwrap();
                self.xor_square(victim, to);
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

                    self.xor_square(rook, Square::H1.from_perspective(color));
                    self.xor_square(rook, Square::F1.from_perspective(color));

                } else if flag == MoveFlag::QueenCastle {
                    let rook = Piece::new(PieceType::Rook, color);

                    self.xor_square(rook, Square::A1.from_perspective(color));
                    self.xor_square(rook, Square::D1.from_perspective(color));
                }
            }
        }

        if mv.is_promotion() {
            let promo = Piece::new(mv.promotion_piece(), color);
            self.xor_square(promo, to);
        } else {
            // Only set new square once we know it's not promo
            self.xor_square(moved, to);
        }

        // Update en passant
        self.set_en_passant(new_en_passant);
        // Update turn
        self.toggle_side_to_move();
        // Update castling rights
        self.update_castling_rights(from, to);
        // Update checkers (crucially after updating side to move!)
        self.update_checkers_and_pinned();
        // Increment fullmove clock if black (branchless)
        debug_assert_eq!(
            self.hash,
            self.compute_full_hash(),
            "Hash mismatch AFTER make_move({})",
            mv
        );
    }

    /// Attempt to make a null move, returning true if successful.
    pub fn try_null_move(&mut self) -> bool {
        if !self.checkers.is_empty() {
            return false;
        }

        self.halfmove_clock += 1;
        self.toggle_side_to_move();
        self.set_en_passant(None);
        self.update_checkers_and_pinned();
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_matches_fen() {
        let moves = [
            Move::new(Square::E2, Square::E4, MoveFlag::DoublePawn),
            Move::new(Square::E7, Square::E5, MoveFlag::DoublePawn),
            Move::new(Square::G1, Square::F3, MoveFlag::Quiet),
            Move::new(Square::B8, Square::C6, MoveFlag::Quiet),
            Move::new(Square::F1, Square::C4, MoveFlag::Quiet),
            Move::new(Square::G8, Square::F6, MoveFlag::Quiet),
            Move::new(Square::E1, Square::G1, MoveFlag::KingCastle),
            Move::new(Square::F6, Square::E4, MoveFlag::Capture),
        ];
        let fen_after_move = [
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2",
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2",
            "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3",
            "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3",
            "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4",
            "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQ1RK1 b kq - 5 4",
            "r1bqkb1r/pppp1ppp/2n5/4p3/2B1n3/5N2/PPPP1PPP/RNBQ1RK1 w kq - 0 5",
        ];
        let mut m_board = Board::default();
        for (mv, fen) in moves.into_iter().zip(fen_after_move.into_iter()) {
            m_board.make_move(mv);
            let f_board = Board::from_fen(fen).unwrap();

            assert_eq!(m_board.hash(), f_board.hash());
        }
    }

}
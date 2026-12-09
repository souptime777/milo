use crate::chess::{*};

use std::str::FromStr;

#[derive(Debug)]
pub enum FenParseError {
    InvalidPosition,
    InvalidSideToMove,
    InvalidCastlingRights,
    InvalidEpSquare,
    InvalidHalfmoves,
    InvalidFullmoves,
    MissingField,
}

impl FromStr for Board {
    type Err = FenParseError;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let pos = Position::from_str(s)?;

        let mut fields = s.split_whitespace();
            
        let fullmove_field = fields
            .nth(5)
            .ok_or(FenParseError::MissingField)?
            .parse()
            .map_err(|_| FenParseError::InvalidFullmoves)?;

        let mut board = Self::from(pos);
        board.fullmove_clock = fullmove_field;
            
        Ok(board)
    }
    
    
}

impl Board {
    /// Parse a fen string from a board.
    /// It wraps the implementation of the [FromStr] trait.
    #[inline(always)]
    pub fn from_fen(fen: &str) -> Result<Board, FenParseError> {
        fen.parse::<Self>()
    }
    /// Create a fen string from the board.
    ///
    /// # Examples
    /// ```
    /// use milo_core::Board;
    ///
    /// let initial_fen = "K7/Q1R2R2/2R2R2/8/1P4P1/1kP2P2/3PP3/7Q w - - 0 1";
    /// let board = Board::from_fen(initial_fen).unwrap();
    ///
    /// assert_eq!(board.to_fen(), initial_fen);
    /// ```
    #[inline(always)]
    pub fn to_fen(&self) -> String {
        let mut fen = String::new();
        for rank in Rank::ALL {
            let mut consecutive_empty_squares: u32 = 0; // Counter for the numbers in fen string

            for file in File::ALL {
                let square = Square::new(file, rank);

                if let Some(piece) = self.piece_on(square) {
                    if consecutive_empty_squares != 0 {
                        fen.push(
                            char::from_digit(consecutive_empty_squares, 10).expect("Invalid digit"),
                        );
                        consecutive_empty_squares = 0;
                    }

                    fen.push(char::from(piece));
                } else {
                    consecutive_empty_squares += 1;
                }
            }

            if consecutive_empty_squares != 0 {
                fen.push(char::from_digit(consecutive_empty_squares, 10).expect("Invalid digit"));
            }

            if rank != Rank::First {
                fen.push('/');
            }
        }

        fen.push(' '); // Space separator
        fen.push(char::from(self.side_to_move())); // Side to move
        fen.push(' '); // Space separator

        // Castling rights
        if self.castling_rights().white_kingside()
            || self.castling_rights().white_queenside()
            || self.castling_rights().black_kingside()
            || self.castling_rights().black_queenside()
        {
            if self.castling_rights().white_kingside() {
                fen.push('K')
            }
            if self.castling_rights().white_queenside() {
                fen.push('Q')
            }
            if self.castling_rights().black_kingside() {
                fen.push('k')
            }
            if self.castling_rights().black_queenside() {
                fen.push('q')
            }
        } else {
            fen.push('-')
        }

        fen.push(' '); // Space separator



        let ep_square = match self.en_passant() {
            Some(file) => &Square::new(file, Rank::Sixth.from_perspective(self.side_to_move())).to_string(),
            None => "-",
        };

        fen.push_str(ep_square); // En passant square
        fen.push(' '); // Space separator
        fen.push_str(&self.halfmove_clock().to_string()); // Halfmoves
        fen.push(' '); // Space separator
        fen.push_str(&self.fullmove_clock().to_string()); // Fullmoves

        fen
    }
}

use milo_core::*;
pub const PIECE_VALUES: [i16; 6] = [
    100,
    270,
    300,
    500,
    900,
    0,
];
pub fn evaluate(board: &Board) -> i16 {
    let mut eval: i16 = 0;
    let us = board.side_to_move();

    for color in Color::ALL {
        let sign = (color == us) as i16 * 2 - 1;
        for piece_type in PieceType::ALL {
            let piece = Piece::new(piece_type, color);

            eval += board.piece_bitboard(piece).len() as i16 * sign * PIECE_VALUES[piece_type as usize];
        }
    }
    eval
}
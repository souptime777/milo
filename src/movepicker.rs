use milo_core::{Board, GenType, Move, MoveList, PieceType};
use milo_core::movegen::ScoredMove;

pub trait MovePicker<'a> {
    fn next(&mut self) -> Option<Move>;
}

const MVV_LVA_VALUES: [i32; 6] = [
    100,
    270,
    300,
    500,
    900,
    0,
];

#[derive(Debug, PartialEq, Ord, PartialOrd, Eq)]
enum SearchMovePickerStage {
    TranspositionTableMove,
    GoodCaptures,
    Quiets,
    BadCaptures,
}

pub struct Captures;
impl GenType for Captures {
    const QUIETS: bool = false;
    const CAPTURES: bool = true;
    const ALWAYS_INCLUDE_PROMO: bool = true;
    const QUEEN_PROMO: bool = true;
    const UNDER_PROMO: bool = false;
}

pub struct Quiets;
impl GenType for Quiets {
    const QUIETS: bool = true;
    const CAPTURES: bool = false;
    const ALWAYS_INCLUDE_PROMO: bool = false;
    const QUEEN_PROMO: bool = false;
    const UNDER_PROMO: bool = true;
}

pub struct SearchMovePicker<'a> {
    board: &'a Board,
    stage: SearchMovePickerStage,
    buffer: MoveList,
    bad_captures: MoveList,
    tt_mv: Option<Move>,
}

impl<'a> MovePicker<'a> for SearchMovePicker<'a> {
    fn next(&mut self) -> Option<Move> {
        if self.stage == SearchMovePickerStage::TranspositionTableMove {
            self.stage = SearchMovePickerStage::GoodCaptures;

            // TODO: Verify ttable move legality
            if let Some(tt_mv) = self.tt_mv {
                return Some(tt_mv);
            }
        }
        if self.stage == SearchMovePickerStage::GoodCaptures {
            if let Some(mv) = self.buffer.pop_best() {
                return Some(mv);
            } else {
                self.board.generate_moves::<Quiets>(|mv| {
                    // Exit early if we hit the ttable move
                    if Some(mv) == self.tt_mv {
                        return
                    }
                    let value = 0; // TODO: Use history to score quiets.

                    self.buffer.push(ScoredMove::new(mv, value));
                });
                self.stage = SearchMovePickerStage::Quiets;
            }
        }
        if self.stage == SearchMovePickerStage::Quiets {
            // Will be scored later, so we use pop best to account for future performance
            if let Some(mv) = self.buffer.pop_best() {
                return Some(mv);
            } else {
                self.stage = SearchMovePickerStage::BadCaptures;
            }
        }
        if self.stage == SearchMovePickerStage::BadCaptures {
            // Here, we save our resources, as we will rarely reach this point, and generally all sacrifices are bad.
            return self.bad_captures.pop_move();
        }
        None
    }
}

impl<'a> SearchMovePicker<'a> {
    pub fn new(board: &'a Board, tt_mv: Option<Move>) -> Self {

        let mut buffer = MoveList::new();
        let mut bad_captures = MoveList::new();

        // MVV-LVA, with promo priority
        board.generate_moves::<Captures>(|mv| {
            // Exit early if we hit the ttable move
            if Some(mv) == tt_mv {
                return
            }
            let attacker = MVV_LVA_VALUES[board.piece_on(mv.from()).unwrap().piece_type() as usize];
            // If to square is empty then it's either en passant, or promo which would take priority anyway.
            let victim = MVV_LVA_VALUES[board.piece_on(mv.to()).map_or(PieceType::Pawn, |p| p.piece_type()) as usize];

            let promo = (mv.is_promotion() as i32) * 1000; // Add priority to promotion
            let score = promo + victim - attacker;

            let scored_mv = ScoredMove::new(mv, score);
            if score >= 0 {
                buffer.push(scored_mv);
            } else {
                bad_captures.push(scored_mv);
            }
        });

        Self {
            board,
            stage: SearchMovePickerStage::TranspositionTableMove,
            buffer,
            bad_captures,
            tt_mv,
        }
    }
}

pub struct QuiesceMovePicker {
    buffer: MoveList,
}

impl<'a> MovePicker<'a> for QuiesceMovePicker {
    #[inline(always)]
    fn next(&mut self) -> Option<Move> {
        self.buffer.pop_best()
    }
}

impl<'a> QuiesceMovePicker {
    pub fn new(board: &Board) -> Self {
        let mut buffer = MoveList::new();

        // MVV-LVA, generate only captures.
        board.generate_moves::<Captures>(|mv| {
            let attacker = MVV_LVA_VALUES[board.piece_on(mv.from()).unwrap().piece_type() as usize];
            // If to square is empty then it's either en passant, or promo which would take priority anyway.
            let victim = MVV_LVA_VALUES[board.piece_on(mv.to()).map_or(PieceType::Pawn, |p| p.piece_type()) as usize];

            let promo = (mv.is_promotion() as i32) * mv.promotion_piece() as i32; // Add priority to promotion.
            let score = promo + victim - attacker;

            let scored_mv = ScoredMove::new(mv, score);
            buffer.push(scored_mv);
        });

        Self { buffer }
    }
}
use crate::chess::{Board, GenType, Move, MoveList, PieceType, Position};
use crate::chess::movegen::ScoredMove;
use crate::config::parameters::MVVLVA_BADNESS_THRESHOLD;

const MVV_LVA_VALUES: [i16; 6] = [
    100,
    270,
    300,
    500,
    900,
    0,
];

#[derive(Debug, PartialEq, Ord, PartialOrd, Eq)]
enum Stage {
    TranspositionTableMove,
    CaptureGeneration,
    GoodCaptures,
    Quiets,
    BadCaptures,
    Quiesce, // Separate flag, only for quiesce version.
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

pub struct MovePicker {
    pos: Position,
    stage: Stage,
    buffer: MoveList,
    bad_captures: MoveList,
    tt_mv: Option<Move>,
}

impl MovePicker {
    pub fn new(board: & Board, tt_mv: Option<Move>) -> Self {

        Self {
            pos: *board.position(),
            stage: Stage::TranspositionTableMove,
            buffer: MoveList::new(),
            bad_captures: MoveList::new(),
            tt_mv,
        }
    }

    pub fn new_quiesce(board: &Board) -> Self {
        let mut buffer = MoveList::new();

        // MVV-LVA, generate only captures.
        board.generate_moves::<Captures>(|mv| {
            let attacker = MVV_LVA_VALUES[board.piece_on(mv.from()).unwrap().piece_type() as usize];
            // If to square is empty then it's either en passant, or promo which would take priority anyway.
            let victim = MVV_LVA_VALUES[board.piece_on(mv.to()).map_or(PieceType::Pawn, |p| p.piece_type()) as usize];

            let promo = (mv.is_promotion() as i16) * 1000; // Add priority to promotion
            let score = promo + victim - attacker;

            if score > MVVLVA_BADNESS_THRESHOLD {
                let scored_mv = ScoredMove::new(mv, score);
                buffer.push(scored_mv);
            }
        });

        Self {
            pos: *board.position(),
            buffer,
            bad_captures: MoveList::new(),
            stage: Stage::Quiesce,
            tt_mv: None,
        }
    }

    pub fn next(&mut self) -> Option<Move> {
        if self.stage == Stage::Quiesce {
            return self.buffer.pop_best();
        }
        if self.stage == Stage::TranspositionTableMove {
            self.stage = Stage::CaptureGeneration;

            // TODO: Verify ttable move legality
            if let Some(tt_mv) = self.tt_mv {
                return Some(tt_mv);
            }
        }
        if self.stage == Stage::CaptureGeneration {
            // MVV-LVA, with promo priority
            self.pos.generate_moves::<Captures>(|mv| {
                // Exit early if we hit the ttable move
                if Some(mv) == self.tt_mv {
                    return
                }
                let attacker = MVV_LVA_VALUES[self.pos.piece_on(mv.from()).unwrap().piece_type() as usize];
                // If to square is empty then it's either en passant, or promo which would take priority anyway.
                let victim = MVV_LVA_VALUES[self.pos.piece_on(mv.to()).map_or(PieceType::Pawn, |p| p.piece_type()) as usize];

                let promo = (mv.is_promotion() as i16) * 1000; // Add priority to promotion
                let score = promo + victim - attacker;

                let scored_mv = ScoredMove::new(mv, score);
                if score >= MVVLVA_BADNESS_THRESHOLD {
                    self.buffer.push(scored_mv);
                } else {
                    self.bad_captures.push(scored_mv);
                }
            });
            self.stage = Stage::GoodCaptures;
        }
        if self.stage == Stage::GoodCaptures {
            if let Some(mv) = self.buffer.pop_best() {
                return Some(mv);
            } else {
                self.pos.generate_moves::<Quiets>(|mv| {
                    // Exit early if we hit the ttable move
                    if Some(mv) == self.tt_mv {
                        return
                    }
                    let value = 0; // TODO: Use history to score quiets.

                    self.buffer.push(ScoredMove::new(mv, value));
                });
                self.stage = Stage::Quiets;
            }
        }
        if self.stage == Stage::Quiets {
            // Will be scored later, so we use pop best to account for future performance
            if let Some(mv) = self.buffer.pop_best() {
                return Some(mv);
            } else {
                self.stage = Stage::BadCaptures;
            }
        }
        if self.stage == Stage::BadCaptures {
            // Here, we save our resources, as we will rarely reach this point, and generally all sacrifices are bad.
            return self.bad_captures.pop_move();
        }
        None
    }

}
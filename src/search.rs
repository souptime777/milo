use std::sync::atomic::Ordering;
use std::time::Instant;
use milo_core::{
    config::{
        MAX_SEARCH_PLIES,
        MATE_SCORE,
        INF,
    },
    Board,
    Move,
    MoveList,
    movegen::gen_type::All
    };

use milo_core::uci::{UciInfo, UciScore};
use crate::{
    movepicker::{
        MovePicker,
    },

    evaluation::evaluate,
    thread_data::ThreadData,
};

pub fn iterative_deepening(td: &mut ThreadData, target_depth: u8) -> (Option<Move>, i16) {
    debug_assert!(target_depth <= MAX_SEARCH_PLIES);

    let root_board = td.pos.board().clone();

    let mut moves = MoveList::new();
    root_board.generate_moves::<All>(|mv| moves.push_move(mv));

    // Checkmate or stalemate
    if moves.len() == 0 {
        return if root_board.in_check() {
            (None, -MATE_SCORE)
        } else {
            (None, 0)
        }
    }

    let start = Instant::now();

    for depth in 1..=target_depth {
        let mut alpha = -INF;

        for (i, s_mv) in moves.iter_mut().enumerate() {
            let mut board = root_board.clone();
            let mv = s_mv.mv;
            board.make_move(mv);

            let score = if i == 0 {
                -search::<true>(td, &board, -INF, -alpha, depth - 1, 1)
            } else {
                // Null window
                let mut score = -search::<false>(td, &board, -alpha - 1, -alpha, depth, 1);

                // If score raised alpha, research.
                if score > alpha {
                    score = -search::<true>(td, &board, -INF, -alpha, depth - 1, 1);
                }
                score
            };

            alpha = alpha.max(score);
            s_mv.score = score;

        }

        moves.sort();

        td.node_counter.flush();

        if td.sd.print_uci_info {
            let nodes = td.sd.nodes.load(Ordering::Acquire);
            let elapsed = start.elapsed();

            let info = UciInfo::new()
                .depth(depth)
                .nodes(td.sd.nodes.load(Ordering::Acquire))
                .score(UciScore::new(moves[0].score))
                .currmove(moves[0].mv)
                .time(elapsed)
                .nps(((nodes as f64) / elapsed.as_secs_f64()) as u64);
            println!("{}", info);
        }

    }
    (Some(moves[0].mv), moves[0].score)
}

pub fn search<
    const IS_PV: bool,
>(
    td: &mut ThreadData,
    board: &Board,
    mut alpha: i16,
    beta: i16,
    mut depth: u8,
    ply: u8,
) -> i16 {

    td.node_counter.increment();

    if depth == 0 {
        if td.pos.board().in_check() {
            depth = 1; // Check extension at depth == 0
        } else {
            return quiesce(td, &board, alpha, beta, ply);
        }
    }
    if ply >= MAX_SEARCH_PLIES {
        return evaluate(board);
    }

    let mut picker = MovePicker::new(td.pos.board(), None);

    // First move
    let mut best_score = if let Some(first_mv) = picker.next() {
        let mut board = board.clone();
        board.make_move(first_mv);

        // search with current window
        let score = -search::<IS_PV>(td, &board, -beta, -alpha, depth - 1, ply + 1);

        if score >= beta {
            return score;
        }
        if score > alpha {
            alpha = score;
        }

        score
    } else {
        // Terminal state (check or stalemate)
        return if board.in_check() {
            -MATE_SCORE + (ply as i16) // Prefer faster mates
        } else {
            0 // Stalemate
        }
    };

    // Subsequent moves (non pv)
    while let Some(mv) = picker.next() {
        let mut board = board.clone();
        board.make_move(mv);

        // Search with 0 width window
        let mut score = -search::<false>(td, &board, -alpha - 1, -alpha, depth - 1, ply + 1);

        // Research with full window if it beat alpha and we are in a PV node
        if IS_PV && score > alpha && score < beta{
            score = -search::<true>(td, &board, -beta, -alpha, depth - 1, ply + 1);
        }

        if score >= beta {
            return score;
        }
        alpha = alpha.max(score);
        best_score = best_score.max(score);

    }
    best_score
}

pub fn quiesce(
    ts: &mut ThreadData,
    board: &Board,
    mut alpha: i16,
    beta: i16,
    ply: u8,
) -> i16 {
    ts.node_counter.increment();

    if ply >= MAX_SEARCH_PLIES {
        return evaluate(board);
    }

    let in_check = board.in_check();

    let (mut best_score, mut picker) = if in_check {
        (-INF + (ply as i16), MovePicker::new(board, None))
    } else {

        let stand_pat = evaluate(board);
        if stand_pat >= beta {
            return stand_pat;
        }
        alpha = alpha.max(stand_pat);

        (stand_pat, MovePicker::new_quiesce(board))
    };

    let mut no_moves = true;

    while let Some(mv) = picker.next() {
        no_moves = false;

        let mut board = board.clone();
        board.make_move(mv);
        let score = -quiesce(ts, &board, -beta, -alpha, ply + 1);

        if score >= beta {
            return score;
        }
        alpha = alpha.max(score);
        best_score = best_score.max(score);
    }

    if in_check && no_moves {
        return -MATE_SCORE + (ply as i16);
    }

    best_score
}
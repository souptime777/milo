use std::time::Instant;
use crate::*;
pub fn nps_test(depth: u8) -> f64 {
    let mut board = Board::default();
    let start = Instant::now();
    let nodes = full_perft(&mut board, depth);
    let elapsed = start.elapsed().as_secs_f64();
    nodes as f64 / elapsed
}
pub fn perft(board: &mut Board, depth: u8) -> u64 {
    let mut nodes = 0;

    if depth == 1 {
        let mut len = 0;
        board.generate_moves::<{GenType::All as u8}>(|_| {
            len += 1;
        });
        return len;
    }

    let mut moves = MoveList::new();
    board.generate_moves::<{GenType::All as u8}>(|mv| {
        moves.push_move(mv);
    });

    for mv in moves {
        board.make_move(mv);
        nodes += perft(board, depth - 1);
        board.unmake_move();
    }

    nodes
}

pub fn full_perft(board: &mut Board, depth: u8) -> u64 {
    let mut nodes = 0;

    if depth == 0 {
        return 1;
    }
    let mut moves = MoveList::new();
    board.generate_moves::<{GenType::All as u8}>(|mv| {
        moves.push_move(mv);
    });

    for mv in moves {
        board.make_move(mv);
        nodes += full_perft(board, depth - 1);
        board.unmake_move();
    }

    nodes
}


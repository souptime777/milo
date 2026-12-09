use std::time::Instant;
use crate::chess::*;
use crate::chess::movegen::gen_type::All;

pub fn nps_test(depth: u8) -> f64 {
    let mut board = Board::default();
    let start = Instant::now();
    let nodes = full_perft(&mut board, depth);
    let elapsed = start.elapsed().as_secs_f64();
    nodes as f64 / elapsed
}
pub fn perft(mut board: &mut Board, depth: u8) -> u64 {
    let mut nodes = 0;

    if depth == 1 {
        let mut len = 0;
        board.generate_moves::<All>(|_| {
            len += 1;
        });
        return len;
    }
    let pos = *board.position();
    pos.generate_moves::<All>(|mv| {
        board.make_move(mv);
        nodes += perft(&mut board, depth - 1);
        board.unmake_move();
    });

    nodes
}

pub fn full_perft(mut board: &mut Board, depth: u8) -> u64 {
    let mut nodes = 0;

    if depth == 0 {
        return 1;
    }

    let pos = *board.position();

    pos.generate_moves::<All>(|mv| {
        board.make_move(mv);
        nodes += full_perft(&mut board, depth - 1);
        board.unmake_move()
    });

    nodes
}


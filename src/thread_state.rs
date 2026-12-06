use milo_core::*;
use crate::shared_state::SharedState;
use crate::util::BatchedAtomicCounter;

#[derive(Debug)]
pub struct ThreadState<'a> {
    pub thread_id: usize,

    pub node_counter: BatchedAtomicCounter<'a>,
    pub board: Board,
    pub shared_state: &'a SharedState,
    pub nmp_banned: bool,
}

impl<'a> ThreadState<'a> {
    pub fn new(id: usize, nmp_banned: bool, shared_state: &'a SharedState) -> Self {

        Self {
            thread_id: id,
            board: shared_state.root_board.clone(),
            node_counter: BatchedAtomicCounter::new(&shared_state.nodes),
            shared_state,
            nmp_banned,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    #[test]
    fn batched_counter_works() {
        let state = SharedState::new(Board::default());
        let mut data = ThreadState::new(0, false, &state);
        let threshold = BatchedAtomicCounter::FLUSH_THRESHOLD;

        // 1. Before threshold, no update
        for _ in 0..threshold - 1 {
            data.node_counter.increment();
            assert_eq!(state.nodes.load(Ordering::Acquire), 0);
            assert!(!data.node_counter.just_flushed());
        }

        // 2. After threshold, just updated
        data.node_counter.increment();
        assert_eq!(state.nodes.load(Ordering::Acquire), BatchedAtomicCounter::FLUSH_THRESHOLD);
        assert!(data.node_counter.just_flushed());

        // 3. Next increment, reset flag and still same node count.
        data.node_counter.increment();
        assert_eq!(state.nodes.load(Ordering::Acquire), BatchedAtomicCounter::FLUSH_THRESHOLD);
        assert!(!data.node_counter.just_flushed());
    }
}


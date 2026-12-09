
use crate::search_data::SearchData;
use crate::util::BatchedAtomicCounter;
use crate::chess::Board;



#[derive(Debug)]
pub struct ThreadData<'a> {
    pub thread_id: usize,
    pub node_counter: BatchedAtomicCounter<'a>,
    pub sd: &'a SearchData,
    pub board: Board,
}

impl<'a> ThreadData<'a> {
    pub fn new(id: usize, sd: &'a SearchData) -> Self {

        Self {
            thread_id: id,
            node_counter: BatchedAtomicCounter::new(&sd.nodes),
            board: sd.board.clone(),
            sd,
        }
    }
}




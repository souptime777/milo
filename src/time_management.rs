use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct TimeManager {
    start: Instant,
    nodes: Option<u64>,
    time: Option<Duration>,
    stop_flag: Arc<AtomicBool>,
}


fn calculate_move_time(time: Duration, inc: Option<Duration>) -> Duration {
    let time = time.as_secs_f64();
    let inc = inc.unwrap_or(Duration::ZERO).as_secs_f64();

    Duration::from_secs_f64((time / 20.0) + (inc / 2.0))
}

impl TimeManager {
    const DEFAULT_TIME: Duration = Duration::from_secs(10);
    pub fn new (
        nodes: Option<u64>,
        hard_time: Option<Duration>,
        time_left: Option<Duration>,
        inc: Option<Duration>,
        infinite: bool,
        stop_flag: Arc<AtomicBool>,
    ) -> Self {
        let time = if infinite {
            None
        } else if let Some(hard_time) = hard_time {
            Some(hard_time)
        } else if let Some(time_left) = time_left {
            Some(calculate_move_time(time_left, inc))
        } else {
            Some(Self::DEFAULT_TIME)
        };

        Self {
            start: Instant::now(),
            nodes,
            time,
            stop_flag,
        }
    }


    pub fn should_stop(
        &self,
        nodes: u64,
    ) -> bool {
        if self.stop_flag.load(Ordering::Relaxed) {
            return true;
        }

        if let Some(time) = self.time
        && self.start.elapsed() > time {
            return true;
        }

        if let Some(max_nodes) = self.nodes
        && nodes >= max_nodes {
            return true;
        }

        false
    }
}
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use domain::Timestamp;

use crate::engine::system_time;

/// The two clocks of the server, apart so that tests can move them.
#[derive(Clone)]
pub struct Clocks {
    /// The time of day: for what is kept or shown.
    pub wall: Arc<dyn Fn() -> Timestamp + Send + Sync>,
    /// Never goes back nor jumps, whatever happens to the time of day: for what
    /// lasts while the program runs.
    pub steady: Arc<dyn Fn() -> Duration + Send + Sync>,
}

impl Default for Clocks {
    fn default() -> Self {
        let start = Instant::now();
        Self {
            wall: Arc::new(system_time),
            steady: Arc::new(move || start.elapsed()),
        }
    }
}

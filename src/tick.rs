use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use crate::spacetime::bindings::{complete_action, DbConnection};
use crate::actions::ActionCache;

pub struct SimState {
    conn:  DbConnection,
    cache: Arc<Mutex<ActionCache>>,
    tick:  u64,
}

impl SimState {
    pub fn new(conn: DbConnection, cache: Arc<Mutex<ActionCache>>) -> Self {
        Self { conn, cache, tick: 0 }
    }

    pub fn tick(&mut self) {
        self.tick += 1;
        if self.tick % 20 == 0 {
            log::debug!("tick {}", self.tick);
        }

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as u32;

        // Hold the lock only long enough to drain expired entries,
        // then release before calling any reducers.
        let expired = self.cache.lock().unwrap().drain_expired(now);

        for action_id in expired {
            eprintln!("completing action {action_id} at now={now}");
            if let Err(e) = self.conn.reducers.complete_action(action_id) {
                eprintln!("complete_action({action_id}) send error: {e}");
            } else {
                eprintln!("complete_action({action_id}) sent ok");
            }
        }
    }
}

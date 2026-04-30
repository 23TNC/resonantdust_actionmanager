mod spacetime;
mod actions;
mod db;
mod tick;

use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time;
use crate::actions::ActionCache;

const TICK_RATE_MS: u64 = 250;

#[tokio::main]
async fn main() {
    env_logger::init();

    let cache = Arc::new(Mutex::new(ActionCache::new()));

    eprintln!("connecting to {} / {}", db::spacetime_uri(), db::spacetime_module());
    let conn  = db::connect(cache.clone());
    eprintln!("connection object built, spawning thread");

    log::info!(
        "resonantdust actionmanager starting (uri={} module={})",
        db::spacetime_uri(),
        db::spacetime_module(),
    );

    // Drive the SpacetimeDB WebSocket in a background std thread.
    // All subscription callbacks fire there and update `cache` via the Mutex.
    conn.run_threaded();
    eprintln!("background thread spawned");

    let mut state    = tick::SimState::new(conn, cache);
    let mut interval = time::interval(Duration::from_millis(TICK_RATE_MS));
    interval.set_missed_tick_behavior(time::MissedTickBehavior::Skip);

    loop {
        interval.tick().await;
        state.tick();
    }
}

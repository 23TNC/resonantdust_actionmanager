use crate::spacetime::bindings::Action;

const ACTION_FLAG_STARTED: u8 = 1 << 0;

/// Action rows sorted ascending by `end` time.
///
/// Sorted on insert so ticks can walk front-to-back and break early;
/// inserts are rare relative to ticks.
pub struct ActionCache {
    sorted: Vec<Action>,
}

impl ActionCache {
    pub fn new() -> Self {
        Self { sorted: Vec::new() }
    }

    /// Insert a new action row. Only STARTED actions with a non-zero end
    /// are tracked; everything else is ignored.
    pub fn insert(&mut self, action: Action) {
        if action.flags & ACTION_FLAG_STARTED == 0 || action.end == 0 {
            return;
        }
        // partition_point gives the first index where end > action.end,
        // so we insert to the right of all equal-or-smaller entries.
        let pos = self.sorted.partition_point(|a| a.end <= action.end);
        self.sorted.insert(pos, action);
    }

    /// Remove a row by action_id (linear scan — list stays small).
    pub fn remove(&mut self, action_id: u32) {
        if let Some(pos) = self.sorted.iter().position(|a| a.action_id == action_id) {
            self.sorted.remove(pos);
        }
    }

    /// Replace an action row after an update.
    pub fn update(&mut self, old: &Action, new: Action) {
        self.remove(old.action_id);
        self.insert(new);
    }

    /// Drain all actions whose `end <= now_secs` from the front of the list
    /// and return their action_ids. Caller fires the reducer for each.
    pub fn drain_expired(&mut self, now_secs: u32) -> Vec<u32> {
        let split = self.sorted.partition_point(|a| a.end <= now_secs);
        self.sorted.drain(..split).map(|a| a.action_id).collect()
    }
}

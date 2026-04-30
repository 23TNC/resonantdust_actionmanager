use std::env;
use std::sync::{Arc, Mutex};
use spacetimedb_sdk::__codegen::{DbContext, Table, TableWithPrimaryKey};
use crate::spacetime::bindings::{ActionsTableAccess, DbConnection};
use crate::actions::ActionCache;

pub fn spacetime_uri() -> String {
    env::var("SPACETIME_URI").unwrap_or_else(|_| "ws://localhost:3000".to_string())
}

pub fn spacetime_module() -> String {
    env::var("SPACETIME_MODULE").unwrap_or_else(|_| "resonantdust-dev".to_string())
}

pub fn connect(cache: Arc<Mutex<ActionCache>>) -> DbConnection {

    let conn = DbConnection::builder()
        .with_uri(spacetime_uri())
        .with_database_name(spacetime_module())
        .on_connect(move |ctx, _identity, _token| {
            ctx.subscription_builder()
                .subscribe(["SELECT * FROM actions"]);
            eprintln!("connected to spacetimedb");
        })
        .on_connect_error(|_ctx, err| eprintln!("spacetimedb connect error: {err:?}"))
        .on_disconnect(|_ctx, err| eprintln!("spacetimedb disconnected: {err:?}"))
        .build()
        .expect("failed to build spacetimedb connection");

    let c = cache.clone();
    conn.db.actions().on_insert(move |_ctx, row| {
        eprintln!("action insert: {:?}", row);
        c.lock().unwrap().insert(row.clone());
    });

    let c = cache.clone();
    conn.db.actions().on_update(move |_ctx, old, new| {
        c.lock().unwrap().update(old, new.clone());
    });

    let c = cache.clone();
    conn.db.actions().on_delete(move |_ctx, row| {
        c.lock().unwrap().remove(row.action_id);
    });

    conn
}

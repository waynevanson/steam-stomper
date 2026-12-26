//! Helpers for invoking lobby reducers and reporting reducer errors.

use crate::module_bindings::{
    create_lobby as CreateLobbyReducer, join_lobby as JoinLobbyReducer,
    leave_lobby as LeaveLobbyReducer, shovel as ShovelReducer, tick_lobby as TickLobbyReducer,
};

use super::resources::ReducerFeedback;
use super::StdbConn;

/// Report an SDK callback result to `feedback`.
fn report<E: std::fmt::Debug>(feedback: &ReducerFeedback, result: Result<Result<(), String>, E>) {
    match result {
        Ok(Ok(())) => {}
        Ok(Err(message)) => feedback.push_error(message),
        Err(err) => feedback.push_error(format!("{err:?}")),
    }
}

/// Ask the server to create a lobby, reporting failures through `feedback`.
pub fn create_lobby(
    conn: &StdbConn,
    feedback: &ReducerFeedback,
    name: String,
    callsign: String,
    is_public: bool,
) {
    let out = feedback.clone();
    if let Err(err) =
        conn.reducers()
            .create_lobby_then(name, callsign, is_public, move |_, result| {
                report(&out, result)
            })
    {
        feedback.push_error(format!("create_lobby: {err}"));
    }
}

/// Ask the server to join a lobby by code, reporting failures through
/// `feedback`.
pub fn join_lobby(conn: &StdbConn, feedback: &ReducerFeedback, code: String, callsign: String) {
    let out = feedback.clone();
    if let Err(err) = conn
        .reducers()
        .join_lobby_then(code, callsign, move |_, result| report(&out, result))
    {
        feedback.push_error(format!("join_lobby: {err}"));
    }
}

/// Ask the server to leave the caller's current lobby.
pub fn leave_lobby(conn: &StdbConn, feedback: &ReducerFeedback) {
    let out = feedback.clone();
    if let Err(err) = conn
        .reducers()
        .leave_lobby_then(move |_, result| report(&out, result))
    {
        feedback.push_error(format!("leave_lobby: {err}"));
    }
}

/// Send one shovel intent to the server, reporting failures through
/// `feedback`.
pub fn shovel(conn: &StdbConn, feedback: &ReducerFeedback) {
    if let Err(err) = conn.reducers().shovel() {
        feedback.push_error(format!("shovel: {err}"));
    }
}

/// Advance the caller's lobby on the server by the elapsed wall-clock time.
pub fn tick_lobby(conn: &StdbConn) -> spacetimedb_sdk::Result<()> {
    conn.reducers().tick_lobby()
}

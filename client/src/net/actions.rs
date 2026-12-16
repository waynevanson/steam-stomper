//! Helpers for invoking lobby reducers and reporting reducer errors.

use crate::game::UpgradeKind;
use crate::module_bindings::{
    add_air as AddAirReducer, add_water as AddWaterReducer, buy_upgrade as BuyUpgradeReducer,
    create_lobby as CreateLobbyReducer, join_lobby as JoinLobbyReducer, kindle as KindleReducer,
    leave_lobby as LeaveLobbyReducer, shovel as ShovelReducer, tick_lobby as TickLobbyReducer,
    vent_air as VentAirReducer,
};

use super::resources::ReducerFeedback;
use super::StdbConn;

fn report<E: std::fmt::Debug>(feedback: &ReducerFeedback, result: Result<Result<(), String>, E>) {
    match result {
        Ok(Ok(())) => {}
        Ok(Err(message)) => feedback.push_error(message),
        Err(err) => feedback.push_error(format!("{err:?}")),
    }
}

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

pub fn join_lobby(conn: &StdbConn, feedback: &ReducerFeedback, code: String, callsign: String) {
    let out = feedback.clone();
    if let Err(err) = conn
        .reducers()
        .join_lobby_then(code, callsign, move |_, result| report(&out, result))
    {
        feedback.push_error(format!("join_lobby: {err}"));
    }
}

pub fn leave_lobby(conn: &StdbConn, feedback: &ReducerFeedback) {
    let out = feedback.clone();
    if let Err(err) = conn
        .reducers()
        .leave_lobby_then(move |_, result| report(&out, result))
    {
        feedback.push_error(format!("leave_lobby: {err}"));
    }
}

pub fn shovel(conn: &StdbConn, feedback: &ReducerFeedback) {
    if let Err(err) = conn.reducers().shovel() {
        feedback.push_error(format!("shovel: {err}"));
    }
}

pub fn add_air(conn: &StdbConn, feedback: &ReducerFeedback) {
    let out = feedback.clone();
    if let Err(err) = conn
        .reducers()
        .add_air_then(move |_, result| report(&out, result))
    {
        feedback.push_error(format!("add_air: {err}"));
    }
}

pub fn vent_air(conn: &StdbConn, feedback: &ReducerFeedback) {
    let out = feedback.clone();
    if let Err(err) = conn
        .reducers()
        .vent_air_then(move |_, result| report(&out, result))
    {
        feedback.push_error(format!("vent_air: {err}"));
    }
}

pub fn add_water(conn: &StdbConn, feedback: &ReducerFeedback) {
    let out = feedback.clone();
    if let Err(err) = conn
        .reducers()
        .add_water_then(move |_, result| report(&out, result))
    {
        feedback.push_error(format!("add_water: {err}"));
    }
}

pub fn kindle(conn: &StdbConn, feedback: &ReducerFeedback) {
    let out = feedback.clone();
    if let Err(err) = conn
        .reducers()
        .kindle_then(move |_, result| report(&out, result))
    {
        feedback.push_error(format!("kindle: {err}"));
    }
}

pub fn buy_upgrade(conn: &StdbConn, feedback: &ReducerFeedback, kind: UpgradeKind) {
    let out = feedback.clone();
    if let Err(err) = conn
        .reducers()
        .buy_upgrade_then(kind.index(), move |_, result| report(&out, result))
    {
        feedback.push_error(format!("buy_upgrade: {err}"));
    }
}

pub fn tick_lobby(conn: &StdbConn) -> spacetimedb_sdk::Result<()> {
    conn.reducers().tick_lobby()
}

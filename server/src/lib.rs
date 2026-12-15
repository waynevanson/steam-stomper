//! Cleveland Steamer's SpacetimeDB module.
//!
//! Each engineer has one endlessly growing run: distance travelled, coal in the
//! firebox, fare earned, and the levels of the five upgrades. The client
//! simulates the train locally so the game stays playable offline, then
//! mirrors its progress here. The `engineer` table doubles as the public rail
//! board: clients subscribe to it to show the longest journeys.

use spacetimedb::{reducer, table, Identity, ReducerContext, Table, Timestamp};

/// Upper bound on upgrade levels accepted from a client. The client's costs
/// overflow to infinity long before this, but the cap keeps stored state sane.
const MAX_LEVEL: u32 = 100_000;

/// Characters kept from a callsign before sanitising.
const MAX_CALLSIGN_CHARS: usize = 16;

/// One row per SpacetimeDB identity.
#[table(accessor = engineer, public)]
pub struct Engineer {
    #[primary_key]
    pub identity: Identity,
    pub callsign: String,
    /// Total metres travelled. This never resets: the line has no end.
    pub distance: f64,
    /// Unburnt coal currently in the firebox.
    pub coal: f64,
    /// Fare collected and available to spend on upgrades.
    pub fare: f64,
    /// Total shovels of coal thrown into the firebox.
    pub shovels: u64,
    pub shovel_level: u32,
    pub fire_level: u32,
    pub wheel_level: u32,
    pub stoker_level: u32,
    pub conductor_level: u32,
    pub updated_at: Timestamp,
}

#[reducer(init)]
pub fn init(_ctx: &ReducerContext) {
    log::info!("Cleveland Steamer module initialised. All aboard.");
}

#[reducer(client_connected)]
pub fn identity_connected(ctx: &ReducerContext) {
    log::debug!("engineer connected: {}", ctx.sender());
}

#[reducer(client_disconnected)]
pub fn identity_disconnected(ctx: &ReducerContext) {
    log::debug!("engineer disconnected: {}", ctx.sender());
}

/// Create or update the calling engineer's public run.
///
/// The client owns the single-player simulation and sends snapshots as it
/// travels. Values are sanitised so a malformed client cannot poison the
/// public rail board.
#[reducer]
#[allow(clippy::too_many_arguments)]
pub fn sync_engineer(
    ctx: &ReducerContext,
    callsign: String,
    distance: f64,
    coal: f64,
    fare: f64,
    shovels: u64,
    shovel_level: u32,
    fire_level: u32,
    wheel_level: u32,
    stoker_level: u32,
    conductor_level: u32,
) {
    let callsign = clean_callsign(callsign);
    let distance = sanitize_amount(distance);
    let coal = sanitize_amount(coal);
    let fare = sanitize_amount(fare);
    let shovel_level = shovel_level.min(MAX_LEVEL);
    let fire_level = fire_level.min(MAX_LEVEL);
    let wheel_level = wheel_level.min(MAX_LEVEL);
    let stoker_level = stoker_level.min(MAX_LEVEL);
    let conductor_level = conductor_level.min(MAX_LEVEL);
    let now = ctx.timestamp;
    let table = ctx.db.engineer();

    if let Some(mut engineer) = table.identity().find(ctx.sender()) {
        engineer.callsign = callsign;
        engineer.distance = distance;
        engineer.coal = coal;
        engineer.fare = fare;
        engineer.shovels = shovels;
        engineer.shovel_level = shovel_level;
        engineer.fire_level = fire_level;
        engineer.wheel_level = wheel_level;
        engineer.stoker_level = stoker_level;
        engineer.conductor_level = conductor_level;
        engineer.updated_at = now;
        table.identity().update(engineer);
    } else {
        table.insert(Engineer {
            identity: ctx.sender(),
            callsign,
            distance,
            coal,
            fare,
            shovels,
            shovel_level,
            fire_level,
            wheel_level,
            stoker_level,
            conductor_level,
            updated_at: now,
        });
    }
}

fn sanitize_amount(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

fn clean_callsign(raw: String) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '_' || *c == '-')
        .take(MAX_CALLSIGN_CHARS)
        .collect();

    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "ENGINEER".to_string()
    } else {
        trimmed.to_string()
    }
}

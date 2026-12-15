//! Cleveland Steamer's SpacetimeDB module.
//!
//! The game is fully playable offline. When a SpacetimeDB instance is
//! available, the client mirrors its run summary here so the Rail Board can
//! show other engineers' best runs. The module intentionally stores no
//! dialogue or intimate content: only public progress numbers.

use spacetimedb::{reducer, table, Identity, ReducerContext, Table, Timestamp};

/// One row per SpacetimeDB identity. The client owns the authoritative run,
/// this is a public "rail board" profile.
#[table(accessor = player_profile, public)]
pub struct PlayerProfile {
    #[primary_key]
    pub identity: Identity,
    pub callsign: String,
    pub highest_ranch: u8,
    pub best_sparks: u16,
    pub total_cash: u32,
    pub train_stage: u8,
    pub completed: bool,
    pub updated_at: Timestamp,
}

/// Append-only public log of completed ranch visits. Kept small by the
/// client only recording successful stops.
#[table(accessor = journey_log, public)]
pub struct JourneyLog {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub identity: Identity,
    pub callsign: String,
    pub ranch_index: u8,
    pub sparks: u16,
    pub payout: u32,
    pub finished_at: Timestamp,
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

/// Create or update the public profile for the calling identity.
///
/// This is deliberately last-write-wins: the client is the source of truth
/// for a single-player run, and this module is a mirror, not an authority.
#[reducer]
pub fn sync_profile(
    ctx: &ReducerContext,
    callsign: String,
    highest_ranch: u8,
    best_sparks: u16,
    total_cash: u32,
    train_stage: u8,
    completed: bool,
) {
    let callsign = clean_callsign(callsign);
    let now = ctx.timestamp;
    let table = ctx.db.player_profile();

    if let Some(mut profile) = table.identity().find(ctx.sender()) {
        profile.callsign = callsign;
        profile.highest_ranch = highest_ranch.min(5);
        profile.best_sparks = best_sparks.min(99);
        profile.total_cash = total_cash;
        profile.train_stage = train_stage.min(5);
        profile.completed = completed;
        profile.updated_at = now;
        table.identity().update(profile);
    } else {
        table.insert(PlayerProfile {
            identity: ctx.sender(),
            callsign,
            highest_ranch: highest_ranch.min(5),
            best_sparks: best_sparks.min(99),
            total_cash,
            train_stage: train_stage.min(5),
            completed,
            updated_at: now,
        });
    }
}

/// Append a completed ranch stop to the public journey log.
#[reducer]
pub fn record_journey(
    ctx: &ReducerContext,
    callsign: String,
    ranch_index: u8,
    sparks: u16,
    payout: u32,
) {
    let callsign = clean_callsign(callsign);

    ctx.db.journey_log().insert(JourneyLog {
        id: 0,
        identity: ctx.sender(),
        callsign,
        ranch_index: ranch_index.min(5),
        sparks: sparks.min(99),
        payout,
        finished_at: ctx.timestamp,
    });
}

fn clean_callsign(raw: String) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '_' || *c == '-')
        .take(16)
        .collect();

    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "ENGINEER".to_string()
    } else {
        trimmed.to_string()
    }
}

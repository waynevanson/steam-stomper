//! Cleveland Steamer's SpacetimeDB module.
//!
//! A lobby is a shared train. The server owns the simulation: clients send
//! shovel intents and receive lobby snapshots. Every reducer advances
//! its lobby using wall-clock time since `updated_at`, so the train keeps
//! running without a scheduled ticker.

use cleveland_steamer_sim::GameState;
use spacetimedb::{reducer, table, view, Identity, ReducerContext, Table, Timestamp, ViewContext};

/// Maximum callsign length in characters.
const MAX_CALLSIGN_CHARS: usize = 16;
/// Maximum lobby name length in characters.
const MAX_LOBBY_NAME_CHARS: usize = 24;
/// Number of characters in a generated lobby join code.
const CODE_LEN: usize = 5;
/// Characters used for join codes, excluding visually ambiguous glyphs.
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
/// FNV-1a 64-bit prime used to hash the timestamp and identity into a seed.
const HASH_PRIME: u64 = 0x100_0000_01b3;
/// SplitMix64 increment used to retry a colliding join code.
const SEED_STEP: u64 = 0x9e37_79b9_7f4a_7c15;

/// One shared train that players can join by code.
///
/// The table itself is private so unlisted lobbies stay hidden; clients read
/// the filtered [`lobby_view`] view instead.
#[table(
    accessor = lobby_record,
    name = "lobby",
    private,
    index(accessor = visibility, btree(columns = [is_public]))
)]
pub struct Lobby {
    /// Primary key; five-character join code.
    #[primary_key]
    pub code: String,
    /// Sanitised lobby display name.
    pub name: String,
    /// Identity that created the lobby (informational).
    pub host: Identity,
    /// Public lobbies are listed in the depot and open to everyone; private
    /// lobbies are unlisted and joined with their code.
    pub is_public: bool,
    /// Creation timestamp.
    pub created_at: Timestamp,
    /// Timestamp of the last simulation advance.
    pub updated_at: Timestamp,
    /// Total metres travelled.
    pub distance: f64,
    /// Unburnt coal in the firebox.
    pub coal: f64,
    /// Firebox heat in `0.0..=1.0`; zero means the fire is out.
    pub fire_heat: f64,
    /// Boiler steam pressure in psi.
    pub steam_pressure: f64,
    /// Fare collected.
    pub fare: f64,
    /// Total shovels thrown by all crew.
    pub shovels: u64,
}

/// One player's current lobby membership and personal contribution.
///
/// Like [`Lobby`], the table is private and exposed through [`member_view`].
#[table(
    accessor = member_record,
    name = "member",
    private,
    index(accessor = lobby_code, btree(columns = [lobby_code]))
)]
pub struct Member {
    /// Primary key; the connected engineer.
    #[primary_key]
    pub identity: Identity,
    /// Sanitised player display name.
    pub callsign: String,
    /// Lobby the player belongs to.
    pub lobby_code: String,
    /// Personal shovels thrown in this lobby.
    pub shovels: u64,
    /// When the player joined the current lobby.
    pub joined_at: Timestamp,
}

/// Public lobbies for every client, plus the caller's own private lobby.
#[view(accessor = lobby_view, public, primary_key = code)]
pub fn lobby_view(ctx: &ViewContext) -> Vec<Lobby> {
    let mut rows: Vec<Lobby> = ctx.db.lobby_record().visibility().filter(true).collect();
    if let Some(member) = ctx.db.member_record().identity().find(ctx.sender()) {
        if let Some(lobby) = ctx.db.lobby_record().code().find(&member.lobby_code) {
            if !lobby.is_public && !rows.iter().any(|row| row.code == lobby.code) {
                rows.push(lobby);
            }
        }
    }
    rows
}

/// Members of public lobbies for every client, plus everyone in the caller's
/// own lobby so a private crew can see its own board.
#[view(accessor = member_view, public, primary_key = identity)]
pub fn member_view(ctx: &ViewContext) -> Vec<Member> {
    let mut rows = Vec::new();
    for lobby in ctx.db.lobby_record().visibility().filter(true) {
        rows.extend(ctx.db.member_record().lobby_code().filter(&lobby.code));
    }
    if let Some(member) = ctx.db.member_record().identity().find(ctx.sender()) {
        let code = member.lobby_code;
        if !rows.iter().any(|row| row.lobby_code == code) {
            rows.extend(ctx.db.member_record().lobby_code().filter(&code));
        }
    }
    rows
}

/// Seed module state when the module is published.
#[reducer(init)]
pub fn init(_ctx: &ReducerContext) {
    log::info!("Cleveland Steamer module initialised. All aboard.");
}

/// Log a newly connected client.
#[reducer(client_connected)]
pub fn identity_connected(ctx: &ReducerContext) {
    log::debug!("engineer connected: {}", ctx.sender());
}

/// Log a disconnected client; the member row is kept for reconnecting.
#[reducer(client_disconnected)]
pub fn identity_disconnected(ctx: &ReducerContext) {
    // Keep the member row so the player re-enters their lobby on reconnect.
    log::debug!("engineer disconnected: {}", ctx.sender());
}

/// Create a public or private lobby with the caller as a member.
#[reducer]
pub fn create_lobby(
    ctx: &ReducerContext,
    name: String,
    callsign: String,
    is_public: bool,
) -> Result<(), String> {
    let name = clean_lobby_name(name);
    let callsign = clean_callsign(callsign);
    let code = generate_code(ctx);
    let now = ctx.timestamp;
    let game = GameState::default();

    ctx.db.lobby_record().insert(Lobby {
        code: code.clone(),
        name,
        host: ctx.sender(),
        is_public,
        created_at: now,
        updated_at: now,
        distance: game.distance,
        coal: game.coal,
        fire_heat: game.fire_heat,
        steam_pressure: game.steam_pressure,
        fare: game.fare,
        shovels: game.shovels,
    });
    upsert_member(ctx, code, callsign, now);
    Ok(())
}

/// Join an existing lobby by code, switching lobbies if already in one.
#[reducer]
pub fn join_lobby(ctx: &ReducerContext, code: String, callsign: String) -> Result<(), String> {
    let code = normalize_code(&code);
    let Some(mut lobby) = ctx.db.lobby_record().code().find(&code) else {
        return Err(format!("Lobby {code} was not found"));
    };

    advance_lobby(ctx, &mut lobby);
    ctx.db.lobby_record().code().update(lobby);

    upsert_member(ctx, code, clean_callsign(callsign), ctx.timestamp);
    Ok(())
}

/// Leave the caller's lobby, deleting it when the last member leaves.
#[reducer]
pub fn leave_lobby(ctx: &ReducerContext) -> Result<(), String> {
    let members = ctx.db.member_record();
    let Some(member) = members.identity().find(ctx.sender()) else {
        return Ok(());
    };
    let code = member.lobby_code;
    members.identity().delete(ctx.sender());
    delete_lobby_if_empty(ctx, &code);
    Ok(())
}

/// Advance the caller's lobby and shovel one unit of coal.
#[reducer]
pub fn shovel(ctx: &ReducerContext) -> Result<(), String> {
    let members = ctx.db.member_record();
    let Some(mut member) = members.identity().find(ctx.sender()) else {
        return Err("Join a lobby before shovelling".to_string());
    };
    let lobbies = ctx.db.lobby_record();
    let Some(mut lobby) = lobbies.code().find(&member.lobby_code) else {
        return Err("This lobby no longer exists".to_string());
    };

    let mut game = advance_lobby(ctx, &mut lobby);
    game.shovel().map_err(|message| message.to_string())?;
    write_game(&mut lobby, &game);
    lobbies.code().update(lobby);

    member.shovels = member.shovels.saturating_add(1);
    members.identity().update(member);
    Ok(())
}

/// Advance the caller's lobby to the current timestamp.
#[reducer]
pub fn tick_lobby(ctx: &ReducerContext) -> Result<(), String> {
    let Some(member) = ctx.db.member_record().identity().find(ctx.sender()) else {
        return Ok(());
    };
    let lobbies = ctx.db.lobby_record();
    let Some(mut lobby) = lobbies.code().find(&member.lobby_code) else {
        return Ok(());
    };
    advance_lobby(ctx, &mut lobby);
    lobbies.code().update(lobby);
    Ok(())
}

/// Catch a lobby up to `ctx.timestamp` and persist the advanced game state.
fn advance_lobby(ctx: &ReducerContext, lobby: &mut Lobby) -> GameState {
    let elapsed_micros = ctx
        .timestamp
        .to_micros_since_unix_epoch()
        .saturating_sub(lobby.updated_at.to_micros_since_unix_epoch())
        .max(0);
    let mut game = read_game(lobby);
    if elapsed_micros > 0 {
        game.advance(elapsed_micros as f64 / 1_000_000.0);
    }
    lobby.updated_at = ctx.timestamp;
    write_game(lobby, &game);
    game
}

/// Build a sanitised `GameState` from a lobby row.
fn read_game(lobby: &Lobby) -> GameState {
    let mut game = GameState {
        coal: lobby.coal,
        fire_heat: lobby.fire_heat,
        steam_pressure: lobby.steam_pressure,
        distance: lobby.distance,
        fare: lobby.fare,
        shovels: lobby.shovels,
    };
    game.sanitize();
    game
}

/// Copy game state fields back into a lobby row.
fn write_game(lobby: &mut Lobby, game: &GameState) {
    lobby.coal = game.coal;
    lobby.fire_heat = game.fire_heat;
    lobby.steam_pressure = game.steam_pressure;
    lobby.distance = game.distance;
    lobby.fare = game.fare;
    lobby.shovels = game.shovels;
}

/// Insert or update the caller's member row for `code`.
fn upsert_member(ctx: &ReducerContext, code: String, callsign: String, now: Timestamp) {
    let members = ctx.db.member_record();
    if let Some(mut member) = members.identity().find(ctx.sender()) {
        let previous = member.lobby_code.clone();
        if previous != code {
            member.lobby_code = code.clone();
            member.shovels = 0;
            member.joined_at = now;
        }
        member.callsign = callsign;
        members.identity().update(member);
        if previous != code {
            delete_lobby_if_empty(ctx, &previous);
        }
    } else {
        members.insert(Member {
            identity: ctx.sender(),
            callsign,
            lobby_code: code,
            shovels: 0,
            joined_at: now,
        });
    }
}

/// Delete a lobby once no members reference it.
fn delete_lobby_if_empty(ctx: &ReducerContext, code: &str) {
    let occupied = ctx.db.member_record().iter().any(|m| m.lobby_code == code);
    if !occupied {
        ctx.db.lobby_record().code().delete(code.to_string());
    }
}

/// Generate a unique five-character join code from the timestamp and caller.
fn generate_code(ctx: &ReducerContext) -> String {
    let mut seed = ctx.timestamp.to_micros_since_unix_epoch() as u64;
    for byte in ctx.sender().to_be_byte_array() {
        seed ^= u64::from(byte);
        seed = seed.wrapping_mul(HASH_PRIME);
    }
    loop {
        let mut x = seed;
        let mut code = String::with_capacity(CODE_LEN);
        for _ in 0..CODE_LEN {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            code.push(CODE_ALPHABET[(x % CODE_ALPHABET.len() as u64) as usize] as char);
        }
        if ctx.db.lobby_record().code().find(&code).is_none() {
            return code;
        }
        seed = seed.wrapping_add(SEED_STEP);
    }
}

/// Reduce a join code to uppercase ASCII alphanumerics, capped at eight
/// characters.
fn normalize_code(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(8)
        .collect::<String>()
        .to_ascii_uppercase()
}

/// Filter and trim a callsign, defaulting to `ENGINEER`.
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

/// Filter and trim a lobby name, defaulting to `ENDLESS LINE`.
fn clean_lobby_name(raw: String) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '_' || *c == '-')
        .take(MAX_LOBBY_NAME_CHARS)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "ENDLESS LINE".to_string()
    } else {
        trimmed.to_string()
    }
}

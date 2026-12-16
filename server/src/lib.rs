//! Cleveland Steamer's SpacetimeDB module.
//!
//! A lobby is a shared train. The server owns the simulation: clients send
//! intents (shovel, add water, kindle, buy upgrade) and receive lobby
//! snapshots. Every reducer advances its lobby using wall-clock time since
//! `updated_at`, so the train keeps running without a scheduled ticker.

use cleveland_steamer_sim::{GameState, UpgradeKind};
use spacetimedb::{reducer, table, view, Identity, ReducerContext, Table, Timestamp, ViewContext};

const MAX_CALLSIGN_CHARS: usize = 16;
const MAX_LOBBY_NAME_CHARS: usize = 24;
const CODE_LEN: usize = 5;
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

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
    #[primary_key]
    pub code: String,
    pub name: String,
    pub host: Identity,
    /// Public lobbies are listed in the depot and open to everyone; private
    /// lobbies are unlisted and joined with their code.
    pub is_public: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub distance: f64,
    pub coal: f64,
    pub boiler_water: f64,
    pub tender_water: f64,
    pub fire_heat: f64,
    pub air: f64,
    pub fare: f64,
    pub shovels: u64,
    pub shovel_level: u32,
    pub fire_level: u32,
    pub wheel_level: u32,
    pub stoker_level: u32,
    pub conductor_level: u32,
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
    #[primary_key]
    pub identity: Identity,
    pub callsign: String,
    pub lobby_code: String,
    pub shovels: u64,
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
    // Keep the member row so the player re-enters their lobby on reconnect.
    log::debug!("engineer disconnected: {}", ctx.sender());
}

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
        boiler_water: game.boiler_water,
        tender_water: game.tender_water,
        fire_heat: game.fire_heat,
        air: game.air,
        fare: game.fare,
        shovels: game.shovels,
        shovel_level: game.shovel_level,
        fire_level: game.fire_level,
        wheel_level: game.wheel_level,
        stoker_level: game.stoker_level,
        conductor_level: game.conductor_level,
    });
    upsert_member(ctx, code, callsign, now);
    Ok(())
}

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

#[reducer]
pub fn add_water(ctx: &ReducerContext) -> Result<(), String> {
    let members = ctx.db.member_record();
    let Some(member) = members.identity().find(ctx.sender()) else {
        return Err("Join a lobby before adding water".to_string());
    };
    let lobbies = ctx.db.lobby_record();
    let Some(mut lobby) = lobbies.code().find(&member.lobby_code) else {
        return Err("This lobby no longer exists".to_string());
    };

    let mut game = advance_lobby(ctx, &mut lobby);
    game.add_water().map_err(|message| message.to_string())?;
    write_game(&mut lobby, &game);
    lobbies.code().update(lobby);
    Ok(())
}

#[reducer]
pub fn add_air(ctx: &ReducerContext) -> Result<(), String> {
    let members = ctx.db.member_record();
    let Some(member) = members.identity().find(ctx.sender()) else {
        return Err("Join a lobby before working the damper".to_string());
    };
    let lobbies = ctx.db.lobby_record();
    let Some(mut lobby) = lobbies.code().find(&member.lobby_code) else {
        return Err("This lobby no longer exists".to_string());
    };

    let mut game = advance_lobby(ctx, &mut lobby);
    game.add_air().map_err(|message| message.to_string())?;
    write_game(&mut lobby, &game);
    lobbies.code().update(lobby);
    Ok(())
}

#[reducer]
pub fn vent_air(ctx: &ReducerContext) -> Result<(), String> {
    let members = ctx.db.member_record();
    let Some(member) = members.identity().find(ctx.sender()) else {
        return Err("Join a lobby before venting the damper".to_string());
    };
    let lobbies = ctx.db.lobby_record();
    let Some(mut lobby) = lobbies.code().find(&member.lobby_code) else {
        return Err("This lobby no longer exists".to_string());
    };

    let mut game = advance_lobby(ctx, &mut lobby);
    game.vent_air().map_err(|message| message.to_string())?;
    write_game(&mut lobby, &game);
    lobbies.code().update(lobby);
    Ok(())
}

#[reducer]
pub fn kindle(ctx: &ReducerContext) -> Result<(), String> {
    let members = ctx.db.member_record();
    let Some(member) = members.identity().find(ctx.sender()) else {
        return Err("Join a lobby before adding kindling".to_string());
    };
    let lobbies = ctx.db.lobby_record();
    let Some(mut lobby) = lobbies.code().find(&member.lobby_code) else {
        return Err("This lobby no longer exists".to_string());
    };

    let mut game = advance_lobby(ctx, &mut lobby);
    game.kindle().map_err(|message| message.to_string())?;
    write_game(&mut lobby, &game);
    lobbies.code().update(lobby);
    Ok(())
}

#[reducer]
pub fn buy_upgrade(ctx: &ReducerContext, upgrade: u8) -> Result<(), String> {
    let kind = UpgradeKind::from_index(upgrade).ok_or_else(|| "Unknown upgrade".to_string())?;
    let Some(member) = ctx.db.member_record().identity().find(ctx.sender()) else {
        return Err("Join a lobby first".to_string());
    };
    let lobbies = ctx.db.lobby_record();
    let Some(mut lobby) = lobbies.code().find(&member.lobby_code) else {
        return Err("This lobby no longer exists".to_string());
    };

    let mut game = advance_lobby(ctx, &mut lobby);
    if !game.buy_upgrade(kind) {
        return Err(format!("Not enough fare for {}", kind.name()));
    }
    write_game(&mut lobby, &game);
    lobbies.code().update(lobby);
    Ok(())
}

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

fn read_game(lobby: &Lobby) -> GameState {
    let mut game = GameState {
        coal: lobby.coal,
        boiler_water: lobby.boiler_water,
        tender_water: lobby.tender_water,
        fire_heat: lobby.fire_heat,
        air: lobby.air,
        distance: lobby.distance,
        fare: lobby.fare,
        shovels: lobby.shovels,
        shovel_level: lobby.shovel_level,
        fire_level: lobby.fire_level,
        wheel_level: lobby.wheel_level,
        stoker_level: lobby.stoker_level,
        conductor_level: lobby.conductor_level,
    };
    game.sanitize();
    game
}

fn write_game(lobby: &mut Lobby, game: &GameState) {
    lobby.coal = game.coal;
    lobby.boiler_water = game.boiler_water;
    lobby.tender_water = game.tender_water;
    lobby.fire_heat = game.fire_heat;
    lobby.air = game.air;
    lobby.distance = game.distance;
    lobby.fare = game.fare;
    lobby.shovels = game.shovels;
    lobby.shovel_level = game.shovel_level;
    lobby.fire_level = game.fire_level;
    lobby.wheel_level = game.wheel_level;
    lobby.stoker_level = game.stoker_level;
    lobby.conductor_level = game.conductor_level;
}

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

fn delete_lobby_if_empty(ctx: &ReducerContext, code: &str) {
    let occupied = ctx.db.member_record().iter().any(|m| m.lobby_code == code);
    if !occupied {
        ctx.db.lobby_record().code().delete(code.to_string());
    }
}

fn generate_code(ctx: &ReducerContext) -> String {
    let mut seed = ctx.timestamp.to_micros_since_unix_epoch() as u64;
    for byte in ctx.sender().to_be_byte_array() {
        seed ^= u64::from(byte);
        seed = seed.wrapping_mul(0x100_0000_01b3);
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
        seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    }
}

fn normalize_code(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(8)
        .collect::<String>()
        .to_ascii_uppercase()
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

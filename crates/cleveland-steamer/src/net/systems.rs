//! Systems that bridge SpacetimeDB messages into Bevy resources.

use bevy::prelude::*;
use bevy_stdb::prelude::*;
use spacetimedb_sdk::{Identity, Table};

use crate::game::{game_from_lobby, GameState};
use crate::module_bindings::{
    lobby_viewQueryTableAccess, member_viewQueryTableAccess, Lobby, LobbyViewTableAccess, Member,
    MemberViewTableAccess,
};
use crate::save::{SaveState, DEFAULT_CALLSIGN};
#[cfg(debug_assertions)]
use crate::simulation::SimulationControl;

use super::actions;
use super::resources::{LobbyBoard, NetState, NetStatus};
use super::{StdbCmds, StdbConn, StdbSubs, SubKey};

/// Store the new identity and token, then subscribe to the lobby and member
/// views.
pub(super) fn on_connected(
    mut connected: ReadStdbConnectedMessage,
    mut state: ResMut<NetState>,
    mut save: ResMut<SaveState>,
    mut subs: ResMut<StdbSubs>,
    mut cmds: StdbCmds<'_, '_>,
    mut board: ResMut<LobbyBoard>,
) {
    for message in connected.read() {
        info!(
            "connected to SpacetimeDB as {}",
            message.identity.to_abbreviated_hex()
        );
        state.status = NetStatus::Connecting;
        state.identity = Some(message.identity);
        state.current_lobby = None;
        board.lobbies.clear();
        board.members.clear();

        if save.token.as_deref() != Some(message.access_token.as_str()) {
            save.token = Some(message.access_token.clone());
            save.dirty = true;
        }
        if save.callsign == DEFAULT_CALLSIGN {
            save.callsign = format!("ENG-{}", short_identity(&message.identity));
            save.dirty = true;
        }
        cmds.set_token(message.access_token.clone());
        subs.subscribe_query(SubKey::Lobbies, |q| q.from.lobby_view());
        subs.subscribe_query(SubKey::Members, |q| q.from.member_view());
    }
}

/// Mark networking online and seed local state once both subscriptions apply.
pub(super) fn on_subscription_events(
    mut applied: ReadStdbSubscriptionAppliedMessage<SubKey>,
    mut errors: ReadStdbSubscriptionErrorMessage<SubKey>,
    conn: Option<Res<StdbConn>>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    mut state: ResMut<NetState>,
    mut game: ResMut<GameState>,
    mut board: ResMut<LobbyBoard>,
) {
    #[cfg(debug_assertions)]
    let paused = control.is_paused();
    #[cfg(not(debug_assertions))]
    let paused = false;
    for message in errors.read() {
        error!("SpacetimeDB subscription failed: {}", message.err);
        state.status = NetStatus::Connecting;
    }

    for message in applied.read() {
        if !message.is(&SubKey::Lobbies) && !message.is(&SubKey::Members) {
            continue;
        }
        state.status = NetStatus::Online;
        if let Some(conn) = conn.as_deref() {
            seed_from_cache(conn, &mut state, &mut board, &mut game, !paused);
        }
    }
}

/// Rebuild the lobby board and membership from the client's subscribed cache.
fn seed_from_cache(
    conn: &StdbConn,
    state: &mut NetState,
    board: &mut LobbyBoard,
    game: &mut GameState,
    apply_game: bool,
) {
    board.lobbies.clear();
    for row in conn.db().lobby_view().iter() {
        board.lobbies.insert(row.code.clone(), row);
    }
    board.members.clear();
    for row in conn.db().member_view().iter() {
        board.members.insert(row.identity, row);
    }

    let Some(identity) = state.identity else {
        return;
    };
    state.current_lobby = board
        .members
        .get(&identity)
        .map(|member| member.lobby_code.clone());
    if let Some(code) = state.current_lobby.clone() {
        if apply_game {
            if let Some(lobby) = board.lobbies.get(&code) {
                *game = game_from_lobby(lobby);
            }
        }
    }
}

/// Mirror lobby view row changes into the board and current game state.
pub(super) fn on_lobby_changes(
    mut changes: ReadTableChangeMessage<Lobby>,
    mut board: ResMut<LobbyBoard>,
    net: Res<NetState>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    mut game: ResMut<GameState>,
) {
    #[cfg(debug_assertions)]
    let paused = control.is_paused();
    #[cfg(not(debug_assertions))]
    let paused = false;
    for change in changes.read() {
        match change {
            TableChange::Insert { row, .. } | TableChange::Update { new: row, .. } => {
                let is_current = net.current_lobby.as_deref() == Some(row.code.as_str());
                let code = row.code.clone();
                board.lobbies.insert(code, row.clone());
                if is_current && !paused {
                    *game = game_from_lobby(row);
                }
            }
            TableChange::Delete { row, .. } => {
                board.lobbies.remove(&row.code);
            }
        }
    }
}

/// Mirror member row changes and track which lobby the caller is in.
pub(super) fn on_member_changes(
    mut changes: ReadTableChangeMessage<Member>,
    mut board: ResMut<LobbyBoard>,
    mut net: ResMut<NetState>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    mut game: ResMut<GameState>,
) {
    #[cfg(debug_assertions)]
    let paused = control.is_paused();
    #[cfg(not(debug_assertions))]
    let paused = false;
    let identity = net.identity;
    for change in changes.read() {
        match change {
            TableChange::Insert { row, .. } | TableChange::Update { new: row, .. } => {
                let own = Some(row.identity) == identity;
                let code = row.lobby_code.clone();
                board.members.insert(row.identity, row.clone());
                if own && net.current_lobby.as_deref() != Some(code.as_str()) {
                    info!("entered lobby {code}");
                    net.current_lobby = Some(code.clone());
                    if !paused {
                        if let Some(lobby) = board.lobbies.get(&code) {
                            *game = game_from_lobby(lobby);
                        }
                    }
                }
            }
            TableChange::Delete { row, .. } => {
                board.members.remove(&row.identity);
                if Some(row.identity) == identity {
                    info!("left lobby");
                    net.current_lobby = None;
                }
            }
        }
    }
}

/// Clear lobby state and schedule reconnection after a disconnect.
pub(super) fn on_disconnected(
    mut disconnected: ReadStdbDisconnectedMessage,
    mut state: ResMut<NetState>,
    mut board: ResMut<LobbyBoard>,
) {
    for message in disconnected.read() {
        match &message.result {
            Ok(DisconnectIntent::Requested) => {
                info!("disconnected from SpacetimeDB");
            }
            Ok(DisconnectIntent::Lost) => {
                warn!("lost SpacetimeDB connection; reconnecting");
            }
            Err(err) => {
                warn!("SpacetimeDB connection closed: {err}");
            }
        }
        state.status = NetStatus::Retrying;
        state.current_lobby = None;
        board.lobbies.clear();
        board.members.clear();
    }
}

/// Drop rejected tokens, retry without them, and fall back to offline when
/// retries are exhausted.
pub(super) fn on_connection_errors(
    mut errors: ReadStdbConnectErrorMessage,
    mut exhausted: ReadStdbReconnectExhaustedMessage,
    mut state: ResMut<NetState>,
    mut save: ResMut<SaveState>,
    mut cmds: StdbCmds<'_, '_>,
) {
    let mut retry_without_token = false;
    for message in errors.read() {
        debug!("SpacetimeDB connection attempt failed: {}", message.err);
        state.status = NetStatus::Retrying;
        state.current_lobby = None;
        if save.token.is_some() && is_auth_error(&message.err) {
            retry_without_token = true;
        }
    }
    if retry_without_token {
        // A saved token is signed by the server node that issued it. Local
        // nodes recreate their keys (for example when /tmp is cleared), and a
        // rejected token fails every retry with 401. Drop it so the node can
        // issue a fresh identity instead of retrying the dead token forever.
        warn!("SpacetimeDB rejected the saved access token; reconnecting as a new identity");
        save.token = None;
        save.dirty = true;
        cmds.clear_token();
        cmds.connect(StdbConnectOptions::default());
    }
    for _ in exhausted.read() {
        warn!("gave up reconnecting to SpacetimeDB");
        state.status = NetStatus::Offline;
        state.current_lobby = None;
    }
}

/// Whether an SDK error looks like an authentication failure.
fn is_auth_error(err: &spacetimedb_sdk::Error) -> bool {
    is_auth_error_message(&err.to_string())
}

/// Whether an error string describes a rejected or malformed access token.
fn is_auth_error_message(message: &str) -> bool {
    let message = message.to_ascii_lowercase();
    message.contains("http error: 400")
        || message.contains("http error: 401")
        || message.contains("http error: 403")
        || message.contains("invalid token")
        || message.contains("token cannot be represented")
}

/// Send a server lobby tick once per second while in a lobby and not paused.
pub(super) fn tick_lobby(
    time: Res<Time<Real>>,
    #[cfg(debug_assertions)] control: Res<SimulationControl>,
    mut state: ResMut<NetState>,
    conn: Option<Res<StdbConn>>,
) {
    #[cfg(debug_assertions)]
    if control.is_paused() {
        return;
    }
    state.tick_timer.tick(time.delta());
    if state.status != NetStatus::Online || state.current_lobby.is_none() {
        return;
    }
    if !state.tick_timer.just_finished() {
        return;
    }
    let Some(conn) = conn.as_ref() else {
        return;
    };
    if !conn.is_active() {
        return;
    }
    if let Err(err) = actions::tick_lobby(conn) {
        warn!("could not send tick_lobby: {err}");
    }
}

/// Four uppercase hex digits derived from the identity for default callsigns.
fn short_identity(identity: &Identity) -> String {
    // SpacetimeDB identities share a fixed leading prefix, so take the next
    // four hex digits to give each engineer a distinct default callsign.
    identity
        .to_abbreviated_hex()
        .to_string()
        .chars()
        .skip(4)
        .take(4)
        .collect::<String>()
        .to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_names_are_short_and_uppercase() {
        let identity =
            Identity::from_hex("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
                .unwrap();
        let short = short_identity(&identity);
        assert_eq!(short, "4567");
        assert_eq!(short, short.to_uppercase());
    }

    #[test]
    fn rejected_tokens_are_recognised() {
        assert!(is_auth_error_message(
            "Failed to connect: Failed to initiate WebSocket connection: HTTP error: 401 Unauthorized"
        ));
        assert!(is_auth_error_message(
            "Token cannot be represented as an HTTP authorization header"
        ));
        assert!(!is_auth_error_message(
            "Failed to connect: Failed to initiate WebSocket connection: Connection refused"
        ));
    }
}

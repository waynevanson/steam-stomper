//! Optional SpacetimeDB integration.
//!
//! The connection runs on a dedicated thread and never blocks the game. The
//! client mirrors run summaries to a public "Rail Board"; when no server is
//! reachable the whole game stays playable offline.

use std::{
    cmp::Reverse,
    env,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::Duration,
};

use bevy::prelude::*;
use spacetimedb_sdk::{DbContext, Table, TableWithPrimaryKey};

use crate::module_bindings::{
    journey_log_table::JourneyLogTableAccess, player_profile_table::PlayerProfileTableAccess,
    record_journey, sync_profile, DbConnection, JourneyLog, PlayerProfile,
};
use crate::progress::Progress;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OnlineStatus {
    #[default]
    Connecting,
    Online,
    Offline,
}

#[derive(Debug, Clone, Default)]
pub struct OnlineProfile {
    pub identity: String,
    pub callsign: String,
    pub highest_ranch: u8,
    pub best_sparks: u16,
    pub total_cash: u32,
    pub train_stage: u8,
    pub completed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct OnlineJourney {
    pub id: u64,
    pub callsign: String,
    pub ranch_index: u8,
    pub sparks: u16,
    pub payout: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Board {
    pub generation: u64,
    pub profiles: Vec<OnlineProfile>,
    pub journeys: Vec<OnlineJourney>,
}

#[derive(Debug, Clone, Default)]
pub struct ConnectionInfo {
    pub status: OnlineStatus,
    pub message: String,
}

/// Snapshot consumed by the UI. Updated on a throttled system poll.
#[derive(Resource, Debug, Clone, Default)]
pub struct OnlineView {
    pub status: OnlineStatus,
    pub message: String,
    pub generation: u64,
    pub profiles: Vec<OnlineProfile>,
    pub journeys: Vec<OnlineJourney>,
}

#[derive(Resource)]
pub struct Online {
    board: Arc<Mutex<Board>>,
    info: Arc<Mutex<ConnectionInfo>>,
    commands: mpsc::Sender<WorkerCommand>,
}

enum WorkerCommand {
    SyncProfile {
        callsign: String,
        highest_ranch: u8,
        best_sparks: u16,
        total_cash: u32,
        train_stage: u8,
        completed: bool,
    },
    RecordJourney {
        callsign: String,
        ranch_index: u8,
        sparks: u16,
        payout: u32,
    },
}

impl Online {
    pub fn snapshot(&self) -> (Board, ConnectionInfo) {
        let board = self.board.lock().map(|b| b.clone()).unwrap_or_default();
        let info = self.info.lock().map(|i| i.clone()).unwrap_or_default();
        (board, info)
    }

    pub fn sync_profile(&self, progress: &Progress) {
        let _ = self.commands.send(WorkerCommand::SyncProfile {
            callsign: progress.callsign.clone(),
            highest_ranch: progress.online_highest_ranch(),
            best_sparks: progress.best_sparks,
            total_cash: progress.cash,
            train_stage: progress.stage,
            completed: progress.completed,
        });
    }

    pub fn record_journey(&self, callsign: &str, ranch_index: u8, sparks: u16, payout: u32) {
        let _ = self.commands.send(WorkerCommand::RecordJourney {
            callsign: callsign.to_string(),
            ranch_index,
            sparks,
            payout,
        });
    }
}

/// Startup system: spin up the worker, or stay politely offline.
pub fn start_online(mut commands: Commands) {
    let board = Arc::new(Mutex::new(Board::default()));
    let info = Arc::new(Mutex::new(ConnectionInfo {
        status: OnlineStatus::Connecting,
        message: "connecting to the local line".to_string(),
    }));

    if env::var("TRAIN_RANCH_OFFLINE").is_ok_and(|v| v != "0") {
        if let Ok(mut i) = info.lock() {
            i.status = OnlineStatus::Offline;
            i.message = "offline mode requested".to_string();
        }
        let (tx, _rx) = mpsc::channel();
        commands.insert_resource(Online {
            board,
            info,
            commands: tx,
        });
        commands.insert_resource(OnlineView::default());
        return;
    }

    let (tx, rx) = mpsc::channel();
    let worker_board = board.clone();
    let worker_info = info.clone();

    thread::Builder::new()
        .name("train-ranch-spacetime".to_string())
        .spawn(move || run_worker(worker_board, worker_info, rx))
        .expect("could not start SpacetimeDB worker thread");

    commands.insert_resource(Online {
        board,
        info,
        commands: tx,
    });
    commands.insert_resource(OnlineView::default());
}

fn run_worker(
    board: Arc<Mutex<Board>>,
    info: Arc<Mutex<ConnectionInfo>>,
    rx: mpsc::Receiver<WorkerCommand>,
) {
    let uri = env::var("TRAIN_RANCH_URI").unwrap_or_else(|_| "http://127.0.0.1:3000".to_string());
    let database = env::var("TRAIN_RANCH_DB").unwrap_or_else(|_| "train-ranch".to_string());

    let connect_board = board.clone();
    let connect_info = info.clone();
    let error_info = info.clone();
    let disconnect_info = info.clone();
    let error_uri = uri.clone();

    let connection = match DbConnection::builder()
        .with_uri(&uri)
        .with_database_name(&database)
        .on_connect(move |ctx, _identity, _token| {
            set_info(
                &connect_info,
                OnlineStatus::Online,
                format!("connected to {database}"),
            );

            register_callbacks(ctx, &connect_board);

            let _ = ctx
                .subscription_builder()
                .on_applied(|_ctx| {})
                .on_error(|_ctx, err| {
                    eprintln!("Train Ranch subscription error: {err}");
                })
                .subscribe([
                    "SELECT * FROM player_profile".to_string(),
                    "SELECT * FROM journey_log".to_string(),
                ]);
        })
        .on_connect_error(move |_ctx, err, _reconnect| {
            set_info(
                &error_info,
                OnlineStatus::Offline,
                format!("no server at {error_uri}: {err}"),
            );
        })
        .on_disconnect(move |_ctx, err, _reconnect| {
            set_info(
                &disconnect_info,
                OnlineStatus::Offline,
                err.map(|e| format!("disconnected: {e}"))
                    .unwrap_or_else(|| "disconnected".to_string()),
            );
        })
        .build()
    {
        Ok(connection) => connection,
        Err(err) => {
            set_info(
                &info,
                OnlineStatus::Offline,
                format!("could not connect to {uri}: {err}"),
            );
            return;
        }
    };

    while connection.is_active() {
        if let Err(err) = connection.frame_tick() {
            set_info(
                &info,
                OnlineStatus::Offline,
                format!("connection lost: {err}"),
            );
            break;
        }

        while let Ok(command) = rx.try_recv() {
            match command {
                WorkerCommand::SyncProfile {
                    callsign,
                    highest_ranch,
                    best_sparks,
                    total_cash,
                    train_stage,
                    completed,
                } => {
                    if let Err(err) = connection.reducers.sync_profile(
                        callsign,
                        highest_ranch,
                        best_sparks,
                        total_cash,
                        train_stage,
                        completed,
                    ) {
                        eprintln!("Train Ranch: could not sync profile: {err}");
                    }
                }
                WorkerCommand::RecordJourney {
                    callsign,
                    ranch_index,
                    sparks,
                    payout,
                } => {
                    if let Err(err) =
                        connection
                            .reducers
                            .record_journey(callsign, ranch_index, sparks, payout)
                    {
                        eprintln!("Train Ranch: could not record journey: {err}");
                    }
                }
            }
        }

        thread::sleep(Duration::from_millis(16));
    }

    set_info(
        &info,
        OnlineStatus::Offline,
        "the rail board is quiet".to_string(),
    );
}

fn register_callbacks(ctx: &DbConnection, board: &Arc<Mutex<Board>>) {
    let profile_table = ctx.db.player_profile();

    let b = board.clone();
    profile_table.on_insert(move |_ctx, row| {
        upsert_profile(&b, OnlineProfile::from_row(row));
    });

    let b = board.clone();
    profile_table.on_update(move |_ctx, _old, row| {
        upsert_profile(&b, OnlineProfile::from_row(row));
    });

    let b = board.clone();
    profile_table.on_delete(move |_ctx, row| {
        let key = identity_key(&row.identity);
        if let Ok(mut board) = b.lock() {
            board.profiles.retain(|p| p.identity != key);
            board.generation = board.generation.wrapping_add(1);
        }
    });

    let journey_table = ctx.db.journey_log();

    let b = board.clone();
    journey_table.on_insert(move |_ctx, row| {
        let journey = OnlineJourney::from_row(row);
        if let Ok(mut board) = b.lock() {
            board.journeys.retain(|j| j.id != journey.id);
            board.journeys.push(journey);
            board.journeys.sort_by_key(|journey| Reverse(journey.id));
            board.journeys.truncate(24);
            board.generation = board.generation.wrapping_add(1);
        }
    });

    let b = board.clone();
    journey_table.on_delete(move |_ctx, row| {
        if let Ok(mut board) = b.lock() {
            board.journeys.retain(|j| j.id != row.id);
            board.generation = board.generation.wrapping_add(1);
        }
    });
}

impl OnlineProfile {
    fn from_row(row: &PlayerProfile) -> Self {
        Self {
            identity: identity_key(&row.identity),
            callsign: row.callsign.clone(),
            highest_ranch: row.highest_ranch,
            best_sparks: row.best_sparks,
            total_cash: row.total_cash,
            train_stage: row.train_stage,
            completed: row.completed,
        }
    }
}

impl OnlineJourney {
    fn from_row(row: &JourneyLog) -> Self {
        Self {
            id: row.id,
            callsign: row.callsign.clone(),
            ranch_index: row.ranch_index,
            sparks: row.sparks,
            payout: row.payout,
        }
    }
}

fn identity_key(identity: &spacetimedb_sdk::Identity) -> String {
    format!("{identity:?}")
}

fn upsert_profile(board: &Arc<Mutex<Board>>, profile: OnlineProfile) {
    if let Ok(mut board) = board.lock() {
        if let Some(existing) = board
            .profiles
            .iter_mut()
            .find(|p| p.identity == profile.identity)
        {
            *existing = profile;
        } else {
            board.profiles.push(profile);
        }
        board.generation = board.generation.wrapping_add(1);
    }
}

fn set_info(info: &Arc<Mutex<ConnectionInfo>>, status: OnlineStatus, message: String) {
    if let Ok(mut info) = info.lock() {
        info.status = status;
        info.message = message;
    }
}

/// Copy the worker's snapshot into a Bevy resource for the UI.
pub fn poll_online(online: Option<Res<Online>>, mut view: ResMut<OnlineView>) {
    let Some(online) = online else {
        return;
    };
    let (board, info) = online.snapshot();
    if board.generation != view.generation
        || info.status != view.status
        || info.message != view.message
    {
        view.generation = board.generation;
        view.profiles = board.profiles;
        view.journeys = board.journeys;
        view.status = info.status;
        view.message = info.message;
    }
}

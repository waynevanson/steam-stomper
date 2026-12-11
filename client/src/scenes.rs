//! Every screen is a comic panel. Panels are rebuilt on state entry; there is
//! no tweening between them.

use bevy::prelude::*;

use crate::{
    art, data,
    online::{Online, OnlineStatus, OnlineView},
    progress::{self, Progress, UpgradeKind},
    run::{ChemistryState, JourneyOutcome, RunState, VisitState},
    state::{InputLock, Scene},
    theme::{self, Fonts},
    ui,
};

pub struct ScenesPlugin;

impl Plugin for ScenesPlugin {
    fn build(&self, app: &mut App) {
        for scene in [
            Scene::Boot,
            Scene::AgeGate,
            Scene::Title,
            Scene::Journey,
            Scene::Arrival,
            Scene::Parlor,
            Scene::TalkReaction,
            Scene::Consent,
            Scene::Chemistry,
            Scene::Payout,
            Scene::Upgrade,
            Scene::Ending,
            Scene::Stranded,
            Scene::ColdShoulder,
        ] {
            app.add_systems(OnEnter(scene), crate::state::arm_input_lock);
        }

        app.add_systems(OnEnter(Scene::Boot), setup_boot)
            .add_systems(OnEnter(Scene::AgeGate), setup_age_gate)
            .add_systems(OnEnter(Scene::Title), setup_title)
            .add_systems(OnEnter(Scene::Journey), setup_journey)
            .add_systems(OnEnter(Scene::Arrival), setup_arrival)
            .add_systems(OnEnter(Scene::Parlor), setup_parlor)
            .add_systems(OnEnter(Scene::TalkReaction), setup_reaction)
            .add_systems(OnEnter(Scene::Consent), setup_consent)
            .add_systems(OnEnter(Scene::Chemistry), setup_chemistry)
            .add_systems(OnEnter(Scene::Payout), setup_payout)
            .add_systems(OnEnter(Scene::Upgrade), setup_upgrade)
            .add_systems(OnEnter(Scene::Ending), setup_ending)
            .add_systems(OnEnter(Scene::Stranded), setup_stranded)
            .add_systems(OnEnter(Scene::ColdShoulder), setup_cold_shoulder)
            .add_systems(Update, boot_input.run_if(in_state(Scene::Boot)))
            .add_systems(Update, age_gate_input.run_if(in_state(Scene::AgeGate)))
            .add_systems(Update, title_input.run_if(in_state(Scene::Title)))
            .add_systems(
                Update,
                (journey_input, advance_journey, update_journey_hud)
                    .chain()
                    .run_if(in_state(Scene::Journey)),
            )
            .add_systems(Update, arrival_input.run_if(in_state(Scene::Arrival)))
            .add_systems(
                Update,
                (parlor_input, highlight_talk_choice)
                    .chain()
                    .run_if(in_state(Scene::Parlor)),
            )
            .add_systems(Update, reaction_input.run_if(in_state(Scene::TalkReaction)))
            .add_systems(Update, consent_input.run_if(in_state(Scene::Consent)))
            .add_systems(
                Update,
                (chemistry_input, update_chemistry_hud)
                    .chain()
                    .run_if(in_state(Scene::Chemistry)),
            )
            .add_systems(Update, payout_input.run_if(in_state(Scene::Payout)))
            .add_systems(
                Update,
                (upgrade_input, update_upgrade_hud)
                    .chain()
                    .run_if(in_state(Scene::Upgrade)),
            )
            .add_systems(Update, ending_input.run_if(in_state(Scene::Ending)))
            .add_systems(Update, stranded_input.run_if(in_state(Scene::Stranded)))
            .add_systems(
                Update,
                cold_shoulder_input.run_if(in_state(Scene::ColdShoulder)),
            )
            .add_systems(Update, update_board_hud);
    }
}

// ---------------------------------------------------------------------------
// UI markers
// ---------------------------------------------------------------------------

#[derive(Component, Clone, Copy)]
enum LiveText {
    JourneyCoal,
    JourneyPressure,
    JourneyDistance,
    JourneySpeed,
    JourneyMessage,
    ChemTrust,
    ChemSparks,
    ChemPartner,
    ChemMessage,
    Cash,
    Offer(usize),
    Install,
    Board,
}

#[derive(Component, Clone, Copy)]
enum HudFill {
    JourneyCoal,
    JourneyPressure,
    JourneyDistance,
    ChemTrust,
    ChemSparks,
}

#[derive(Component)]
struct TalkChoice(usize);

// ---------------------------------------------------------------------------
// Small shared helpers
// ---------------------------------------------------------------------------

fn confirm(keys: &ButtonInput<KeyCode>) -> bool {
    keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter)
}

fn digit_choice(keys: &ButtonInput<KeyCode>) -> Option<usize> {
    let pairs = [
        (KeyCode::Digit1, KeyCode::Numpad1),
        (KeyCode::Digit2, KeyCode::Numpad2),
        (KeyCode::Digit3, KeyCode::Numpad3),
    ];
    pairs
        .into_iter()
        .position(|(top, pad)| keys.just_pressed(top) || keys.just_pressed(pad))
}

fn board_summary(view: &OnlineView) -> String {
    let status = match view.status {
        OnlineStatus::Connecting => "CONNECTING",
        OnlineStatus::Online => "ONLINE",
        OnlineStatus::Offline => "OFFLINE",
    };
    let leader = view.profiles.iter().max_by_key(|profile| {
        (
            profile.best_sparks,
            profile.highest_ranch,
            profile.total_cash,
        )
    });

    let mut summary = match leader {
        Some(profile) => format!(
            "RAIL BOARD // {status} // LEADER: {} — {} SPARKS / STOP {} / STAGE {} {}",
            profile.callsign,
            profile.best_sparks,
            profile.highest_ranch + 1,
            profile.train_stage + 1,
            if profile.completed { "DONE" } else { "ON LINE" }
        ),
        None => format!("RAIL BOARD // {status} // NO PUBLIC RUNS POSTED YET"),
    };

    if let Some(journey) = view.journeys.iter().max_by_key(|journey| journey.id) {
        summary.push_str(&format!(
            "\nLAST: {} — {} SPARKS AT STOP {} (${})",
            journey.callsign,
            journey.sparks,
            journey.ranch_index + 1,
            journey.payout
        ));
    }

    summary
}

fn update_board_hud(view: Res<OnlineView>, mut texts: Query<(&LiveText, &mut Text)>) {
    for (marker, mut text) in &mut texts {
        if matches!(marker, LiveText::Board) {
            text.0 = board_summary(&view);
        }
    }
}

fn save_and_sync(progress: &Progress, online: Option<&Online>) {
    progress::save_progress(progress);
    if let Some(online) = online {
        online.sync_profile(progress);
    }
}

fn launch_journey(
    run: &mut RunState,
    progress: &mut Progress,
    online: Option<&Online>,
    next: &mut NextState<Scene>,
) {
    run.begin_journey(progress);
    save_and_sync(progress, online);
    next.set(Scene::Journey);
}

fn center_row(parent: &mut ChildSpawnerCommands) -> Entity {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .id()
}

fn landscape(
    parent: &mut ChildSpawnerCommands,
    stage_index: u8,
    bg: Color,
    height: f32,
    train_x: f32,
    train_scale: f32,
) -> Entity {
    let stage = data::stage(stage_index);
    let accent = art::tuple(stage.accent);
    let frame = ui::art_frame(parent, Val::Px(1000.0), Val::Px(height), bg);

    parent.commands().entity(frame).with_children(|p| {
        let horizon = height - 18.0;

        ui::circle(p, 842.0, 14.0, 62.0, accent);
        ui::circle(p, 862.0, 34.0, 18.0, accent);

        ui::comic_rect(p, -80.0, horizon - 112.0, 560.0, 150.0, theme::SHADOW, 76.0);
        ui::comic_rect(
            p,
            390.0,
            horizon - 138.0,
            500.0,
            180.0,
            theme::RUST_DARK,
            94.0,
        );
        ui::comic_rect(p, 760.0, horizon - 86.0, 330.0, 130.0, theme::SHADOW, 58.0);
        ui::abs(p, 0.0, horizon - 30.0, 1000.0, 34.0, theme::MUSTARD);

        ui::abs(p, 0.0, horizon, 1000.0, 7.0, theme::INK);
        for i in 0..24 {
            ui::abs(
                p,
                i as f32 * 44.0,
                horizon + 7.0,
                20.0,
                5.0,
                theme::INK_SOFT,
            );
        }

        art::train(
            p,
            train_x,
            horizon - 150.0 * train_scale,
            train_scale,
            stage_index,
        );

        // Telegraph poles keep the horizon busy without animating anything.
        for i in 0..5 {
            let x = 80.0 + i as f32 * 210.0;
            ui::abs(p, x, horizon - 130.0, 6.0, 130.0, theme::INK_SOFT);
            ui::abs(p, x - 14.0, horizon - 122.0, 34.0, 5.0, theme::INK_SOFT);
        }
    });

    frame
}

fn person_column(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    person: &data::Person,
    size: f32,
    show_stats: bool,
) -> Entity {
    let col = art::person_card(parent, person, size);

    parent.commands().entity(col).with_children(|c| {
        ui::text(c, fonts, person.name, 14.0, theme::INK, true);
        ui::text(c, fonts, person.role, 10.0, theme::INK_SOFT, false);
        if show_stats {
            ui::text(
                c,
                fonts,
                format!(
                    "STYLE {}  BUFF {}  WIT {}  HEART {}",
                    person.stats[0], person.stats[1], person.stats[2], person.stats[3]
                ),
                10.0,
                theme::RUST_DARK,
                true,
            );
        }
    });

    col
}

fn quote_box(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    speaker: &str,
    body: &str,
    wrap_width: f32,
    bg: Color,
) -> Entity {
    let card = parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(11.0)),
                border: UiRect::all(Val::Px(3.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(theme::INK),
        ))
        .id();

    parent.commands().entity(card).with_children(|c| {
        ui::text(c, fonts, speaker, 13.0, theme::RUST, true);
        ui::wrapped_text(c, fonts, body, 20.0, theme::INK, false, wrap_width);
    });

    card
}

fn live_box(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    initial: &str,
    marker: LiveText,
    bg: Color,
    wrap_width: f32,
) -> Entity {
    let card = parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(theme::INK),
        ))
        .id();

    parent.commands().entity(card).with_children(|c| {
        let value = ui::wrapped_text(c, fonts, initial, 18.0, theme::INK, false, wrap_width);
        c.commands().entity(value).insert(marker);
    });

    card
}

// ---------------------------------------------------------------------------
// Boot / age gate / title
// ---------------------------------------------------------------------------

fn setup_boot(mut commands: Commands, fonts: Res<Fonts>, progress: Res<Progress>) {
    let page = ui::page(&mut commands, Scene::Boot);
    commands.entity(page).with_children(|p| {
        ui::header(p, &fonts, "TRAIN RANCH", "A COMIC IN SIX STOPS");
        ui::rule(p, 3.0);
        let center = center_row(p);
        p.commands().entity(center).with_children(|c| {
            landscape(c, progress.stage, theme::SKY, 224.0, 80.0, 0.84);
        });
        ui::caption(
            p,
            &fonts,
            "Drive a steam train. Stoke the fire. Meet the ranchers at the end of the line. \
             Keep the small talk warm and the boiler warmer. Six stops, one ridiculous engine, \
             and a future made of faster rails.",
            theme::PAPER_LIGHT,
        );
        ui::action_row(
            p,
            &fonts,
            "ENTER",
            "OPEN THE COVER",
            theme::MUSTARD,
            theme::GOLD,
        );
        ui::hint_line(
            p,
            &fonts,
            &[("ESC", "quit"), ("SAVE", "auto after every arrival")],
            theme::INK_SOFT,
        );
    });
}

fn boot_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    progress: Res<Progress>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() || !confirm(&keys) {
        return;
    }
    next.set(if progress.age_ack {
        Scene::Title
    } else {
        Scene::AgeGate
    });
}

fn setup_age_gate(mut commands: Commands, fonts: Res<Fonts>) {
    let page = ui::page(&mut commands, Scene::AgeGate);
    commands.entity(page).with_children(|p| {
        ui::header(p, &fonts, "TRAIN RANCH", "ADULTS ONLY");
        ui::rule(p, 3.0);
        ui::spacer(p, 18.0);
        ui::caption(
            p,
            &fonts,
            "This is a flirty, suggestive comedy for adults. It contains innuendo, \
             swearing, and a steam engine with no sense of shame. It does not depict \
             explicit acts: the camera stays on the curtains, the sparks, and the \
             aftermath.",
            theme::PAPER_LIGHT,
        );
        ui::spacer(p, 8.0);
        ui::caption(
            p,
            &fonts,
            "Every character is an adult. Every encounter is consensual, and anyone can \
             change their mind at any point. Ranch owners and their cowboys are people, \
             not prizes.",
            theme::CREAM,
        );
        ui::spacer(p, 16.0);
        ui::key_value(p, &fonts, "AGE", "18 OR OLDER");
        ui::key_value(p, &fonts, "CONTENT", "SUGGESTIVE · NOT EXPLICIT");
        ui::key_value(p, &fonts, "CONSENT", "ALWAYS, EVERY TIME");
        ui::spacer(p, 16.0);
        ui::action_row(
            p,
            &fonts,
            "ENTER",
            "I AM 18+ AND I WANT TO CLIMB ABOARD",
            theme::MUSTARD,
            theme::GOLD,
        );
        ui::hint_line(
            p,
            &fonts,
            &[
                ("ESC", "quit"),
                ("NOTE", "you can stop playing whenever you like"),
            ],
            theme::INK_SOFT,
        );
    });
}

fn age_gate_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    mut progress: ResMut<Progress>,
    online: Option<Res<Online>>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() || !confirm(&keys) {
        return;
    }
    progress.age_ack = true;
    save_and_sync(&progress, online.as_deref());
    next.set(Scene::Title);
}

fn setup_title(
    mut commands: Commands,
    fonts: Res<Fonts>,
    progress: Res<Progress>,
    view: Res<OnlineView>,
) {
    let stop = progress.ranch_index.min(data::RANCH_COUNT as u8 - 1) + 1;
    let stage = progress.stage_spec();
    let next_ranch = progress.next_ranch();
    let page = ui::page(&mut commands, Scene::Title);

    commands.entity(page).with_children(|p| {
        ui::header(
            p,
            &fonts,
            "TRAIN RANCH",
            if progress.completed {
                "THE LINE IS COMPLETE".to_string()
            } else {
                format!("STOP {stop} OF 6 · {}", next_ranch.name)
            },
        );
        let center = center_row(p);
        p.commands().entity(center).with_children(|c| {
            landscape(c, progress.stage, theme::SKY, 208.0, 70.0, 0.78);
        });
        ui::stats_strip(
            p,
            &fonts,
            &[
                ("CALLSIGN", progress.callsign.clone()),
                ("BANKROLL", format!("${}", progress.cash)),
                ("ENGINE", stage.name.to_string()),
                ("BEST SPARKS", progress.best_sparks.to_string()),
            ],
        );
        ui::caption(
            p,
            &fonts,
            format!("{} — {}", stage.tagline, next_ranch.subtitle),
            theme::PAPER_LIGHT,
        );
        ui::action_row(
            p,
            &fonts,
            "ENTER",
            if progress.completed {
                "READ THE LAST PANEL"
            } else {
                "PULL THE THROTTLE"
            },
            theme::MUSTARD,
            theme::GOLD,
        );
        let board = ui::text(
            p,
            &fonts,
            board_summary(&view),
            13.0,
            theme::INK_SOFT,
            false,
        );
        p.commands().entity(board).insert(LiveText::Board);
        ui::hint_line(
            p,
            &fonts,
            &[("R", "new run"), ("ESC", "quit"), ("SAVE", "automatic")],
            theme::INK_SOFT,
        );
    });
}

fn title_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    mut progress: ResMut<Progress>,
    mut run: ResMut<RunState>,
    online: Option<Res<Online>>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() {
        return;
    }

    if keys.just_pressed(KeyCode::KeyR) {
        *progress = progress.fresh_run_keeping_identity();
        launch_journey(&mut run, &mut progress, online.as_deref(), &mut next);
        return;
    }

    if confirm(&keys) {
        if progress.completed {
            next.set(Scene::Ending);
        } else {
            launch_journey(&mut run, &mut progress, online.as_deref(), &mut next);
        }
    }
}

// ---------------------------------------------------------------------------
// Journey
// ---------------------------------------------------------------------------

fn setup_journey(
    mut commands: Commands,
    fonts: Res<Fonts>,
    progress: Res<Progress>,
    run: Res<RunState>,
) {
    let ranch = data::ranch(progress.ranch_index);
    let journey = &run.journey;
    let page = ui::page(&mut commands, Scene::Journey);

    commands.entity(page).with_children(|p| {
        ui::header(
            p,
            &fonts,
            "RUNNING THE LINE",
            format!(
                "STOP {} · {}",
                progress.ranch_index.min(data::RANCH_COUNT as u8 - 1) + 1,
                ranch.name
            ),
        );
        let center = center_row(p);
        p.commands().entity(center).with_children(|c| {
            landscape(
                c,
                progress.stage,
                art::tuple(ranch.art.sky),
                236.0,
                70.0,
                0.86,
            );
        });

        let (_, coal_value) = ui::gauge(
            p,
            &fonts,
            "COAL",
            theme::MUSTARD,
            journey.coal_fraction(),
            format!("{}/{}", journey.coal, journey.coal_cap),
            360.0,
            HudFill::JourneyCoal,
        );
        p.commands()
            .entity(coal_value)
            .insert(LiveText::JourneyCoal);

        let (_, pressure_value) = ui::gauge(
            p,
            &fonts,
            "PRESSURE",
            theme::RUST,
            journey.pressure_fraction(),
            format!("{:.0}", journey.pressure),
            360.0,
            HudFill::JourneyPressure,
        );
        p.commands()
            .entity(pressure_value)
            .insert(LiveText::JourneyPressure);

        let (_, distance_value) = ui::gauge(
            p,
            &fonts,
            "DISTANCE",
            theme::TEAL,
            journey.progress_fraction(),
            format!("{:.0}/{:.0}", journey.distance, journey.goal),
            360.0,
            HudFill::JourneyDistance,
        );
        p.commands()
            .entity(distance_value)
            .insert(LiveText::JourneyDistance);

        let speed = ui::text(
            p,
            &fonts,
            format!(
                "SPEED {:.0} · THROTTLE {}/3 · BOILER {:.0}%",
                journey.speed,
                journey.throttle,
                journey.pressure_fraction() * 100.0
            ),
            15.0,
            theme::RUST_DARK,
            true,
        );
        p.commands().entity(speed).insert(LiveText::JourneySpeed);

        live_box(
            p,
            &fonts,
            &journey.message,
            LiveText::JourneyMessage,
            theme::CREAM,
            1050.0,
        );

        ui::hint_line(
            p,
            &fonts,
            &[
                ("SPACE", "hold to shovel coal"),
                ("↑/↓", "throttle"),
                ("ENTER", "arrive when the gauge is full"),
            ],
            theme::INK_SOFT,
        );
    });
}

fn journey_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    mut run: ResMut<RunState>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() {
        return;
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        run.journey.throttle = (run.journey.throttle + 1).min(3);
        run.journey.message = format!("Throttle: {}/3.", run.journey.throttle);
    }
    if keys.just_pressed(KeyCode::ArrowDown) {
        run.journey.throttle = run.journey.throttle.saturating_sub(1);
        run.journey.message = format!("Throttle: {}/3.", run.journey.throttle);
    }
    if confirm(&keys) && run.journey.arrived {
        next.set(Scene::Arrival);
    } else if confirm(&keys) {
        run.journey.message = "Not there yet. Keep the fire hot and the wheels turning.".into();
    }
}

fn advance_journey(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    progress: Res<Progress>,
    mut run: ResMut<RunState>,
    mut next: ResMut<NextState<Scene>>,
) {
    let shoveling = lock.ready() && keys.pressed(KeyCode::Space);
    let destination = data::ranch(progress.ranch_index).name;
    match run.journey.tick(time.delta_secs(), shoveling, destination) {
        JourneyOutcome::Running | JourneyOutcome::Arrived => {}
        JourneyOutcome::Stranded => next.set(Scene::Stranded),
    }
}

fn update_journey_hud(
    run: Res<RunState>,
    mut texts: Query<(&LiveText, &mut Text)>,
    mut fills: Query<(&HudFill, &mut Node)>,
) {
    let journey = &run.journey;
    for (marker, mut text) in &mut texts {
        match marker {
            LiveText::JourneyCoal => {
                text.0 = format!("{}/{}", journey.coal, journey.coal_cap);
            }
            LiveText::JourneyPressure => {
                text.0 = format!("{:.0}/{:.0}", journey.pressure, journey.pressure_cap);
            }
            LiveText::JourneyDistance => {
                text.0 = format!("{:.0}/{:.0}", journey.distance, journey.goal);
            }
            LiveText::JourneySpeed => {
                text.0 = format!(
                    "SPEED {:.0} · THROTTLE {}/3 · BOILER {:.0}%",
                    journey.speed,
                    journey.throttle,
                    journey.pressure_fraction() * 100.0
                );
            }
            LiveText::JourneyMessage => text.0 = journey.message.clone(),
            _ => {}
        }
    }
    for (marker, mut node) in &mut fills {
        let fraction = match marker {
            HudFill::JourneyCoal => journey.coal_fraction(),
            HudFill::JourneyPressure => journey.pressure_fraction(),
            HudFill::JourneyDistance => journey.progress_fraction(),
            _ => continue,
        };
        node.width = Val::Percent(fraction * 100.0);
    }
}

// ---------------------------------------------------------------------------
// Arrival / small talk
// ---------------------------------------------------------------------------

fn setup_arrival(mut commands: Commands, fonts: Res<Fonts>, progress: Res<Progress>) {
    let ranch = data::ranch(progress.ranch_index);
    let page = ui::page(&mut commands, Scene::Arrival);

    commands.entity(page).with_children(|p| {
        ui::header(p, &fonts, "ARRIVAL", ranch.subtitle);
        let center = center_row(p);
        p.commands().entity(center).with_children(|c| {
            art::ranch_art(c, ranch, Val::Px(1000.0), Val::Px(280.0));
        });
        ui::caption(p, &fonts, ranch.intro, theme::PAPER_LIGHT);
        ui::action_row(
            p,
            &fonts,
            "ENTER",
            format!("STEP DOWN AND FIND {}", ranch.owner.name),
            theme::MUSTARD,
            theme::GOLD,
        );
        ui::hint_line(
            p,
            &fonts,
            &[
                ("SPARKS", "banked at the platform"),
                ("CREW", "the whole ranch is home"),
                ("ESC", "quit"),
            ],
            theme::INK_SOFT,
        );
    });
}

fn arrival_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    mut run: ResMut<RunState>,
    mut next: ResMut<NextState<Scene>>,
) {
    if lock.ready() && confirm(&keys) {
        run.begin_visit();
        next.set(Scene::Parlor);
    }
}

fn setup_parlor(
    mut commands: Commands,
    fonts: Res<Fonts>,
    progress: Res<Progress>,
    run: Res<RunState>,
) {
    let ranch = data::ranch(progress.ranch_index);
    let card_index = run
        .visit
        .card_index
        .min(ranch.cards.len().saturating_sub(1));
    let card = &ranch.cards[card_index];
    let page = ui::page(&mut commands, Scene::Parlor);

    commands.entity(page).with_children(|p| {
        ui::header(
            p,
            &fonts,
            "SMALL TALK",
            format!(
                "CARD {}/{} · RAPPORT {:+} (NEEDS {:+})",
                card_index + 1,
                ranch.cards.len(),
                run.visit.rapport,
                VisitState::rapport_needed(progress.ranch_index)
            ),
        );
        let body = ui::row(p, 18.0);
        p.commands().entity(body).with_children(|r| {
            let left = r
                .spawn(Node {
                    width: Val::Px(190.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(5.0),
                    flex_shrink: 0.0,
                    ..default()
                })
                .id();
            r.commands().entity(left).with_children(|l| {
                art::portrait(l, &ranch.owner, 166.0);
                ui::text(l, &fonts, ranch.owner.name, 15.0, theme::INK, true);
                ui::text(l, &fonts, ranch.owner.role, 10.0, theme::INK_SOFT, false);
            });

            let right = r
                .spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .id();
            r.commands().entity(right).with_children(|c| {
                quote_box(
                    c,
                    &fonts,
                    ranch.owner.name,
                    card.prompt,
                    700.0,
                    theme::CREAM,
                );
                for (i, option) in card.options.iter().enumerate() {
                    let selected = i == run.visit.selection;
                    let row = ui::action_row(
                        c,
                        &fonts,
                        &format!("{}", i + 1),
                        option.text,
                        if selected {
                            theme::GOLD
                        } else {
                            theme::PAPER_LIGHT
                        },
                        theme::MUSTARD,
                    );
                    c.commands().entity(row).insert(TalkChoice(i));
                }
            });
        });
        ui::hint_line(
            p,
            &fonts,
            &[
                ("↑/↓", "choose"),
                ("1/2/3", "choose directly"),
                ("ENTER", "say it"),
            ],
            theme::INK_SOFT,
        );
    });
}

fn parlor_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    progress: Res<Progress>,
    mut run: ResMut<RunState>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() {
        return;
    }

    let ranch = data::ranch(progress.ranch_index);
    let Some(card) = ranch.cards.get(run.visit.card_index) else {
        next.set(Scene::Consent);
        return;
    };
    let option_count = card.options.len().max(1);

    if keys.just_pressed(KeyCode::ArrowDown) {
        run.visit.selection = (run.visit.selection + 1) % option_count;
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        run.visit.selection = (run.visit.selection + option_count - 1) % option_count;
    }

    let direct = digit_choice(&keys);
    let chosen = match direct {
        Some(index) if index < option_count => Some(index),
        Some(_) => None,
        None if confirm(&keys) => Some(run.visit.selection.min(option_count - 1)),
        None => None,
    };

    let Some(index) = chosen else {
        return;
    };
    let option = &card.options[index];
    run.visit.rapport += option.score as i32;
    run.visit.chosen = option.text.to_string();
    run.visit.reaction = option.reaction.to_string();
    run.visit.card_index += 1;
    run.visit.selection = 0;
    next.set(Scene::TalkReaction);
}

fn highlight_talk_choice(run: Res<RunState>, mut rows: Query<(&TalkChoice, &mut BackgroundColor)>) {
    for (choice, mut color) in &mut rows {
        color.0 = if choice.0 == run.visit.selection {
            theme::GOLD
        } else {
            theme::PAPER_LIGHT
        };
    }
}

fn setup_reaction(
    mut commands: Commands,
    fonts: Res<Fonts>,
    progress: Res<Progress>,
    run: Res<RunState>,
) {
    let ranch = data::ranch(progress.ranch_index);
    let card_number = run.visit.card_index.min(ranch.cards.len());
    let page = ui::page(&mut commands, Scene::TalkReaction);

    commands.entity(page).with_children(|p| {
        ui::header(
            p,
            &fonts,
            "SMALL TALK",
            format!("REACTION · CARD {}/{}", card_number, ranch.cards.len()),
        );
        let body = ui::row(p, 18.0);
        p.commands().entity(body).with_children(|r| {
            let left = r
                .spawn(Node {
                    width: Val::Px(190.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(5.0),
                    flex_shrink: 0.0,
                    ..default()
                })
                .id();
            r.commands().entity(left).with_children(|l| {
                art::portrait(l, &ranch.owner, 166.0);
                ui::text(l, &fonts, ranch.owner.name, 15.0, theme::INK, true);
            });

            let right = r
                .spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .id();
            r.commands().entity(right).with_children(|c| {
                quote_box(
                    c,
                    &fonts,
                    "YOU",
                    &run.visit.chosen,
                    700.0,
                    theme::PAPER_LIGHT,
                );
                quote_box(
                    c,
                    &fonts,
                    ranch.owner.name,
                    &run.visit.reaction,
                    700.0,
                    theme::CREAM,
                );
            });
        });
        ui::action_row(
            p,
            &fonts,
            "ENTER",
            if run.visit.card_index >= ranch.cards.len() {
                "SEE WHERE THE NIGHT GOES"
            } else {
                "KEEP TALKING"
            },
            theme::MUSTARD,
            theme::GOLD,
        );
        ui::hint_line(
            p,
            &fonts,
            &[
                ("RAPPORT", "shown in the header"),
                ("TIP", "honest answers land better than boasts"),
            ],
            theme::INK_SOFT,
        );
    });
}

fn reaction_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    progress: Res<Progress>,
    run: Res<RunState>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() || !confirm(&keys) {
        return;
    }
    let ranch = data::ranch(progress.ranch_index);
    if run.visit.card_index < ranch.cards.len() {
        next.set(Scene::Parlor);
    } else if run.visit.passed(progress.ranch_index) {
        next.set(Scene::Consent);
    } else {
        next.set(Scene::ColdShoulder);
    }
}

// ---------------------------------------------------------------------------
// Consent / chemistry
// ---------------------------------------------------------------------------

fn setup_consent(mut commands: Commands, fonts: Res<Fonts>, progress: Res<Progress>) {
    let ranch = data::ranch(progress.ranch_index);
    let crew_names: Vec<&str> = data::all_people(progress.ranch_index)
        .filter(|person| person.cowboy)
        .map(|person| person.name)
        .collect();
    let invitation = if crew_names.is_empty() {
        format!(
            "{} sets two glasses on the table and waits for you to speak first.",
            ranch.owner.name
        )
    } else {
        format!(
            "{} sets two glasses on the table. {} {} here because they would like to join. \
             The invitation is for as much or as little as everyone wants.",
            ranch.owner.name,
            crew_names.join(" and "),
            if crew_names.len() == 1 { "is" } else { "are" }
        )
    };
    let page = ui::page(&mut commands, Scene::Consent);

    commands.entity(page).with_children(|p| {
        ui::header(p, &fonts, "CONSENT", "THE PARLOR · EVERYONE IS AN ADULT");
        let center = center_row(p);
        p.commands().entity(center).with_children(|c| {
            let row = ui::row(c, 22.0);
            c.commands().entity(row).with_children(|r| {
                for person in data::all_people(progress.ranch_index) {
                    person_column(r, &fonts, person, 128.0, true);
                }
            });
        });
        ui::caption(p, &fonts, invitation, theme::PAPER_LIGHT);
        ui::wrapped_text(
            p,
            &fonts,
            ranch.owner.bio,
            12.0,
            theme::INK_SOFT,
            false,
            1100.0,
        );
        ui::caption(
            p,
            &fonts,
            "A yes is only a yes if it is easy to say no. You can stop at any point. \
             The curtains stay closed on anything explicit.",
            theme::CREAM,
        );
        ui::action_row(
            p,
            &fonts,
            "ENTER",
            "YES — STAY A WHILE",
            theme::MUSTARD,
            theme::GOLD,
        );
        ui::action_row(
            p,
            &fonts,
            "BKSP",
            "NO — HEAD BACK TO THE ENGINE",
            theme::PAPER_LIGHT,
            theme::SHADOW,
        );
        ui::hint_line(
            p,
            &fonts,
            &[("NOTE", "consent can be withdrawn at any time")],
            theme::INK_SOFT,
        );
    });
}

fn consent_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    progress: Res<Progress>,
    mut run: ResMut<RunState>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() {
        return;
    }
    if confirm(&keys) {
        run.begin_chemistry(&progress);
        next.set(Scene::Chemistry);
    } else if keys.just_pressed(KeyCode::Backspace) {
        run.visit.declined = true;
        run.chemistry = ChemistryState::default();
        next.set(Scene::Payout);
    }
}

fn setup_chemistry(
    mut commands: Commands,
    fonts: Res<Fonts>,
    progress: Res<Progress>,
    run: Res<RunState>,
) {
    let ranch = data::ranch(progress.ranch_index);
    let chemistry = &run.chemistry;
    let page = ui::page(&mut commands, Scene::Chemistry);

    commands.entity(page).with_children(|p| {
        ui::header(
            p,
            &fonts,
            "THE PARLOR",
            format!(
                "{} · SPARK {}/{} · {} PARTNER{}",
                ranch.name,
                chemistry.sparks.min(chemistry.goal),
                chemistry.goal,
                chemistry.partner_count,
                if chemistry.partner_count == 1 {
                    ""
                } else {
                    "S"
                }
            ),
        );
        let center = center_row(p);
        p.commands().entity(center).with_children(|c| {
            art::curtain_art(c, Val::Px(1000.0), Val::Px(260.0));
        });

        let people_row = center_row(p);
        p.commands().entity(people_row).with_children(|c| {
            let row = ui::row(c, 20.0);
            c.commands().entity(row).with_children(|r| {
                for person in data::all_people(progress.ranch_index) {
                    person_column(r, &fonts, person, 96.0, false);
                }
            });
        });

        let (_, trust_value) = ui::gauge(
            p,
            &fonts,
            "TRUST",
            theme::ROSE,
            chemistry.trust as f32 / chemistry.need.max(1) as f32,
            format!("{}/{}", chemistry.trust, chemistry.need),
            320.0,
            HudFill::ChemTrust,
        );
        p.commands().entity(trust_value).insert(LiveText::ChemTrust);

        let (_, spark_value) = ui::gauge(
            p,
            &fonts,
            "SPARKS",
            theme::MUSTARD,
            chemistry.sparks as f32 / chemistry.goal.max(1) as f32,
            format!("{}/{}", chemistry.sparks, chemistry.goal),
            320.0,
            HudFill::ChemSparks,
        );
        p.commands()
            .entity(spark_value)
            .insert(LiveText::ChemSparks);

        let partner = ui::text(
            p,
            &fonts,
            format!("WITH: {}", chemistry.partner_name(progress.ranch_index)),
            16.0,
            theme::RUST_DARK,
            true,
        );
        p.commands().entity(partner).insert(LiveText::ChemPartner);

        live_box(
            p,
            &fonts,
            &chemistry.message,
            LiveText::ChemMessage,
            theme::CREAM,
            1050.0,
        );

        ui::hint_line(
            p,
            &fonts,
            &[
                ("SPACE", "ask what they like"),
                ("ENTER", "spark"),
                ("ESC", "quit"),
            ],
            theme::INK_SOFT,
        );
    });
}

fn chemistry_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    progress: Res<Progress>,
    mut run: ResMut<RunState>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() {
        return;
    }

    if keys.just_pressed(KeyCode::Space) && !run.chemistry.finished {
        run.chemistry.small_talk = run.chemistry.small_talk.saturating_add(1);
        run.chemistry.trust = (run.chemistry.trust + 2).min(run.chemistry.need + 2);
        let lines = [
            "You ask about the first train they ever loved. The answer takes a while.",
            "You trade terrible jokes. The terrible ones are the ones that land.",
            "You listen more than you talk. That turns out to be the trick.",
            "You ask what they want. They tell you. You ask again.",
            "The room gets warmer. Nobody rushes the punchline.",
            "You let a comfortable silence happen. It is extremely comfortable.",
        ];
        let index = (run.chemistry.small_talk as usize - 1) % lines.len();
        run.chemistry.message = lines[index].to_string();
        return;
    }

    if !confirm(&keys) {
        return;
    }

    if run.chemistry.finished {
        next.set(Scene::Payout);
        return;
    }

    if run.chemistry.sparks >= run.chemistry.goal {
        run.chemistry.finished = true;
        run.chemistry.message =
            "CURTAIN CALL. The room is full of laughter and steam. Press ENTER to settle up."
                .to_string();
        return;
    }

    if run.chemistry.trust < run.chemistry.need {
        run.chemistry.message = format!(
            "Not yet — {} would like a little more small talk. Ask, don't pounce.",
            run.chemistry.partner_name(progress.ranch_index)
        );
        return;
    }

    let partner = run.chemistry.partner_name(progress.ranch_index);
    run.chemistry.trust = 0;
    run.chemistry.sparks += 1;
    if run.chemistry.sparks >= run.chemistry.goal {
        run.chemistry.finished = true;
        run.chemistry.message = format!(
            "CURTAIN CALL. {} leans their forehead against yours. Everyone is smiling. \
             Press ENTER to settle up.",
            partner
        );
    } else {
        run.chemistry.message = format!(
            "SPARK {}/{} — {} pulls you closer. The others are already laughing. \
             Ask a little more, then spark again.",
            run.chemistry.sparks, run.chemistry.goal, partner
        );
    }
}

fn update_chemistry_hud(
    progress: Res<Progress>,
    run: Res<RunState>,
    mut texts: Query<(&LiveText, &mut Text)>,
    mut fills: Query<(&HudFill, &mut Node)>,
) {
    let chemistry = &run.chemistry;
    for (marker, mut text) in &mut texts {
        match marker {
            LiveText::ChemTrust => {
                text.0 = format!("{}/{}", chemistry.trust, chemistry.need);
            }
            LiveText::ChemSparks => {
                text.0 = format!("{}/{}", chemistry.sparks, chemistry.goal);
            }
            LiveText::ChemPartner => {
                text.0 = format!(
                    "WITH: {}{}",
                    chemistry.partner_name(progress.ranch_index),
                    if chemistry.finished {
                        "  ·  CURTAIN CALL"
                    } else {
                        ""
                    }
                );
            }
            LiveText::ChemMessage => text.0 = chemistry.message.clone(),
            _ => {}
        }
    }
    for (marker, mut node) in &mut fills {
        let fraction = match marker {
            HudFill::ChemTrust => chemistry.trust as f32 / chemistry.need.max(1) as f32,
            HudFill::ChemSparks => chemistry.sparks as f32 / chemistry.goal.max(1) as f32,
            _ => continue,
        };
        node.width = Val::Percent(fraction.clamp(0.0, 1.0) * 100.0);
    }
}

// ---------------------------------------------------------------------------
// Payout / upgrade bay
// ---------------------------------------------------------------------------

fn setup_payout(
    mut commands: Commands,
    fonts: Res<Fonts>,
    mut progress: ResMut<Progress>,
    mut run: ResMut<RunState>,
    online: Option<Res<Online>>,
    view: Res<OnlineView>,
) {
    let fresh = run.settle_payout(&progress);
    if fresh {
        progress.cash = progress.cash.saturating_add(run.payout.total);
        progress.total_payout = progress.total_payout.saturating_add(run.payout.total);
        progress.total_sparks = progress
            .total_sparks
            .saturating_add(run.chemistry.sparks as u32);
        progress.best_sparks = progress.best_sparks.max(run.chemistry.sparks);
        save_and_sync(&progress, online.as_deref());
        if let Some(online) = online.as_deref() {
            if run.chemistry.sparks > 0 {
                online.record_journey(
                    &progress.callsign,
                    progress.ranch_index,
                    run.chemistry.sparks,
                    run.payout.total,
                );
            }
        }
    }

    let ranch = data::ranch(progress.ranch_index);
    let breakdown = run.payout;
    let declined = run.visit.declined;
    let final_stop = progress.ranch_index + 1 >= data::RANCH_COUNT as u8;
    let page = ui::page(&mut commands, Scene::Payout);

    commands.entity(page).with_children(|p| {
        ui::header(
            p,
            &fonts,
            "PAYOUT",
            if final_stop {
                format!("{} · FINAL STOP", ranch.name)
            } else {
                format!("{} · ONE MORE MILE", ranch.name)
            },
        );
        ui::stats_strip(
            p,
            &fonts,
            &[
                ("BANKROLL", format!("${}", progress.cash)),
                ("SPARKS", run.chemistry.sparks.to_string()),
                ("RAPPORT", format!("{:+}", run.visit.rapport)),
                ("ATTENTION", run.chemistry.patience().to_string()),
            ],
        );
        ui::spacer(p, 2.0);
        if declined {
            ui::caption(
                p,
                &fonts,
                "You take the kind no for what it is. No sparks, no invoice, no hard feelings. \
                 The engine is waiting.",
                theme::PAPER_LIGHT,
            );
        } else {
            ui::caption(
                p,
                &fonts,
                format!(
                    "The ranch pays out ${}. The owner walks you to the platform, and the whole \
                     crew waves until the lamps are out of sight.",
                    breakdown.total
                ),
                theme::PAPER_LIGHT,
            );
        }
        ui::key_value(p, &fonts, "FARE AND BOARD", format!("${}", breakdown.base));
        ui::key_value(
            p,
            &fonts,
            "SPARK BONUS",
            format!("${}", breakdown.sparks_bonus),
        );
        ui::key_value(
            p,
            &fonts,
            "RAPPORT BONUS",
            format!("${}", breakdown.rapport_bonus),
        );
        ui::key_value(
            p,
            &fonts,
            "PATIENCE BONUS",
            format!("${}", breakdown.patience_bonus),
        );
        if breakdown.velvet_bonus > 0 {
            ui::key_value(
                p,
                &fonts,
                "VELVET SEATS",
                format!("+${}", breakdown.velvet_bonus),
            );
        }
        ui::rule(p, 2.0);
        let board = ui::text(
            p,
            &fonts,
            board_summary(&view),
            13.0,
            theme::INK_SOFT,
            false,
        );
        p.commands().entity(board).insert(LiveText::Board);
        ui::action_row(
            p,
            &fonts,
            "ENTER",
            "SPEND IT IN THE UPGRADE BAY",
            theme::MUSTARD,
            theme::GOLD,
        );
        ui::hint_line(
            p,
            &fonts,
            &[("SAVE", "automatic"), ("NEXT", "the upgrade bay")],
            theme::INK_SOFT,
        );
    });
}

fn payout_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    mut next: ResMut<NextState<Scene>>,
) {
    if lock.ready() && confirm(&keys) {
        next.set(Scene::Upgrade);
    }
}

fn offer_line(index: usize, kind: UpgradeKind, progress: &Progress) -> String {
    let level = kind.level(&progress.upgrades);
    if level >= kind.max_level() {
        format!("{}. {} — MAXED", index + 1, kind.name())
    } else {
        format!(
            "{}. {} — LV {}/{} — ${}",
            index + 1,
            kind.name(),
            level,
            kind.max_level(),
            kind.cost(&progress.upgrades)
        )
    }
}

fn setup_upgrade(
    mut commands: Commands,
    fonts: Res<Fonts>,
    progress: Res<Progress>,
    mut run: ResMut<RunState>,
) {
    run.prepare_offers(&progress);
    let page = ui::page(&mut commands, Scene::Upgrade);

    commands.entity(page).with_children(|p| {
        ui::header(
            p,
            &fonts,
            "UPGRADE BAY",
            format!(
                "STOP {} · {}",
                progress.ranch_index.min(data::RANCH_COUNT as u8 - 1) + 1,
                progress.stage_spec().name
            ),
        );
        let cash_row = ui::row(p, 12.0);
        p.commands().entity(cash_row).with_children(|r| {
            ui::text(r, &fonts, "BANKROLL", 14.0, theme::INK_SOFT, true);
            let cash = ui::text(
                r,
                &fonts,
                format!("${}", progress.cash),
                24.0,
                theme::INK,
                true,
            );
            r.commands().entity(cash).insert(LiveText::Cash);
            ui::text(
                r,
                &fonts,
                "· KEYS 1-3 INSTALL · ENTER DEPART",
                13.0,
                theme::INK_SOFT,
                false,
            );
        });

        if run.offers.is_empty() {
            ui::caption(
                p,
                &fonts,
                "The engine is tuned to the last bolt. There is nothing left to buy but a ticket.",
                theme::PAPER_LIGHT,
            );
        } else {
            for index in 0..run.offers.len() {
                let offer = run.offers[index];
                let card = p
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(9.0)),
                            border: UiRect::all(Val::Px(3.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(theme::PAPER_LIGHT),
                        BorderColor::all(theme::INK),
                    ))
                    .id();
                p.commands().entity(card).with_children(|c| {
                    let line = ui::text(
                        c,
                        &fonts,
                        offer_line(index, offer, &progress),
                        18.0,
                        theme::INK,
                        true,
                    );
                    c.commands().entity(line).insert(LiveText::Offer(index));
                    ui::wrapped_text(
                        c,
                        &fonts,
                        offer.blurb(),
                        14.0,
                        theme::INK_SOFT,
                        false,
                        1020.0,
                    );
                });
            }
        }

        let install = ui::text(
            p,
            &fonts,
            if run.last_install.is_empty() {
                "Choose an upgrade, or leave the bay with your cash."
            } else {
                run.last_install.as_str()
            },
            15.0,
            theme::RUST_DARK,
            true,
        );
        p.commands().entity(install).insert(LiveText::Install);

        ui::action_row(
            p,
            &fonts,
            "ENTER",
            if progress.ranch_index + 1 >= data::RANCH_COUNT as u8 {
                "MAKE THE LAST RUN"
            } else {
                "DEPART FOR THE NEXT RANCH"
            },
            theme::MUSTARD,
            theme::GOLD,
        );
        ui::hint_line(
            p,
            &fonts,
            &[
                ("1/2/3", "buy"),
                ("ESC", "quit"),
                ("TIP", "a faster engine makes the next stretch shorter"),
            ],
            theme::INK_SOFT,
        );
    });
}

fn upgrade_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    mut progress: ResMut<Progress>,
    mut run: ResMut<RunState>,
    online: Option<Res<Online>>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() {
        return;
    }

    if let Some(index) = digit_choice(&keys) {
        if let Some(kind) = run.offers.get(index).copied() {
            if kind.level(&progress.upgrades) >= kind.max_level() {
                run.last_install = format!("{} is already at its final setting.", kind.name());
            } else if progress.cash < kind.cost(&progress.upgrades) {
                run.last_install = format!(
                    "Not enough in the bankroll for {}. You need ${}.",
                    kind.name(),
                    kind.cost(&progress.upgrades)
                );
            } else if progress.buy_upgrade(kind) {
                save_and_sync(&progress, online.as_deref());
                run.last_install = format!(
                    "{} installed. The crew cheers and the rails feel shorter.",
                    kind.name()
                );
            } else {
                run.last_install = format!("{} will not fit. Yet.", kind.name());
            }
        }
    }

    if confirm(&keys) {
        let next_index = progress.ranch_index.saturating_add(1);
        if next_index >= data::RANCH_COUNT as u8 {
            progress.ranch_index = data::RANCH_COUNT as u8;
            progress.stage = 5;
            progress.completed = true;
            save_and_sync(&progress, online.as_deref());
            next.set(Scene::Ending);
        } else {
            progress.ranch_index = next_index;
            progress.stage = next_index.min(5);
            launch_journey(&mut run, &mut progress, online.as_deref(), &mut next);
        }
    }
}

fn update_upgrade_hud(
    progress: Res<Progress>,
    run: Res<RunState>,
    mut texts: Query<(&LiveText, &mut Text)>,
) {
    for (marker, mut text) in &mut texts {
        match marker {
            LiveText::Cash => text.0 = format!("${}", progress.cash),
            LiveText::Offer(index) => {
                if let Some(kind) = run.offers.get(*index).copied() {
                    text.0 = offer_line(*index, kind, &progress);
                }
            }
            LiveText::Install if !run.last_install.is_empty() => {
                text.0 = run.last_install.clone();
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Endings and failures
// ---------------------------------------------------------------------------

fn setup_ending(mut commands: Commands, fonts: Res<Fonts>, progress: Res<Progress>) {
    let page = ui::page(&mut commands, Scene::Ending);
    commands.entity(page).with_children(|p| {
        ui::header(
            p,
            &fonts,
            "THE END OF THE LINE",
            "TRAIN RANCH · BULLET EXPRESS",
        );
        let center = center_row(p);
        p.commands().entity(center).with_children(|c| {
            let frame = art::night_sky(c, Val::Px(1000.0), Val::Px(280.0));
            c.commands().entity(frame).with_children(|f| {
                art::train(f, 250.0, 133.0, 0.78, 5);
            });
        });
        ui::caption(
            p,
            &fonts,
            "The Bullet Express slides into Neon Junction without a single shovel of coal. \
             Nova has saved you the good seat. The crew is already arguing about breakfast. \
             Outside, the rails hum all the way to the horizon.",
            theme::PAPER_LIGHT,
        );
        ui::stats_strip(
            p,
            &fonts,
            &[
                ("CALLSIGN", progress.callsign.clone()),
                ("STOPS", "6/6".to_string()),
                ("BANKROLL", format!("${}", progress.cash)),
                ("BEST SPARKS", progress.best_sparks.to_string()),
            ],
        );
        ui::caption(
            p,
            &fonts,
            "Every stop is a story now. Some of them are even printable.",
            theme::CREAM,
        );
        ui::action_row(p, &fonts, "R", "NEW RUN", theme::MUSTARD, theme::GOLD);
        ui::hint_line(
            p,
            &fonts,
            &[("ENTER", "back to the title"), ("ESC", "quit")],
            theme::INK_SOFT,
        );
    });
}

fn ending_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    mut progress: ResMut<Progress>,
    online: Option<Res<Online>>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        *progress = progress.fresh_run_keeping_identity();
        save_and_sync(&progress, online.as_deref());
        next.set(Scene::Title);
    } else if confirm(&keys) {
        next.set(Scene::Title);
    }
}

fn setup_stranded(
    mut commands: Commands,
    fonts: Res<Fonts>,
    progress: Res<Progress>,
    run: Res<RunState>,
) {
    let ranch = data::ranch(progress.ranch_index);
    let page = ui::page(&mut commands, Scene::Stranded);
    commands.entity(page).with_children(|p| {
        ui::header(
            p,
            &fonts,
            "STRANDED",
            format!("MILE {} · {}", run.journey.distance.round(), ranch.name),
        );
        ui::spacer(p, 12.0);
        ui::caption(
            p,
            &fonts,
            "The fire is out and the tender is empty. The prairie is doing that thing where \
             it looks beautiful and then charges you money.",
            theme::PAPER_LIGHT,
        );
        ui::caption(
            p,
            &fonts,
            "A passing freight can spare a bucket of coal. They will absolutely bring it up \
             at every union meeting for the rest of your life.",
            theme::CREAM,
        );
        ui::spacer(p, 12.0);
        ui::key_value(p, &fonts, "BANKROLL", format!("${}", progress.cash));
        ui::key_value(p, &fonts, "RESCUE", "$25");
        ui::spacer(p, 12.0);
        ui::action_row(
            p,
            &fonts,
            "ENTER",
            "BUY A BUCKET AND GET ROLLING",
            theme::MUSTARD,
            theme::GOLD,
        );
        ui::hint_line(
            p,
            &fonts,
            &[
                ("ENGINE", "cold"),
                ("TENDER", "empty"),
                ("PRIDE", "bruised"),
            ],
            theme::INK_SOFT,
        );
    });
}

fn stranded_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    mut progress: ResMut<Progress>,
    mut run: ResMut<RunState>,
    online: Option<Res<Online>>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() || !confirm(&keys) {
        return;
    }
    progress.cash = progress.cash.saturating_sub(25);
    run.journey.refill_for_rescue();
    save_and_sync(&progress, online.as_deref());
    next.set(Scene::Journey);
}

fn setup_cold_shoulder(mut commands: Commands, fonts: Res<Fonts>, progress: Res<Progress>) {
    let ranch = data::ranch(progress.ranch_index);
    let page = ui::page(&mut commands, Scene::ColdShoulder);
    commands.entity(page).with_children(|p| {
        ui::header(p, &fonts, "COLD SHOULDER", format!("{} · THE PARLOR", ranch.name));
        let body = ui::row(p, 18.0);
        p.commands().entity(body).with_children(|r| {
            let left = r
                .spawn(Node {
                    width: Val::Px(190.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(5.0),
                    flex_shrink: 0.0,
                    ..default()
                })
                .id();
            r.commands().entity(left).with_children(|l| {
                art::portrait(l, &ranch.owner, 166.0);
            });
            let right = r
                .spawn(Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .id();
            r.commands().entity(right).with_children(|c| {
                quote_box(
                    c,
                    &fonts,
                    ranch.owner.name,
                    "\"That was a lovely chat. I don't think it's going any further tonight. \
                     No hard feelings, engineer. Try the truth next time — it suits you.\"",
                    700.0,
                    theme::CREAM,
                );
                ui::text(
                    c,
                    &fonts,
                    "The parlor is warm. The door is not locked. The invitation simply isn't there.",
                    16.0,
                    theme::INK_SOFT,
                    false,
                );
            });
        });
        ui::action_row(
            p,
            &fonts,
            "ENTER",
            "TRY THE CONVERSATION AGAIN",
            theme::MUSTARD,
            theme::GOLD,
        );
        ui::action_row(
            p,
            &fonts,
            "BKSP",
            "TAKE THE COLD SHOULDER AND GO",
            theme::PAPER_LIGHT,
            theme::SHADOW,
        );
        ui::hint_line(
            p,
            &fonts,
            &[("TIP", "honest, curious answers work better than boasts")],
            theme::INK_SOFT,
        );
    });
}

fn cold_shoulder_input(
    keys: Res<ButtonInput<KeyCode>>,
    lock: Res<InputLock>,
    mut run: ResMut<RunState>,
    mut next: ResMut<NextState<Scene>>,
) {
    if !lock.ready() {
        return;
    }
    if confirm(&keys) {
        run.begin_visit();
        next.set(Scene::Parlor);
    } else if keys.just_pressed(KeyCode::Backspace) {
        run.visit.declined = true;
        run.chemistry = ChemistryState::default();
        run.payout = progress::PayoutBreakdown::default();
        run.payout_recorded = false;
        next.set(Scene::Payout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    fn test_app(age_ack: bool) -> App {
        std::env::set_var(
            "TRAIN_RANCH_SAVE",
            std::env::temp_dir().join("train-ranch-panel-smoke.json"),
        );

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin));
        app.init_state::<Scene>();
        app.init_resource::<InputLock>();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.insert_resource(RunState::default());
        app.insert_resource(Progress {
            age_ack,
            ..Progress::default()
        });
        app.insert_resource(OnlineView::default());
        app.insert_resource(Fonts {
            regular: Handle::default(),
            bold: Handle::default(),
        });
        app.add_plugins(ScenesPlugin);
        app.update();
        app
    }

    fn current(app: &App) -> Scene {
        app.world().resource::<State<Scene>>().get().clone()
    }

    /// Press a key, let the state transition and panel setup settle, then
    /// release it. The game's real input lock is bypassed for the test.
    fn tap(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<InputLock>().0 = 0.0;
        {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.reset(key);
            input.press(key);
        }
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(key);
        app.update();
    }

    /// Build every panel once in a headless ECS app. This catches missing
    /// resources, bad state scoping, and setup systems that panic.
    #[test]
    fn every_panel_can_be_built() {
        let mut app = test_app(true);

        for scene in [
            Scene::AgeGate,
            Scene::Title,
            Scene::Journey,
            Scene::Arrival,
            Scene::Parlor,
            Scene::TalkReaction,
            Scene::Consent,
            Scene::Chemistry,
            Scene::Payout,
            Scene::Upgrade,
            Scene::Ending,
            Scene::Stranded,
            Scene::ColdShoulder,
            Scene::Title,
        ] {
            app.world_mut()
                .resource_mut::<NextState<Scene>>()
                .set(scene);
            app.update();
        }

        let _ = std::fs::remove_file(std::env::temp_dir().join("train-ranch-panel-smoke.json"));
    }

    #[test]
    fn a_full_run_can_reach_the_bullet_train() {
        let mut app = test_app(false);

        tap(&mut app, KeyCode::Enter);
        assert_eq!(current(&app), Scene::AgeGate);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(current(&app), Scene::Title);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(current(&app), Scene::Journey);

        for stop in 0..data::RANCH_COUNT {
            assert_eq!(current(&app), Scene::Journey);

            {
                let mut run = app.world_mut().resource_mut::<RunState>();
                run.journey.distance = run.journey.goal;
                run.journey.arrived = true;
            }
            tap(&mut app, KeyCode::Enter);
            assert_eq!(current(&app), Scene::Arrival);
            tap(&mut app, KeyCode::Enter);
            assert_eq!(current(&app), Scene::Parlor);

            let ranch = data::ranch(stop as u8);
            for (card_index, card) in ranch.cards.iter().enumerate() {
                let (best, _) = card
                    .options
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, option)| option.score)
                    .expect("every talk card has options");
                let keys = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];
                tap(&mut app, keys[best]);
                assert_eq!(current(&app), Scene::TalkReaction);
                tap(&mut app, KeyCode::Enter);
                let expected = if card_index + 1 == ranch.cards.len() {
                    Scene::Consent
                } else {
                    Scene::Parlor
                };
                assert_eq!(current(&app), expected);
            }

            tap(&mut app, KeyCode::Enter);
            assert_eq!(current(&app), Scene::Chemistry);

            loop {
                let (trust, need, finished) = {
                    let run = app.world().resource::<RunState>();
                    (
                        run.chemistry.trust,
                        run.chemistry.need,
                        run.chemistry.finished,
                    )
                };
                if finished {
                    break;
                }
                if trust < need {
                    tap(&mut app, KeyCode::Space);
                } else {
                    tap(&mut app, KeyCode::Enter);
                }
            }

            tap(&mut app, KeyCode::Enter);
            assert_eq!(current(&app), Scene::Payout);
            tap(&mut app, KeyCode::Enter);
            assert_eq!(current(&app), Scene::Upgrade);
            tap(&mut app, KeyCode::Digit1);
            tap(&mut app, KeyCode::Enter);

            if stop + 1 == data::RANCH_COUNT {
                assert_eq!(current(&app), Scene::Ending);
            } else {
                assert_eq!(current(&app), Scene::Journey);
            }
        }

        let progress = app.world().resource::<Progress>();
        assert!(progress.completed);
        assert_eq!(progress.ranch_index as usize, data::RANCH_COUNT);
        assert_eq!(progress.stage, 5);
        assert!(progress.cash > 0);

        let _ = std::fs::remove_file(std::env::temp_dir().join("train-ranch-panel-smoke.json"));
    }
}

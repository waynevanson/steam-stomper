//! Debug-only live tuning window for the client-side fire simulation.
//!
//! The module is compiled only in debug builds. Press `F1` to show or hide the
//! separate tuning window; every slider writes straight into the fluid's
//! [`FireTuning`], so the next simulation step uses the new value immediately.

use bevy::camera::RenderTarget;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui::UiTargetCamera;
use bevy::ui_widgets::{
    Activate, ActivateOnPress, Button, Slider, SliderPrecision, SliderRange, SliderStep,
    SliderThumb, SliderValue, TrackClick, ValueChange,
};
use bevy::window::{
    Monitor, MonitorSelection, PrimaryMonitor, PrimaryWindow, WindowCloseRequested, WindowPosition,
    WindowRef, WindowResizeConstraints, WindowResolution,
};

use crate::fire::FireTuning;
use crate::game::GameState;

use super::playback::DevPlayback;
use super::resources::{DevUi, FireSimulation, Fonts, SimulationControl};
use super::style::*;

const DEV_PANEL_BG: Color = Color::srgb(0.035, 0.045, 0.038);
const DEV_HINT: Color = Color::srgb(0.792, 0.741, 0.620);
const DEV_TRACK: Color = Color::srgb(0.267, 0.204, 0.122);

#[derive(Component)]
struct DevWindow;

#[derive(Component, Clone, Copy)]
struct DevSlider(FireParam);

#[derive(Component, Clone, Copy)]
struct DevSliderThumb(FireParam);

#[derive(Component, Clone, Copy)]
struct DevSliderFill(FireParam);

#[derive(Component, Clone, Copy)]
struct DevValueText(FireParam);

#[derive(Component)]
struct DevResetButton;

#[derive(Component, Clone, Copy, Debug)]
enum TransportAction {
    Pause,
    Continue,
    Reverse(u32),
    Forward(u32),
    Reset,
}

#[derive(Component)]
struct TransportStatus;

/// The subset of [`FireTuning`] exposed as sliders, in panel order.
const FIRE_PARAMS: [FireParam; 12] = [
    FireParam::Lift,
    FireParam::FireboxDraft,
    FireParam::Acceleration,
    FireParam::BedCoverage,
    FireParam::FireCooling,
    FireParam::SmokeCooling,
    FireParam::SwirlOmega,
    FireParam::SwirlDamping,
    FireParam::SwirlProbability,
    FireParam::SwirlRadius,
    FireParam::SwirlTimeSpan,
    FireParam::Gravity,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FireParam {
    Gravity,
    SwirlTimeSpan,
    SwirlOmega,
    SwirlDamping,
    SwirlProbability,
    SwirlRadius,
    FireCooling,
    SmokeCooling,
    Lift,
    BedCoverage,
    Acceleration,
    FireboxDraft,
}

#[derive(Clone, Copy)]
struct ParamSpec {
    label: &'static str,
    min: f32,
    max: f32,
    step: f32,
    decimals: usize,
}

impl ParamSpec {
    fn percent(self, value: f32) -> f32 {
        let span = self.max - self.min;
        if span <= 0.0 {
            0.0
        } else {
            ((value - self.min) / span).clamp(0.0, 1.0) * 100.0
        }
    }
}

impl FireParam {
    fn spec(self) -> ParamSpec {
        match self {
            Self::Lift => ParamSpec {
                label: "LIFT",
                min: 0.0,
                max: 10.0,
                step: 0.1,
                decimals: 2,
            },
            Self::FireboxDraft => ParamSpec {
                label: "FIREBOX DRAFT",
                min: 0.0,
                max: 2.0,
                step: 0.05,
                decimals: 2,
            },
            Self::Acceleration => ParamSpec {
                label: "ACCELERATION",
                min: 0.0,
                max: 20.0,
                step: 0.2,
                decimals: 2,
            },
            Self::BedCoverage => ParamSpec {
                label: "BED COVERAGE",
                min: 0.05,
                max: 1.0,
                step: 0.01,
                decimals: 2,
            },
            Self::FireCooling => ParamSpec {
                label: "FIRE COOLING",
                min: 0.0,
                max: 4.0,
                step: 0.05,
                decimals: 2,
            },
            Self::SmokeCooling => ParamSpec {
                label: "SMOKE COOLING",
                min: 0.0,
                max: 2.0,
                step: 0.05,
                decimals: 2,
            },
            Self::SwirlOmega => ParamSpec {
                label: "SWIRL OMEGA",
                min: 0.0,
                max: 40.0,
                step: 0.5,
                decimals: 1,
            },
            Self::SwirlDamping => ParamSpec {
                label: "SWIRL DAMPING",
                min: 0.0,
                max: 20.0,
                step: 0.5,
                decimals: 1,
            },
            Self::SwirlProbability => ParamSpec {
                label: "SWIRL PROBABILITY",
                min: 0.0,
                max: 20.0,
                step: 0.5,
                decimals: 1,
            },
            Self::SwirlRadius => ParamSpec {
                label: "SWIRL RADIUS",
                min: 0.005,
                max: 0.2,
                step: 0.005,
                decimals: 3,
            },
            Self::SwirlTimeSpan => ParamSpec {
                label: "SWIRL TIME",
                min: 0.1,
                max: 3.0,
                step: 0.05,
                decimals: 2,
            },
            Self::Gravity => ParamSpec {
                label: "GRAVITY",
                min: -2.0,
                max: 2.0,
                step: 0.05,
                decimals: 2,
            },
        }
    }

    fn get(self, tuning: &FireTuning) -> f32 {
        match self {
            Self::Gravity => tuning.gravity,
            Self::SwirlTimeSpan => tuning.swirl_time_span,
            Self::SwirlOmega => tuning.swirl_omega,
            Self::SwirlDamping => tuning.swirl_damping_rate,
            Self::SwirlProbability => tuning.swirl_probability,
            Self::SwirlRadius => tuning.swirl_radius,
            Self::FireCooling => tuning.fire_cooling_rate,
            Self::SmokeCooling => tuning.smoke_cooling_rate,
            Self::Lift => tuning.lift,
            Self::BedCoverage => tuning.bed_coverage,
            Self::Acceleration => tuning.acceleration_rate,
            Self::FireboxDraft => tuning.firebox_draft,
        }
    }

    fn set(self, tuning: &mut FireTuning, value: f32) {
        match self {
            Self::Gravity => tuning.gravity = value,
            Self::SwirlTimeSpan => tuning.swirl_time_span = value,
            Self::SwirlOmega => tuning.swirl_omega = value,
            Self::SwirlDamping => tuning.swirl_damping_rate = value,
            Self::SwirlProbability => tuning.swirl_probability = value,
            Self::SwirlRadius => tuning.swirl_radius = value,
            Self::FireCooling => tuning.fire_cooling_rate = value,
            Self::SmokeCooling => tuning.smoke_cooling_rate = value,
            Self::Lift => tuning.lift = value,
            Self::BedCoverage => tuning.bed_coverage = value,
            Self::Acceleration => tuning.acceleration_rate = value,
            Self::FireboxDraft => tuning.firebox_draft = value,
        }
    }
}

pub(super) fn add_dev_ui(app: &mut App) {
    app.add_systems(
        Update,
        (
            place_dev_window,
            close_window_request,
            toggle_window,
            sync_window_visibility,
            sync_panel,
            sync_transport_status,
        )
            .chain(),
    )
    .add_observer(on_slider_change)
    .add_observer(on_reset_activate)
    .add_observer(on_transport_activate);
    info!("dev fire tuning window available: press F1 to toggle");
}

pub(super) fn spawn_window(commands: &mut Commands, fonts: &Fonts) {
    let window = commands
        .spawn((
            DevWindow,
            Window {
                title: "Cleveland Steamer - Fire Tuning".to_string(),
                resolution: WindowResolution::new(390, 480),
                position: WindowPosition::Centered(MonitorSelection::Primary),
                visible: DevUi::from_env().open,
                resize_constraints: WindowResizeConstraints {
                    min_width: 360.0,
                    min_height: 360.0,
                    ..default()
                },
                ..default()
            },
        ))
        .id();
    let camera = commands
        .spawn((Camera2d, RenderTarget::Window(WindowRef::Entity(window))))
        .id();
    spawn_panel(commands, fonts, camera);
}

fn spawn_panel(commands: &mut Commands, fonts: &Fonts, camera: Entity) {
    let tuning = FireTuning::default();
    commands
        .spawn((
            UiTargetCamera(camera),
            Node {
                width: percent(100.0),
                height: percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: px(3.0),
                padding: UiRect::all(px(12.0)),
                ..default()
            },
            BackgroundColor(DEV_PANEL_BG),
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    width: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("DEV  ·  FIRE TUNING"),
                        TextFont {
                            font: fonts.heading.clone().into(),
                            font_size: FontSize::Px(13.0),
                            weight: FontWeight::BOLD,
                            ..default()
                        },
                        TextColor(BRASS),
                        LetterSpacing::Px(0.8),
                    ));
                    row.spawn((
                        Text::new("F1 TOGGLE"),
                        TextFont {
                            font: fonts.heading.clone().into(),
                            font_size: FontSize::Px(10.5),
                            weight: FontWeight::SEMIBOLD,
                            ..default()
                        },
                        TextColor(DEV_HINT),
                        LetterSpacing::Px(0.5),
                    ));
                });
            panel.spawn((
                Text::new("Client-only. Values apply to the live fire simulation."),
                TextFont {
                    font: fonts.italic.clone().into(),
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(DEV_HINT),
            ));

            spawn_transport_row(
                panel,
                fonts,
                "TRANSPORT",
                &[
                    ("PAUSE", TransportAction::Pause),
                    ("CONTINUE", TransportAction::Continue),
                    ("RESET", TransportAction::Reset),
                ],
            );
            spawn_transport_row(
                panel,
                fonts,
                "REVERSE",
                &[
                    ("-1", TransportAction::Reverse(1)),
                    ("-10", TransportAction::Reverse(10)),
                    ("-100", TransportAction::Reverse(100)),
                    ("-1000", TransportAction::Reverse(1000)),
                ],
            );
            spawn_transport_row(
                panel,
                fonts,
                "FORWARD",
                &[
                    ("+1", TransportAction::Forward(1)),
                    ("+10", TransportAction::Forward(10)),
                    ("+100", TransportAction::Forward(100)),
                    ("+1000", TransportAction::Forward(1000)),
                ],
            );
            panel.spawn((
                Text::new("PLAYING  ·  0 TICKS IN HISTORY"),
                TextFont {
                    font: fonts.bold.clone().into(),
                    font_size: FontSize::Px(10.0),
                    ..default()
                },
                TextColor(DEV_HINT),
                TransportStatus,
            ));
            panel.spawn((
                Node {
                    width: percent(100.0),
                    height: px(1.0),
                    margin: UiRect::vertical(px(3.0)),
                    ..default()
                },
                BackgroundColor(BRASS.with_alpha(0.35)),
            ));

            for param in FIRE_PARAMS {
                spawn_param_row(panel, fonts, param, param.get(&tuning));
            }

            spawn_reset_button(panel, fonts);
        });
}

fn spawn_transport_row(
    panel: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    heading: &str,
    buttons: &[(&str, TransportAction)],
) {
    panel
        .spawn(Node {
            width: percent(100.0),
            min_height: px(22.0),
            align_items: AlignItems::Center,
            column_gap: px(4.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                width: px(66.0),
                ..default()
            })
            .with_children(|label| {
                label.spawn((
                    Text::new(heading),
                    TextFont {
                        font: fonts.heading.clone().into(),
                        font_size: FontSize::Px(9.5),
                        weight: FontWeight::SEMIBOLD,
                        ..default()
                    },
                    TextColor(DEV_HINT),
                    LetterSpacing::Px(0.5),
                ));
            });
            for &(label, action) in buttons {
                spawn_transport_button(row, fonts, label, action);
            }
        });
}

fn spawn_transport_button(
    row: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: &str,
    action: TransportAction,
) {
    let background = if matches!(action, TransportAction::Reset) {
        RESET_BUTTON
    } else {
        DEV_TRACK
    };
    row.spawn((
        Button,
        ActivateOnPress,
        Hovered::default(),
        POINTER_CURSOR,
        action,
        Node {
            flex_grow: 1.0,
            height: px(22.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(2.0)),
            ..default()
        },
        BackgroundColor(background),
        BorderColor::all(BRASS.with_alpha(0.7)),
    ))
    .with_children(|button| {
        button.spawn((
            Text::new(label),
            TextFont {
                font: fonts.heading.clone().into(),
                font_size: FontSize::Px(10.0),
                weight: FontWeight::BOLD,
                ..default()
            },
            TextColor(PANEL_LIGHT),
            LetterSpacing::Px(0.4),
        ));
    });
}

fn spawn_param_row(panel: &mut ChildSpawnerCommands, fonts: &Fonts, param: FireParam, value: f32) {
    let spec = param.spec();
    panel
        .spawn(Node {
            width: percent(100.0),
            min_height: px(19.0),
            align_items: AlignItems::Center,
            column_gap: px(6.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                width: px(124.0),
                ..default()
            })
            .with_children(|label| {
                label.spawn((
                    Text::new(spec.label),
                    TextFont {
                        font: fonts.body.clone().into(),
                        font_size: FontSize::Px(11.5),
                        ..default()
                    },
                    TextColor(PANEL_LIGHT),
                    LetterSpacing::Px(0.2),
                ));
            });

            row.spawn((
                Node {
                    flex_grow: 1.0,
                    min_width: px(0.0),
                    height: px(12.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Hovered::default(),
                TabIndex(0),
                DevSlider(param),
                Slider {
                    track_click: TrackClick::Snap,
                    ..default()
                },
                SliderValue(value),
                SliderRange::new(spec.min, spec.max),
                SliderStep(spec.step),
                SliderPrecision(spec.decimals as i32),
            ))
            .with_children(|slider| {
                slider
                    .spawn((
                        Node {
                            width: percent(100.0),
                            height: px(4.0),
                            border_radius: BorderRadius::all(px(2.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(DEV_TRACK),
                    ))
                    .with_children(|rail| {
                        rail.spawn((
                            Node {
                                width: percent(0.0),
                                height: percent(100.0),
                                border_radius: BorderRadius::all(px(2.0)),
                                ..default()
                            },
                            BackgroundColor(BRASS),
                            DevSliderFill(param),
                        ));
                    });

                slider
                    .spawn(Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        right: px(12.0),
                        top: px(0.0),
                        bottom: px(0.0),
                        ..default()
                    })
                    .with_children(|track| {
                        track.spawn((
                            SliderThumb,
                            DevSliderThumb(param),
                            Node {
                                width: px(12.0),
                                height: px(12.0),
                                position_type: PositionType::Absolute,
                                left: percent(0.0),
                                border_radius: BorderRadius::MAX,
                                ..default()
                            },
                            BackgroundColor(GAUGE_NEEDLE),
                        ));
                    });
            });

            row.spawn(Node {
                width: px(46.0),
                justify_content: JustifyContent::FlexEnd,
                ..default()
            })
            .with_children(|value_column| {
                value_column.spawn((
                    Text::new(format_value(value, spec.decimals)),
                    TextFont {
                        font: fonts.bold.clone().into(),
                        font_size: FontSize::Px(11.5),
                        ..default()
                    },
                    TextColor(PANEL_LIGHT),
                    DevValueText(param),
                ));
            });
        });
}

fn spawn_reset_button(panel: &mut ChildSpawnerCommands, fonts: &Fonts) {
    panel
        .spawn((
            Button,
            ActivateOnPress,
            Hovered::default(),
            POINTER_CURSOR,
            DevResetButton,
            Node {
                margin: UiRect::top(px(4.0)),
                height: px(24.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(2.0)),
                ..default()
            },
            BackgroundColor(RESET_BUTTON),
            BorderColor::all(INK_DARK),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new("RESET DEFAULTS"),
                TextFont {
                    font: fonts.heading.clone().into(),
                    font_size: FontSize::Px(11.5),
                    weight: FontWeight::BOLD,
                    ..default()
                },
                TextColor(PANEL_LIGHT),
                LetterSpacing::Px(0.6),
            ));
        });
}

fn close_window_request(
    mut requests: MessageReader<WindowCloseRequested>,
    windows: Query<(), With<DevWindow>>,
    mut ui: ResMut<DevUi>,
) {
    for request in requests.read() {
        if windows.contains(request.window) {
            ui.open = false;
        }
    }
}

fn toggle_window(keys: Res<ButtonInput<KeyCode>>, mut ui: ResMut<DevUi>) {
    if keys.just_pressed(KeyCode::F1) {
        ui.open = !ui.open;
    }
}

fn sync_window_visibility(ui: Res<DevUi>, mut windows: Query<&mut Window, With<DevWindow>>) {
    for mut window in &mut windows {
        if window.visible != ui.open {
            window.visible = ui.open;
        }
    }
}

/// Place the dev window next to the game window once both exist so they do
/// not launch on top of each other.
fn place_dev_window(
    mut placed: Local<bool>,
    primary: Query<&Window, (With<PrimaryWindow>, Without<DevWindow>)>,
    mut dev_windows: Query<&mut Window, (With<DevWindow>, Without<PrimaryWindow>)>,
    monitors: Query<(&Monitor, Has<PrimaryMonitor>)>,
) {
    if *placed {
        return;
    }
    let Ok(primary) = primary.single() else {
        return;
    };
    let Ok(mut dev) = dev_windows.single_mut() else {
        return;
    };
    let Some((monitor, _)) = monitors
        .iter()
        .find(|(_, is_primary)| *is_primary)
        .or_else(|| monitors.iter().next())
    else {
        return;
    };
    let monitor_pos = monitor.physical_position;
    let monitor_size = IVec2::new(
        monitor.physical_width as i32,
        monitor.physical_height as i32,
    );
    let scale = monitor.scale_factor as f32;
    let primary_size = physical_size_for(&primary.resolution, scale);
    let dev_size = physical_size_for(&dev.resolution, scale);
    let primary_pos = match primary.position {
        WindowPosition::At(position) => position,
        WindowPosition::Centered(_) => monitor_pos + (monitor_size - primary_size) / 2,
        WindowPosition::Automatic => return,
    };
    let Some(position) = adjacent_window_position(
        primary_pos,
        primary_size,
        dev_size,
        monitor_pos,
        monitor_size,
    ) else {
        return;
    };
    dev.position = WindowPosition::At(position);
    *placed = true;
}

const DEV_WINDOW_GAP: i32 = 12;

fn physical_size_for(resolution: &WindowResolution, scale_factor: f32) -> IVec2 {
    let size = resolution.size() * scale_factor;
    IVec2::new(size.x.round() as i32, size.y.round() as i32)
}

fn adjacent_window_position(
    primary_pos: IVec2,
    primary_size: IVec2,
    dev_size: IVec2,
    monitor_pos: IVec2,
    monitor_size: IVec2,
) -> Option<IVec2> {
    let right = primary_pos + IVec2::new(primary_size.x + DEV_WINDOW_GAP, 0);
    let left = primary_pos - IVec2::new(dev_size.x + DEV_WINDOW_GAP, 0);
    let below = primary_pos + IVec2::new(0, primary_size.y + DEV_WINDOW_GAP);
    let above = primary_pos - IVec2::new(0, dev_size.y + DEV_WINDOW_GAP);
    let monitor_max = monitor_pos + monitor_size;
    [right, left, below, above].into_iter().find(|position| {
        position.x >= monitor_pos.x
            && position.y >= monitor_pos.y
            && position.x + dev_size.x <= monitor_max.x
            && position.y + dev_size.y <= monitor_max.y
    })
}

fn on_slider_change(
    change: On<ValueChange<f32>>,
    sliders: Query<&DevSlider>,
    mut fire: ResMut<FireSimulation>,
    mut playback: ResMut<DevPlayback>,
) {
    let Ok(slider) = sliders.get(change.source) else {
        return;
    };
    let spec = slider.0.spec();
    let value = change.value.clamp(spec.min, spec.max);
    let mut tuning = fire.fluid.tuning();
    slider.0.set(&mut tuning, value);
    fire.fluid.set_tuning(tuning);
    playback.truncate_future();
}

fn on_reset_activate(
    activate: On<Activate>,
    reset_buttons: Query<(), With<DevResetButton>>,
    mut fire: ResMut<FireSimulation>,
    mut playback: ResMut<DevPlayback>,
) {
    if reset_buttons.contains(activate.entity) {
        fire.fluid.set_tuning(FireTuning::default());
        playback.truncate_future();
    }
}

fn on_transport_activate(
    activate: On<Activate>,
    actions: Query<&TransportAction>,
    mut control: ResMut<SimulationControl>,
    mut playback: ResMut<DevPlayback>,
    mut game: ResMut<GameState>,
    mut fire: ResMut<FireSimulation>,
    mut images: ResMut<Assets<Image>>,
) {
    let Ok(action) = actions.get(activate.entity) else {
        return;
    };
    match *action {
        TransportAction::Pause => control.set_paused(true),
        TransportAction::Continue => control.set_paused(false),
        TransportAction::Reverse(ticks) => {
            control.set_paused(true);
            playback.step_back(ticks as usize, &mut game, &mut fire, &mut images);
        }
        TransportAction::Forward(ticks) => {
            control.set_paused(true);
            playback.step_forward(ticks as usize, &mut game, &mut fire, &mut images);
        }
        TransportAction::Reset => {
            control.reset_accumulator();
            playback.reset_to_baseline(&mut game, &mut fire, &mut images);
        }
    }
}

fn sync_transport_status(
    ui: Res<DevUi>,
    control: Res<SimulationControl>,
    playback: Res<DevPlayback>,
    mut texts: Query<&mut Text, With<TransportStatus>>,
) {
    if !ui.open {
        return;
    }
    let state = if control.is_paused() {
        "PAUSED"
    } else {
        "PLAYING"
    };
    let label = format!(
        "{state}  ·  {}/{} TICKS",
        playback.cursor(),
        playback.recorded_ticks()
    );
    for mut body in &mut texts {
        if body.0 != label {
            body.0 = label.clone();
        }
    }
}

fn sync_panel(
    ui: Res<DevUi>,
    fire: Res<FireSimulation>,
    mut sliders: Query<(Entity, &DevSlider, &SliderValue)>,
    mut thumbs: Query<(&DevSliderThumb, &mut Node), Without<DevSliderFill>>,
    mut fills: Query<(&DevSliderFill, &mut Node), Without<DevSliderThumb>>,
    mut texts: Query<(&DevValueText, &mut Text)>,
    mut commands: Commands,
) {
    if !ui.open {
        return;
    }
    let tuning = fire.fluid.tuning();

    for (entity, slider, current) in &mut sliders {
        let spec = slider.0.spec();
        let value = slider.0.get(&tuning).clamp(spec.min, spec.max);
        if current.0 != value {
            commands.entity(entity).insert(SliderValue(value));
        }
    }

    for (thumb, mut node) in &mut thumbs {
        let spec = thumb.0.spec();
        let value = thumb.0.get(&tuning).clamp(spec.min, spec.max);
        let left = percent(spec.percent(value));
        if node.left != left {
            node.left = left;
        }
    }

    for (fill, mut node) in &mut fills {
        let spec = fill.0.spec();
        let value = fill.0.get(&tuning).clamp(spec.min, spec.max);
        let width = percent(spec.percent(value));
        if node.width != width {
            node.width = width;
        }
    }

    for (text, mut body) in &mut texts {
        let spec = text.0.spec();
        let formatted = format_value(text.0.get(&tuning), spec.decimals);
        if body.0 != formatted {
            body.0 = formatted;
        }
    }
}

fn format_value(value: f32, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_window_opens_to_the_right_when_it_fits() {
        let monitor_size = IVec2::new(1920, 1080);
        let primary_size = IVec2::new(390, 844);
        let dev_size = IVec2::new(390, 480);
        let primary_pos = (monitor_size - primary_size) / 2;
        let position = adjacent_window_position(
            primary_pos,
            primary_size,
            dev_size,
            IVec2::ZERO,
            monitor_size,
        );
        assert_eq!(
            position,
            Some(primary_pos + IVec2::new(primary_size.x + DEV_WINDOW_GAP, 0))
        );
    }

    #[test]
    fn dev_window_falls_back_to_the_left() {
        let monitor_size = IVec2::new(1920, 1080);
        let primary_pos = IVec2::new(1400, 118);
        let primary_size = IVec2::new(390, 844);
        let dev_size = IVec2::new(390, 480);
        let position = adjacent_window_position(
            primary_pos,
            primary_size,
            dev_size,
            IVec2::ZERO,
            monitor_size,
        );
        assert_eq!(
            position,
            Some(primary_pos - IVec2::new(dev_size.x + DEV_WINDOW_GAP, 0))
        );
    }

    #[test]
    fn dev_window_falls_back_below_when_side_by_side_does_not_fit() {
        let monitor_size = IVec2::new(800, 1500);
        let primary_pos = IVec2::new(0, 100);
        let primary_size = IVec2::new(800, 844);
        let dev_size = IVec2::new(390, 480);
        let position = adjacent_window_position(
            primary_pos,
            primary_size,
            dev_size,
            IVec2::ZERO,
            monitor_size,
        );
        assert_eq!(
            position,
            Some(primary_pos + IVec2::new(0, primary_size.y + DEV_WINDOW_GAP))
        );
    }
}

//! UI entity spawning: the root layout, journey stats, furnace panel, and footer.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::ui_widgets::{ActivateOnPress, Button};

use crate::simulation::FireSimulation;

use super::cab;
use super::components::{FurnaceButton, GamePage, HudText, OptionsAction, StationBarFill};
use super::options::spawn_menu_button;
use super::resources::Fonts;
use super::style::*;

pub(super) fn setup(
    mut commands: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.spawn(Camera2d);

    let fire = FireSimulation::new(&mut images);
    let fire_texture = fire.texture.clone();
    commands.insert_resource(fire);

    let fonts = Fonts {
        heading: fonts.add(Font::from_bytes(
            include_bytes!("../../assets/fonts/Cinzel.ttf").to_vec(),
        )),
        body: fonts.add(Font::from_bytes(
            include_bytes!("../../assets/fonts/Spectral-Regular.ttf").to_vec(),
        )),
        bold: fonts.add(Font::from_bytes(
            include_bytes!("../../assets/fonts/Spectral-SemiBold.ttf").to_vec(),
        )),
        italic: fonts.add(Font::from_bytes(
            include_bytes!("../../assets/fonts/Spectral-Italic.ttf").to_vec(),
        )),
    };

    commands
        .spawn((
            Node {
                width: percent(100.0),
                height: percent(100.0),
                ..default()
            },
            BackgroundColor(BG),
        ))
        .with_children(|root| {
            // Faint gilt pinstripes, like Victorian wall covering.
            for index in 0..40 {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(index as f32 * 2.5),
                        top: px(0.0),
                        width: px(1.0),
                        height: percent(100.0),
                        ..default()
                    },
                    BackgroundColor(BRASS.with_alpha(0.055)),
                ));
            }

            root.spawn((
                Node {
                    width: percent(100.0),
                    height: percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(px(PAGE_PADDING)),
                    row_gap: px(PAGE_GAP),
                    ..default()
                },
                GamePage,
            ))
            .with_children(|page| {
                spawn_stats(page, &fonts);
                spawn_furnace_panel(page, &fonts, &fire_texture);
                spawn_footer(page, &fonts);
            });

            super::lobby::spawn_lobby_page(root, &fonts);
            super::options::spawn_options_overlay(root, &fonts);
        });

    #[cfg(debug_assertions)]
    crate::dev::spawn_window(&mut commands, &fonts);
}

pub(super) fn spawn_stats(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn((card_node(), paper_style()))
        .with_children(|card| {
            card.spawn(Node {
                width: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(6.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn(Node {
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(0.0),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn(heading_label("DISTANCE", fonts, MUTED, 17.0));
                    col.spawn(hud_text("0 m", &fonts.bold, 40.0, INK, HudText::Distance));
                });

                row.spawn(Node {
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|stats| {
                    stats
                        .spawn(Node {
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            row_gap: px(0.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(heading_label("SPEED", fonts, MUTED, 17.0));
                            col.spawn(hud_text("0.0 m/s", &fonts.bold, 25.0, INK, HudText::Speed));
                        });
                    stats
                        .spawn(Node {
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::End,
                            row_gap: px(0.0),
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(heading_label("FARE", fonts, MUTED, 17.0));
                            col.spawn(hud_text("0", &fonts.bold, 25.0, GOLD, HudText::Fare));
                        });
                });

                row.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0.0),
                    min_width: px(0.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::End,
                    row_gap: px(2.0),
                    ..default()
                })
                .with_children(|station| {
                    station.spawn((
                        hud_heading(
                            "NEXT - STATION 1 IN 1,000 m",
                            fonts,
                            8.0,
                            MUTED,
                            HudText::Station,
                        ),
                        TextLayout::new(Justify::End, LineBreak::WordBoundary),
                    ));
                    station
                        .spawn((
                            Node {
                                width: percent(100.0),
                                min_width: px(30.0),
                                height: px(6.0),
                                border: UiRect::all(px(1.0)),
                                border_radius: BorderRadius::all(px(1.0)),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(PANEL_DIM),
                            BorderColor::all(CARD_INNER),
                        ))
                        .with_children(|bar| {
                            bar.spawn((
                                Node {
                                    width: percent(0.0),
                                    height: percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(GOLD),
                                StationBarFill,
                            ));
                        });
                });
            });
        });
}

pub(super) fn spawn_furnace_panel(
    root: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    fire_texture: &Handle<Image>,
) {
    root.spawn((
        Node {
            width: percent(100.0),
            flex_grow: 1.0,
            min_height: px(0.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(6.0)),
            row_gap: px(3.0),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(5.0)),
            ..default()
        },
        paper_style(),
    ))
    .with_children(|card| {
        spawn_ornament_rule(card, CARD_INNER);

        card.spawn((
            Button,
            ActivateOnPress,
            Hovered::default(),
            POINTER_CURSOR,
            FurnaceButton,
            Node {
                width: percent(100.0),
                flex_grow: 1.0,
                min_height: px(96.0),
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::all(px(8.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(FURNACE_CAB),
            BorderColor::all(INK_DARK),
            BoxShadow::new(
                Color::srgba(0.0, 0.0, 0.0, 0.35),
                px(0.0),
                px(2.0),
                px(0.0),
                px(5.0),
            ),
        ))
        .with_children(|button| cab::spawn_furnace_scene(button, fonts, fire_texture));
    });
}

pub(super) fn spawn_footer(root: &mut ChildSpawnerCommands, fonts: &Fonts) {
    root.spawn(Node {
        width: percent(100.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect {
            left: px(4.0),
            right: px(4.0),
            top: px(1.0),
            bottom: px(0.0),
        },
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new("SPACE shovel   ·   ESC quit"),
            TextFont {
                font: fonts.heading.clone().into(),
                font_size: FontSize::Px(9.5),
                weight: FontWeight::SEMIBOLD,
                ..default()
            },
            TextColor(FOOTER_DIM),
            LetterSpacing::Px(0.4),
        ));
        spawn_menu_button(row, fonts, "OPTIONS", OptionsAction::Open);
    });
}

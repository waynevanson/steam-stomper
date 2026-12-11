use bevy::prelude::*;

use crate::state::Scene;
use crate::theme::{self, Fonts};

pub fn page(commands: &mut Commands, scene: Scene) -> Entity {
    let root = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(theme::INK),
            DespawnOnExit(scene),
        ))
        .id();

    let page = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                padding: UiRect::all(Val::Px(16.0)),
                row_gap: Val::Px(10.0),
                border: UiRect::all(Val::Px(5.0)),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(theme::PAPER),
            BorderColor::all(theme::INK),
        ))
        .id();

    commands.entity(root).add_child(page);
    page
}

pub fn text(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    value: impl Into<String>,
    size: f32,
    color: Color,
    bold: bool,
) -> Entity {
    parent
        .spawn((
            Text::new(value.into()),
            TextFont {
                font: fonts.font(bold),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(color),
        ))
        .id()
}

pub fn wrapped_text(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    value: impl Into<String>,
    size: f32,
    color: Color,
    bold: bool,
    max_width: f32,
) -> Entity {
    parent
        .spawn((
            Text::new(value.into()),
            TextFont {
                font: fonts.font(bold),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(color),
            TextLayout::justify(Justify::Left),
            Node {
                max_width: Val::Px(max_width),
                ..default()
            },
        ))
        .id()
}

pub fn row(parent: &mut ChildSpawnerCommands, gap: f32) -> Entity {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(gap),
            ..default()
        })
        .id()
}

pub fn spacer(parent: &mut ChildSpawnerCommands, height: f32) {
    parent.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Px(height),
        ..default()
    });
}

pub fn rule(parent: &mut ChildSpawnerCommands, thickness: f32) {
    parent.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(thickness),
            ..default()
        },
        BackgroundColor(theme::INK),
    ));
}

pub fn header(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    left: impl Into<String>,
    right: impl Into<String>,
) -> Entity {
    let row = parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(2.0), Val::Px(0.0)),
            ..default()
        })
        .id();

    parent.commands().entity(row).with_children(|p| {
        text(p, fonts, left, 21.0, theme::INK, true);
        let right = text(p, fonts, right, 17.0, theme::RUST_DARK, true);
        p.commands()
            .entity(right)
            .insert(TextLayout::justify(Justify::Right));
    });

    row
}

pub fn caption(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    body: impl Into<String>,
    bg: Color,
) -> Entity {
    let box_entity = parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(11.0)),
                border: UiRect::all(Val::Px(4.0)),
                border_radius: BorderRadius::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(theme::INK),
        ))
        .id();

    parent.commands().entity(box_entity).with_children(|p| {
        wrapped_text(p, fonts, body, 20.0, theme::INK, false, 1120.0);
    });

    box_entity
}

pub fn action_row(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    key: &str,
    body: impl Into<String>,
    bg: Color,
    key_color: Color,
) -> Entity {
    let id = parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                padding: UiRect::all(Val::Px(9.0)),
                border: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(theme::INK),
        ))
        .id();

    parent.commands().entity(id).with_children(|p| {
        let badge = p
            .spawn((
                Node {
                    min_width: Val::Px(52.0),
                    height: Val::Px(32.0),
                    padding: UiRect::axes(Val::Px(6.0), Val::Px(0.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(3.0)),
                    flex_shrink: 0.0,
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(key_color),
                BorderColor::all(theme::INK),
            ))
            .id();
        p.commands().entity(badge).with_children(|b| {
            text(b, fonts, key, 17.0, theme::INK, true);
        });
        text(p, fonts, body, 20.0, theme::INK, true);
    });

    id
}

pub fn hint_line(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    parts: &[(&str, &str)],
    color: Color,
) -> Entity {
    let id = parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: Val::Px(14.0),
            row_gap: Val::Px(4.0),
            ..default()
        })
        .id();

    parent.commands().entity(id).with_children(|p| {
        for (key, label) in parts {
            let group = p
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                })
                .id();
            p.commands().entity(group).with_children(|g| {
                let badge = g
                    .spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(theme::PAPER_LIGHT),
                        BorderColor::all(theme::INK),
                    ))
                    .id();
                g.commands().entity(badge).with_children(|b| {
                    text(b, fonts, *key, 14.0, theme::INK, true);
                });
                text(g, fonts, *label, 15.0, color, false);
            });
        }
    });

    id
}

/// Returns (fill entity, value text entity). The caller can insert markers on
/// either entity for later updates.
#[allow(clippy::too_many_arguments)]
pub fn gauge<M: Bundle>(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: &str,
    bar_color: Color,
    fraction: f32,
    value: impl Into<String>,
    width: f32,
    marker: M,
) -> (Entity, Entity) {
    let row = parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            width: Val::Percent(100.0),
            ..default()
        })
        .id();

    let mut fill = Entity::PLACEHOLDER;
    let mut value_entity = Entity::PLACEHOLDER;

    parent.commands().entity(row).with_children(|p| {
        let lab = p
            .spawn(Node {
                width: Val::Px(74.0),
                flex_shrink: 0.0,
                ..default()
            })
            .id();
        p.commands().entity(lab).with_children(|l| {
            text(l, fonts, label, 14.0, theme::INK, true);
        });

        let track = p
            .spawn((
                Node {
                    width: Val::Px(width),
                    height: Val::Px(22.0),
                    border: UiRect::all(Val::Px(3.0)),
                    position_type: PositionType::Relative,
                    overflow: Overflow::clip(),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(theme::PAPER_LIGHT),
                BorderColor::all(theme::INK),
            ))
            .id();

        let fraction = fraction.clamp(0.0, 1.0);
        fill = p
            .commands()
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    height: Val::Percent(100.0),
                    width: Val::Percent(fraction * 100.0),
                    ..default()
                },
                BackgroundColor(bar_color),
                marker,
            ))
            .id();
        p.commands().entity(track).add_child(fill);

        value_entity = text(p, fonts, value, 15.0, theme::INK_SOFT, true);
    });

    (fill, value_entity)
}

/// A framed illustration surface. Absolute-positioned art goes inside.
pub fn art_frame(parent: &mut ChildSpawnerCommands, width: Val, height: Val, bg: Color) -> Entity {
    parent
        .spawn((
            Node {
                width,
                height,
                border: UiRect::all(Val::Px(4.0)),
                position_type: PositionType::Relative,
                overflow: Overflow::clip(),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(theme::INK),
        ))
        .id()
}

pub fn abs(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Color,
) -> Entity {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(x),
                top: Val::Px(y),
                width: Val::Px(width),
                height: Val::Px(height),
                ..default()
            },
            BackgroundColor(color),
        ))
        .id()
}

pub fn comic_rect(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Color,
    radius: f32,
) -> Entity {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(x),
                top: Val::Px(y),
                width: Val::Px(width),
                height: Val::Px(height),
                border: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(radius)),
                ..default()
            },
            BackgroundColor(color),
            BorderColor::all(theme::INK),
        ))
        .id()
}

pub fn circle(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    diameter: f32,
    color: Color,
) -> Entity {
    comic_rect(parent, x, y, diameter, diameter, color, diameter * 0.5)
}

pub fn key_value(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    key: &str,
    value: impl Into<String>,
) -> Entity {
    let id = parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            width: Val::Percent(100.0),
            ..default()
        })
        .id();

    parent.commands().entity(id).with_children(|p| {
        text(p, fonts, key, 17.0, theme::INK_SOFT, false);
        text(p, fonts, value, 18.0, theme::INK, true);
    });

    id
}

/// Bulk-line used on title and ending panels.
pub fn stats_strip(
    parent: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    cells: &[(&str, String)],
) -> Entity {
    let id = parent
        .spawn((Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: Val::Px(8.0),
            ..default()
        },))
        .id();

    parent.commands().entity(id).with_children(|p| {
        for (label, value) in cells {
            let cell = p
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(3.0),
                        padding: UiRect::all(Val::Px(7.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        flex_grow: 1.0,
                        ..default()
                    },
                    BackgroundColor(theme::PAPER_LIGHT),
                    BorderColor::all(theme::INK),
                ))
                .id();
            p.commands().entity(cell).with_children(|c| {
                text(c, fonts, *label, 12.0, theme::INK_SOFT, true);
                text(c, fonts, value.clone(), 19.0, theme::INK, true);
            });
        }
    });

    id
}

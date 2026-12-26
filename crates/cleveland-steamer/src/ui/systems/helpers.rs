//! Small UI mutation helpers shared across the systems.

use bevy::prelude::*;
use bevy::ui::Display;

use crate::net::{NetState, NetStatus};

use super::super::style::{DIM, GOLD, GREEN, RED};

pub(super) fn net_color(net: &NetState) -> Color {
    match net.status {
        NetStatus::Online => GREEN,
        NetStatus::Connecting => GOLD,
        NetStatus::Retrying => RED,
        NetStatus::Offline => DIM,
    }
}

pub(super) fn set_display(node: &mut Node, value: Display) {
    if node.display != value {
        node.display = value;
    }
}

pub(super) fn set_text(text: &mut Text, value: impl Into<String>) {
    let value = value.into();
    if text.0 != value {
        text.0 = value;
    }
}

pub(super) fn set_color(color: &mut TextColor, value: Color) {
    if color.0 != value {
        color.0 = value;
    }
}

pub(super) fn set_bg(bg: &mut BackgroundColor, value: Color) {
    if bg.0 != value {
        bg.0 = value;
    }
}

pub(super) fn set_border(border: &mut BorderColor, value: Color) {
    if border.top != value
        || border.right != value
        || border.bottom != value
        || border.left != value
    {
        *border = BorderColor::all(value);
    }
}

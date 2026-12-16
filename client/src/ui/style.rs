//! Theme palette, dimensions, and reusable UI bundle constructors.

use bevy::picking::cursor::EntityCursor;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::window::SystemCursorIcon;

use crate::game::UpgradeKind;

use super::components::HudText;
use super::resources::Fonts;

// Heritage palette: bottled greens, dark walnut, aged parchment, oxblood and
// antique brass, drawn from late-nineteenth-century railway posters and ledgers.
pub(super) const BG: Color = Color::srgb(0.078, 0.137, 0.110);
pub(super) const WOOD: Color = Color::srgb(0.180, 0.129, 0.094);
pub(super) const BRASS: Color = Color::srgb(0.824, 0.682, 0.388);
pub(super) const BRASS_DEEP: Color = Color::srgb(0.612, 0.478, 0.227);
pub(super) const FOOTER_DIM: Color = Color::srgb(0.792, 0.741, 0.620);

// Parchment panels and cards.
pub(super) const PANEL: Color = Color::srgb(0.929, 0.882, 0.761);
pub(super) const PANEL_LIGHT: Color = Color::srgb(0.961, 0.925, 0.835);
pub(super) const PANEL_HOVER: Color = Color::srgb(0.984, 0.957, 0.886);
pub(super) const PANEL_DIM: Color = Color::srgb(0.878, 0.827, 0.706);
pub(super) const PANEL_PRESSED: Color = Color::srgb(0.910, 0.863, 0.753);
pub(super) const CARD_BORDER: Color = Color::srgb(0.482, 0.357, 0.169);
pub(super) const CARD_INNER: Color = Color::srgb(0.706, 0.604, 0.404);
pub(super) const PAPER_EDGE: Color = Color::srgb(0.784, 0.710, 0.549);

// Sepia inks for use on paper.
pub(super) const INK: Color = Color::srgb(0.165, 0.114, 0.075);
pub(super) const INK_DARK: Color = Color::srgb(0.090, 0.059, 0.039);
pub(super) const MUTED: Color = Color::srgb(0.278, 0.208, 0.141);
pub(super) const DIM: Color = Color::srgb(0.376, 0.302, 0.220);

pub(super) const EMBER: Color = Color::srgb(0.490, 0.145, 0.090);
pub(super) const GOLD: Color = Color::srgb(0.420, 0.298, 0.102);
pub(super) const GREEN: Color = Color::srgb(0.118, 0.298, 0.180);
pub(super) const RED: Color = Color::srgb(0.549, 0.141, 0.110);

// The scene is a tinted Victorian railway lithograph.
pub(super) const SKY: Color = Color::srgb(0.788, 0.682, 0.486);
pub(super) const SKY_HORIZON: Color = Color::srgb(0.745, 0.498, 0.294);
pub(super) const HILL_FAR: Color = Color::srgb(0.561, 0.478, 0.322);
pub(super) const HILL_NEAR: Color = Color::srgb(0.369, 0.361, 0.231);
pub(super) const TRACK_BASE: Color = Color::srgb(0.247, 0.184, 0.125);
pub(super) const TRACK_RAIL: Color = Color::srgb(0.663, 0.514, 0.243);
pub(super) const SLEEPER: Color = Color::srgb(0.322, 0.196, 0.122);
pub(super) const STEAM: Color = Color::srgb(0.961, 0.925, 0.847);
pub(super) const SUN: Color = Color::srgb(0.722, 0.290, 0.141);

pub(super) const TRAIN_DARK: Color = Color::srgb(0.169, 0.129, 0.102);
pub(super) const TRAIN_RED: Color = Color::srgb(0.494, 0.145, 0.098);
pub(super) const TRAIN_METAL: Color = Color::srgb(0.718, 0.573, 0.294);
pub(super) const OUTLINE: Color = Color::srgb(0.106, 0.071, 0.047);

pub(super) const WATER_BUTTON: Color = Color::srgb(0.153, 0.282, 0.361);
pub(super) const WATER_BUTTON_HOVER: Color = Color::srgb(0.184, 0.333, 0.424);
pub(super) const WATER_BUTTON_PRESSED: Color = Color::srgb(0.122, 0.227, 0.290);
pub(super) const AIR_BUTTON: Color = Color::srgb(0.204, 0.310, 0.322);
pub(super) const AIR_BUTTON_HOVER: Color = Color::srgb(0.247, 0.376, 0.388);
pub(super) const AIR_BUTTON_PRESSED: Color = Color::srgb(0.161, 0.243, 0.251);
pub(super) const KINDLE_BUTTON: Color = Color::srgb(0.451, 0.145, 0.098);
pub(super) const KINDLE_BUTTON_HOVER: Color = Color::srgb(0.541, 0.184, 0.122);
pub(super) const KINDLE_BUTTON_PRESSED: Color = Color::srgb(0.349, 0.110, 0.075);
pub(super) const ACTION_BUTTON_DISABLED: Color = Color::srgb(0.302, 0.282, 0.231);

// Brass-bezelled instruments on the parchment gauge card.
pub(super) const GAUGE_TRACK: Color = Color::srgb(0.122, 0.098, 0.082);
pub(super) const GAUGE_RECOMMENDED: Color = Color::srgb(0.345, 0.678, 0.427);
pub(super) const GAUGE_NEEDLE: Color = Color::srgb(0.976, 0.945, 0.866);
pub(super) const GAUGE_WARNING: Color = Color::srgb(1.0, 0.451, 0.322);
pub(super) const GAUGE_BOILER: Color = Color::srgb(0.369, 0.663, 0.753);
pub(super) const GAUGE_TENDER: Color = Color::srgb(0.278, 0.522, 0.627);
pub(super) const GAUGE_COAL: Color = Color::srgb(0.922, 0.561, 0.200);
pub(super) const GAUGE_AIR: Color = Color::srgb(0.659, 0.808, 0.769);
pub(super) const GAUGE_HEAT: Color = Color::srgb(0.890, 0.369, 0.192);

pub(super) const FURNACE_BRICK: Color = Color::srgb(0.435, 0.184, 0.129);
pub(super) const FURNACE_BRICK_HOVER: Color = Color::srgb(0.502, 0.220, 0.149);
pub(super) const FURNACE_BRICK_PRESSED: Color = Color::srgb(0.349, 0.141, 0.098);
pub(super) const FURNACE_MORTAR: Color = Color::srgb(0.235, 0.122, 0.086);
pub(super) const FURNACE_IRON: Color = Color::srgb(0.165, 0.141, 0.125);
pub(super) const FIREBOX_DARK: Color = Color::srgb(0.063, 0.043, 0.035);
pub(super) const FIRE_DEEP: Color = Color::srgb(0.639, 0.165, 0.063);
pub(super) const FIRE_HOT: Color = Color::srgb(0.949, 0.639, 0.180);
pub(super) const FIRE_CORE: Color = Color::srgb(1.0, 0.914, 0.651);
pub(super) const COAL_LUMP: Color = Color::srgb(0.090, 0.075, 0.078);
pub(super) const COAL_EDGE: Color = Color::srgb(0.290, 0.251, 0.235);

pub(super) const SCENE_HEIGHT: f32 = 128.0;
pub(super) const SCENE_BORDER: f32 = 3.0;
pub(super) const SLEEPER_SPACING: f32 = 56.0;
pub(super) const SLEEPERS_PER_STRIP: usize = 48;
pub(super) const STRIP_WIDTH: f32 = SLEEPER_SPACING * SLEEPERS_PER_STRIP as f32;
pub(super) const PIXELS_PER_METER: f64 = 12.0;
pub(super) const CLOUD_SPAN: f32 = 1_600.0;

pub(super) const POINTER_CURSOR: EntityCursor = EntityCursor::System(SystemCursorIcon::Pointer);
pub(super) const TEXT_CURSOR: EntityCursor = EntityCursor::System(SystemCursorIcon::Text);
pub(super) fn card_node() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect::all(px(8.0)),
        row_gap: px(1.0),
        border: UiRect::all(px(2.0)),
        border_radius: BorderRadius::all(px(4.0)),
        ..default()
    }
}

pub(super) fn paper_style() -> impl Bundle {
    (
        BackgroundColor(PANEL),
        BorderColor::all(CARD_BORDER),
        Outline::new(px(1.0), px(3.0), CARD_INNER),
        BoxShadow::new(
            Color::srgba(0.01, 0.015, 0.01, 0.45),
            px(0.0),
            px(3.0),
            px(0.0),
            px(8.0),
        ),
    )
}

pub(super) fn hud_text(
    value: impl Into<String>,
    font: &Handle<Font>,
    size: f32,
    color: Color,
    hud: HudText,
) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        LetterSpacing::Px(0.2),
        hud,
    )
}

pub(super) fn hud_heading(
    value: impl Into<String>,
    fonts: &Fonts,
    size: f32,
    color: Color,
    hud: HudText,
) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font: fonts.heading.clone().into(),
            font_size: FontSize::Px(size),
            weight: FontWeight::BOLD,
            ..default()
        },
        TextColor(color),
        LetterSpacing::Px((size * 0.06).clamp(0.4, 1.0)),
        hud,
    )
}

pub(super) fn heading_label(value: &str, fonts: &Fonts, color: Color, size: f32) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font: fonts.heading.clone().into(),
            font_size: FontSize::Px(size),
            weight: FontWeight::EXTRA_BOLD,
            ..default()
        },
        TextColor(color),
        LetterSpacing::Px((size * 0.07).clamp(0.4, 1.1)),
    )
}

pub(super) fn upgrade_color(kind: UpgradeKind) -> Color {
    match kind {
        UpgradeKind::Shovel => Color::srgb(0.530, 0.170, 0.110),
        UpgradeKind::Fire => Color::srgb(0.550, 0.350, 0.080),
        UpgradeKind::Wheels => Color::srgb(0.165, 0.353, 0.227),
        UpgradeKind::Stoker => Color::srgb(0.155, 0.280, 0.390),
        UpgradeKind::Conductor => Color::srgb(0.340, 0.170, 0.350),
    }
}

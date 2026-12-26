//! Theme palette, dimensions, and reusable UI bundle constructors.

use bevy::picking::cursor::EntityCursor;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::window::SystemCursorIcon;

use super::components::HudText;
use super::resources::Fonts;

// Heritage palette: bottled greens, dark walnut, aged parchment, oxblood and
// antique brass, drawn from late-nineteenth-century railway posters and ledgers.
pub(super) const BG: Color = Color::srgb(0.078, 0.137, 0.110);
pub(crate) const BRASS: Color = Color::srgb(0.824, 0.682, 0.388);
pub(super) const FOOTER_DIM: Color = Color::srgb(0.792, 0.741, 0.620);

// Parchment panels and cards.
pub(super) const PANEL: Color = Color::srgb(0.929, 0.882, 0.761);
pub(crate) const PANEL_LIGHT: Color = Color::srgb(0.961, 0.925, 0.835);
pub(super) const PANEL_DIM: Color = Color::srgb(0.878, 0.827, 0.706);
pub(super) const CARD_BORDER: Color = Color::srgb(0.482, 0.357, 0.169);
pub(super) const CARD_INNER: Color = Color::srgb(0.706, 0.604, 0.404);
pub(super) const PAPER_EDGE: Color = Color::srgb(0.784, 0.710, 0.549);

// Sepia inks for use on paper.
pub(super) const INK: Color = Color::srgb(0.165, 0.114, 0.075);
pub(crate) const INK_DARK: Color = Color::srgb(0.090, 0.059, 0.039);
pub(super) const MUTED: Color = Color::srgb(0.278, 0.208, 0.141);
pub(super) const DIM: Color = Color::srgb(0.376, 0.302, 0.220);

pub(super) const EMBER: Color = Color::srgb(0.490, 0.145, 0.090);
pub(super) const GOLD: Color = Color::srgb(0.420, 0.298, 0.102);
pub(super) const GREEN: Color = Color::srgb(0.118, 0.298, 0.180);
pub(super) const RED: Color = Color::srgb(0.549, 0.141, 0.110);

// Gauges and warning tones.
pub(super) const GAUGE_WARNING: Color = Color::srgb(1.0, 0.451, 0.322);
pub(super) const GAUGE_HEAT: Color = Color::srgb(0.890, 0.369, 0.192);
pub(super) const GAUGE_PRESSURE: Color = Color::srgb(0.290, 0.514, 0.494);

// Furnace cab scene, sampled from a steam locomotive backhead: bottle-green
// cab panels, blued riveted iron, cast gunmetal, brass fittings, and red
// spoked valve wheels.
pub(super) const FIREBOX_DARK: Color = Color::srgb(0.035, 0.031, 0.031);
pub(super) const FIRE_DEEP: Color = Color::srgb(0.639, 0.165, 0.063);

pub(super) const FURNACE_CAB: Color = Color::srgb(0.055, 0.102, 0.071);
pub(super) const FURNACE_CAB_HOVER: Color = Color::srgb(0.086, 0.153, 0.102);
pub(super) const FURNACE_CAB_PRESSED: Color = Color::srgb(0.039, 0.075, 0.055);

pub(super) const CAB_GREEN_DEEP: Color = Color::srgb(0.039, 0.075, 0.055);
pub(super) const CAB_GREEN: Color = Color::srgb(0.110, 0.180, 0.122);
pub(super) const CAB_GREEN_MID: Color = Color::srgb(0.180, 0.282, 0.180);
pub(super) const CAB_GREEN_LIGHT: Color = Color::srgb(0.243, 0.376, 0.247);
pub(super) const CAB_GREEN_TRIM: Color = Color::srgb(0.369, 0.514, 0.322);
pub(super) const CAB_WINDOW: Color = Color::srgb(0.760, 0.800, 0.847);

pub(super) const BACKHEAD: Color = Color::srgb(0.110, 0.114, 0.133);
pub(super) const BACKHEAD_MID: Color = Color::srgb(0.161, 0.169, 0.204);
pub(super) const BACKHEAD_LIGHT: Color = Color::srgb(0.243, 0.259, 0.314);

pub(super) const IRON_SEAM: Color = Color::srgb(0.039, 0.043, 0.055);
pub(super) const IRON_DARK: Color = Color::srgb(0.078, 0.086, 0.110);
pub(super) const IRON_BODY: Color = Color::srgb(0.137, 0.149, 0.184);
pub(super) const IRON_MID: Color = Color::srgb(0.235, 0.255, 0.310);
pub(super) const IRON_LIGHT: Color = Color::srgb(0.380, 0.416, 0.494);
pub(super) const IRON_GLINT: Color = Color::srgb(0.647, 0.694, 0.780);
pub(super) const CAST_IRON: Color = Color::srgb(0.305, 0.329, 0.408);
pub(super) const CAST_IRON_LIGHT: Color = Color::srgb(0.482, 0.514, 0.612);
pub(super) const STEEL_PLATE_EDGE: Color = Color::srgb(0.302, 0.329, 0.392);
pub(super) const FLOOR_STEEL: Color = Color::srgb(0.545, 0.592, 0.678);
pub(super) const FLOOR_HIGHLIGHT: Color = Color::srgb(0.690, 0.733, 0.808);

pub(super) const WHEEL_RED: Color = Color::srgb(0.839, 0.278, 0.157);
pub(super) const WHEEL_RED_BRIGHT: Color = Color::srgb(0.949, 0.404, 0.231);
pub(super) const WHEEL_RED_DARK: Color = Color::srgb(0.510, 0.133, 0.075);

pub(super) const GAUGE_FACE: Color = Color::srgb(0.961, 0.886, 0.714);
pub(super) const GAUGE_INK: Color = Color::srgb(0.090, 0.075, 0.055);
pub(super) const BRASS_HIGHLIGHT: Color = Color::srgb(0.949, 0.820, 0.502);
pub(super) const BRASS_MID: Color = Color::srgb(0.741, 0.588, 0.302);
pub(super) const BRASS_SHADOW: Color = Color::srgb(0.388, 0.294, 0.133);

pub(super) const PLAQUE_BG: Color = Color::srgb(0.063, 0.055, 0.047);
pub(super) const PLAQUE_EDGE: Color = Color::srgb(0.596, 0.478, 0.263);
pub(super) const PLAQUE_TEXT: Color = Color::srgb(0.941, 0.894, 0.776);

// Gauge dial geometry: the needle sweeps 240 degrees, from lower-left (zero)
// through top-centre (half) to lower-right (full scale).
pub(super) const PRESSURE_START_DEG: f32 = -120.0;
pub(super) const PRESSURE_SWEEP_DEG: f32 = 240.0;

// Mobile-portrait page rhythm. The furnace panel takes the leftover height.
pub(super) const PAGE_PADDING: f32 = 0.0;
pub(super) const PAGE_GAP: f32 = 5.0;

pub(crate) const POINTER_CURSOR: EntityCursor = EntityCursor::System(SystemCursorIcon::Pointer);
pub(super) const TEXT_CURSOR: EntityCursor = EntityCursor::System(SystemCursorIcon::Text);
pub(super) fn card_node() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        padding: UiRect {
            left: px(9.0),
            right: px(9.0),
            top: px(5.0),
            bottom: px(5.0),
        },
        row_gap: px(3.0),
        border: UiRect::all(px(1.0)),
        border_radius: BorderRadius::all(px(4.0)),
        ..default()
    }
}

pub(super) fn paper_style() -> impl Bundle {
    (BackgroundColor(PANEL), BorderColor::all(CARD_INNER))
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

pub(super) fn spawn_ornament_rule(parent: &mut ChildSpawnerCommands, color: Color) {
    parent
        .spawn(Node {
            width: percent(100.0),
            height: px(6.0),
            align_items: AlignItems::Center,
            column_gap: px(5.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: px(1.0),
                    ..default()
                },
                BackgroundColor(color),
            ));
            row.spawn((
                Node {
                    width: px(4.0),
                    height: px(4.0),
                    ..default()
                },
                BackgroundColor(color),
                UiTransform {
                    rotation: Rot2::radians(std::f32::consts::FRAC_PI_4),
                    ..default()
                },
            ));
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    height: px(1.0),
                    ..default()
                },
                BackgroundColor(color),
            ));
        });
}

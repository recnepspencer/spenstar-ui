//! Role-based tokens resolved for one appearance.
use egui::Color32;

use super::{
    Accent, Mode, Palette,
    palette::{mix, rgb},
};

/// Role-based canvas, text, and feedback colors.
#[derive(Clone, Copy, Debug)]
pub struct Semantics {
    /// Window frame behind the app canvas.
    pub chrome: Color32,
    /// App canvas.
    pub background: Color32,
    /// Main panel fill.
    pub surface: Color32,
    /// Menus and raised panels.
    pub surface_elevated: Color32,
    /// Recessed areas and secondary controls.
    pub surface_subtle: Color32,
    /// Secondary control fill.
    pub surface_secondary: Color32,
    /// Tertiary control fill.
    pub surface_tertiary: Color32,
    /// Filled control hover state.
    pub field_hover: Color32,
    /// Popover surface.
    pub overlay: Color32,
    /// Popover perimeter.
    pub overlay_border: Color32,
    /// Modal backdrop.
    pub scrim: Color32,
    /// Segmented control track.
    pub segmented_track: Color32,
    /// Unselected radio indicator.
    pub radio_fill: Color32,
    /// Control outline.
    pub border: Color32,
    /// Higher-contrast hairline for controls on the canvas.
    pub border_strong: Color32,
    /// Panel outline.
    pub border_subtle: Color32,
    /// Section separator.
    pub divider: Color32,
    /// Faint rule between adjacent regions of one surface.
    pub separator: Color32,
    /// Primary text.
    pub text_primary: Color32,
    /// Secondary text.
    pub text_secondary: Color32,
    /// Lower-emphasis text.
    pub text_muted: Color32,
    /// Muted text that stays legible on tinted rows and fills.
    pub text_muted_strong: Color32,
    /// Neutral actions.
    pub default: Palette,
    /// Primary actions.
    pub accent: Palette,
    /// Positive feedback.
    pub success: Palette,
    /// Caution.
    pub warning: Palette,
    /// Destructive actions or errors.
    pub danger: Palette,
    /// Supplementary teal category.
    pub teal: Palette,
    /// Supplementary violet category.
    pub violet: Palette,
    /// High-contrast accent ink for navigation text and icons.
    pub nav_accent: Color32,
    /// High-contrast positive ink for navigation text and icons.
    pub nav_success: Color32,
    /// High-contrast caution ink for navigation text and icons.
    pub nav_warning: Color32,
    /// High-contrast destructive ink for navigation text and icons.
    pub nav_danger: Color32,
    /// High-contrast teal ink for navigation text and icons.
    pub nav_teal: Color32,
    /// High-contrast violet ink for navigation text and icons.
    pub nav_violet: Color32,
}

impl Semantics {
    pub(super) fn resolve(mode: Mode, accent: Accent) -> Self {
        let light = mode == Mode::Light;
        let pick = |light_hex, dark_hex| rgb(if light { light_hex } else { dark_hex });
        let surface = pick(0xFFFFFF, 0x151518);
        let border = pick(0xE4E4E7, 0x27272A);
        let primary = pick(0x18181B, 0xFAFAFA);
        let muted_strong = pick(0x52525B, 0xD4D4D8);
        let subtle = pick(0xF5F5F5, 0x121215);
        let line = pick(0xE4E4E7, 0x212124);
        let neutral = pick(0xEBEBEC, 0x27272A);
        let palette = |base| Palette::derive(base, surface);
        let mut primary_action = palette(accent.color());
        if accent == Accent::Blue {
            primary_action.foreground = rgb(0xFCFCFC);
            if light {
                primary_action.ring = rgb(0x035EB0);
            }
        }
        let mut success = palette(rgb(0x17C964));
        success.soft = mix(surface, rgb(0x14C965), 0.15);
        success.ring = pick(0x2B7745, 0x7AE8AD);
        let mut warning = palette(pick(0xF5A524, 0xF7B750));
        if light {
            warning.ring = rgb(0x8A5600);
        }
        let mut danger = palette(pick(0xFF383C, 0xDB3B3E));
        danger.ring = pick(0xA91F29, 0xFF8185);
        let nav_teal = pick(0x007476, 0x5BD4CD);
        let nav_violet = pick(0x7937B4, 0xD0A0F8);
        Self {
            chrome: pick(0xF6F6F7, 0x1A1A1D),
            background: pick(0xFFFFFF, 0x0E0E10),
            surface,
            surface_elevated: pick(0xFFFFFF, 0x232325),
            surface_subtle: subtle,
            surface_secondary: pick(0xF4F4F5, 0x1C1C20),
            surface_tertiary: pick(0xE4E4E7, 0x27272A),
            field_hover: pick(0xE8E8EA, 0x2E2E32),
            overlay: pick(0xFFFFFF, 0x18181B),
            overlay_border: if light { border } else { rgb(0x2E2E32) },
            scrim: Color32::from_black_alpha(if light { 104 } else { 168 }),
            segmented_track: if light { neutral } else { subtle },
            radio_fill: pick(0xE4E4E7, 0x27272A),
            border,
            border_strong: pick(0xD4D4D8, 0x3F3F46),
            border_subtle: line,
            divider: line,
            separator: pick(0xECECEE, 0x1F1F23),
            text_primary: primary,
            text_secondary: muted_strong,
            text_muted: pick(0x71717A, 0xA1A1AA),
            text_muted_strong: muted_strong,
            default: Palette {
                foreground: primary,
                ..palette(neutral)
            },
            accent: primary_action,
            success,
            warning,
            danger,
            teal: Palette::ink(nav_teal, surface),
            violet: Palette::ink(nav_violet, surface),
            nav_accent: pick(0x0958B5, 0x80BBFF),
            nav_success: pick(0x076B3F, 0x54D995),
            nav_warning: pick(0x884900, 0xF0B653),
            nav_danger: pick(0xBA2341, 0xFF8799),
            nav_teal,
            nav_violet,
        }
    }
}

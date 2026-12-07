//! Semantic color families and the color math that derives them.
use egui::Color32;

/// A semantic color family with derived interaction states.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Solid fill.
    pub base: Color32,
    /// Contrasting text on solid fills.
    pub foreground: Color32,
    /// Hovered solid fill.
    pub hover: Color32,
    /// Pressed solid fill.
    pub active: Color32,
    /// Subtle background.
    pub soft: Color32,
    /// Hovered subtle background.
    pub soft_hover: Color32,
    /// Outline or foreground on subtle fills.
    pub ring: Color32,
}

impl Palette {
    pub(super) fn derive(base: Color32, surface: Color32) -> Self {
        let [r, g, b, a] = base.to_srgba_unmultiplied();
        let base = mix(surface, Color32::from_rgb(r, g, b), f32::from(a) / 255.);
        let (foreground, shade) = if luminance(base) > 0.179 {
            (Color32::BLACK, Color32::WHITE)
        } else {
            (Color32::WHITE, Color32::BLACK)
        };
        let ring = if luminance(surface) > 0.179 {
            mix(base, Color32::BLACK, 0.25)
        } else {
            mix(base, Color32::WHITE, 0.4)
        };
        Self {
            base,
            foreground,
            hover: mix(base, shade, 0.10),
            active: mix(base, shade, 0.20),
            soft: mix(surface, base, 0.14),
            soft_hover: mix(surface, base, 0.23),
            ring,
        }
    }

    /// A family whose solid fill is already a legible ink on the surface.
    pub(super) fn ink(ink: Color32, surface: Color32) -> Self {
        Self {
            ring: ink,
            ..Self::derive(ink, surface)
        }
    }
}

pub(super) const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub(crate) fn mix(a: Color32, b: Color32, factor: f32) -> Color32 {
    let [ar, ag, ab, aa] = a.to_array();
    let [br, bg, bb, ba] = b.to_array();
    let channel = |a: u8, b: u8| egui::lerp(f32::from(a)..=f32::from(b), factor).round() as u8;
    Color32::from_rgba_premultiplied(
        channel(ar, br),
        channel(ag, bg),
        channel(ab, bb),
        channel(aa, ba),
    )
}

pub(crate) fn luminance(color: Color32) -> f32 {
    let [r, g, b, _] = color.to_array().map(|v| {
        let c = f32::from(v) / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

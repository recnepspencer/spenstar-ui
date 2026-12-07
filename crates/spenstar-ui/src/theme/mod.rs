//! Primitive, semantic, and component-facing design tokens.
mod palette;
mod semantics;

pub use palette::Palette;
pub(crate) use palette::{luminance, mix};
pub use semantics::Semantics;

use egui::{Color32, Context, CornerRadius, Shadow, Stroke, Visuals};

/// Raw design values shared by both appearances.
pub mod primitives {
    use egui::Color32;

    /// Four-point spacing scale.
    pub const SPACE: [f32; 10] = [0., 4., 8., 12., 16., 20., 24., 32., 40., 48.];
    /// Neutral ramp from light to dark.
    pub const NEUTRAL: [Color32; 13] = [
        Color32::from_rgb(255, 255, 255),
        Color32::from_rgb(245, 245, 245),
        Color32::from_rgb(239, 239, 240),
        Color32::from_rgb(228, 228, 231),
        Color32::from_rgb(221, 222, 224),
        Color32::from_rgb(159, 159, 169),
        Color32::from_rgb(113, 113, 122),
        Color32::from_rgb(82, 82, 91),
        Color32::from_rgb(40, 40, 44),
        Color32::from_rgb(39, 39, 42),
        Color32::from_rgb(35, 35, 37),
        Color32::from_rgb(24, 24, 27),
        Color32::from_rgb(6, 6, 7),
    ];
}

/// Light or dark appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Light canvas and dark text.
    #[default]
    Light,
    /// Dark canvas and light text.
    Dark,
}

/// Built-in and user-defined accent colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accent {
    /// Blue.
    #[default]
    Blue,
    /// Indigo.
    Indigo,
    /// Violet.
    Violet,
    /// Emerald.
    Emerald,
    /// Amber.
    Amber,
    /// Rose.
    Rose,
    /// Slate.
    Slate,
    /// A user-supplied color, composited over the surface if translucent.
    Custom(Color32),
}

impl Accent {
    /// All built-in presets.
    pub const PRESETS: [Self; 7] = [
        Self::Blue,
        Self::Indigo,
        Self::Violet,
        Self::Emerald,
        Self::Amber,
        Self::Rose,
        Self::Slate,
    ];

    /// Primitive accent color.
    pub const fn color(self) -> Color32 {
        match self {
            Self::Blue => Color32::from_rgb(4, 133, 247),
            Self::Indigo => Color32::from_rgb(79, 70, 229),
            Self::Violet => Color32::from_rgb(124, 58, 237),
            Self::Emerald => Color32::from_rgb(5, 150, 105),
            Self::Amber => Color32::from_rgb(217, 119, 6),
            Self::Rose => Color32::from_rgb(225, 29, 72),
            Self::Slate => Color32::from_rgb(71, 85, 105),
            Self::Custom(color) => color,
        }
    }
}

/// Corner radii in egui points, capped to half the shortest widget edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Radius {
    /// Two points.
    Xs,
    /// Four points.
    Sm,
    /// Eight points.
    Md,
    /// Twelve points.
    Lg,
    /// Sixteen points.
    Xl,
    /// Pill when supported by egui's radius representation.
    Full,
    /// Nine points, for dense 28-point buttons and inputs.
    Control,
    /// A caller-supplied radius in points.
    Custom(u8),
}

impl Radius {
    /// Resolve the radius for a widget of the given size.
    pub fn for_size(self, size: egui::Vec2) -> CornerRadius {
        let max = match self {
            Self::Xs => 2.,
            Self::Sm => 4.,
            Self::Md => 8.,
            Self::Lg => 12.,
            Self::Xl => 16.,
            Self::Full => 255.,
            Self::Control => 9.,
            Self::Custom(points) => f32::from(points),
        };
        CornerRadius::same((size.x.min(size.y) * 0.5).clamp(0., max) as u8)
    }
}

/// Resolved appearance for one mode and accent.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// Light or dark mode.
    pub mode: Mode,
    /// Accent selection.
    pub accent: Accent,
    /// Resolved design tokens.
    pub colors: Semantics,
}

impl Default for Theme {
    fn default() -> Self {
        Self::new(Mode::Light, Accent::Blue)
    }
}

impl Theme {
    /// Resolve a theme from its appearance and accent.
    pub fn new(mode: Mode, accent: Accent) -> Self {
        Self {
            mode,
            accent,
            colors: Semantics::resolve(mode, accent),
        }
    }

    pub(crate) fn focus_color(self) -> Color32 {
        match self.accent {
            Accent::Blue => self.colors.accent.base,
            _ => self.colors.accent.ring,
        }
    }

    /// Soft shadow for an elevated surface.
    pub fn shadow(self) -> Shadow {
        Shadow {
            offset: [0, 2],
            blur: 8,
            spread: 0,
            color: Color32::from_black_alpha(if self.mode == Mode::Dark { 64 } else { 12 }),
        }
    }

    /// Register the bundled fonts and apply the theme.
    pub fn install(self, ctx: &Context) {
        crate::typography::install(ctx);
        self.apply(ctx);
    }

    /// Synchronize egui visuals and make the theme available to components.
    pub fn apply(self, ctx: &Context) {
        let c = self.colors;
        let (mode, mut visuals) = match self.mode {
            Mode::Light => (egui::Theme::Light, Visuals::light()),
            Mode::Dark => (egui::Theme::Dark, Visuals::dark()),
        };
        visuals.override_text_color = Some(c.text_primary);
        visuals.panel_fill = c.background;
        visuals.window_fill = c.overlay;
        visuals.window_stroke = Stroke::new(1., c.border_subtle);
        visuals.window_shadow = self.shadow();
        visuals.popup_shadow = self.shadow();
        visuals.extreme_bg_color = c.surface_secondary;
        visuals.faint_bg_color = c.surface_subtle;
        visuals.code_bg_color = c.surface_subtle;
        visuals.hyperlink_color = c.accent.ring;
        visuals.warn_fg_color = c.warning.ring;
        visuals.error_fg_color = c.danger.ring;
        visuals.selection.bg_fill = c.accent.soft_hover;
        visuals.selection.stroke = Stroke::new(1., c.text_primary);
        let widgets = &mut visuals.widgets;
        for (widget, fill) in [
            (&mut widgets.noninteractive, c.surface),
            (&mut widgets.inactive, c.surface_subtle),
            (&mut widgets.hovered, c.default.hover),
            (&mut widgets.active, c.accent.soft_hover),
            (&mut widgets.open, c.accent.soft),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::new(1., c.border);
            widget.fg_stroke = Stroke::new(1., c.text_primary);
            widget.corner_radius = CornerRadius::same(6);
        }
        widgets.noninteractive.bg_stroke = Stroke::new(1., c.divider);
        ctx.set_visuals_of(mode, visuals);
        ctx.set_theme(mode);
        ctx.data_mut(|data| data.insert_temp(egui::Id::unique("spenstar-ui/theme"), self));
    }

    /// Read the installed theme, falling back to the current egui appearance.
    pub fn current(ctx: &Context) -> Self {
        ctx.data(|data| data.get_temp(egui::Id::unique("spenstar-ui/theme")))
            .unwrap_or_else(|| {
                let mode = if ctx.theme() == egui::Theme::Dark {
                    Mode::Dark
                } else {
                    Mode::Light
                };
                Self::new(mode, Accent::Blue)
            })
    }
}

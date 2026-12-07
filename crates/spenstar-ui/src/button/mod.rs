//! Buttons, segmented controls, and links.
mod group;
mod size;
mod trigger;

use group::Segment;
pub use group::{ButtonGroup, ToggleButton, ToggleButtonGroup};
pub use size::Size;
pub use trigger::{CloseButton, Link};

use std::sync::Arc;

use egui::{
    Color32, CursorIcon, Galley, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget,
    WidgetInfo, pos2, vec2,
};

use crate::{
    Theme,
    icon::IconSource,
    motion,
    overlay::tooltip_with_kbd,
    theme::{Radius, mix, primitives},
    typography::Type,
};

/// The visual treatment for a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    /// High-emphasis accent.
    #[default]
    Accent,
    /// Filled neutral.
    Secondary,
    /// Tonal accent.
    Soft,
    /// Bordered neutral.
    Outline,
    /// Transparent until interaction.
    Ghost,
    /// Destructive action.
    Danger,
    /// Tonal destructive action.
    DangerSoft,
}

/// A text or icon trigger. The label also supplies its accessible name.
#[derive(Clone, Debug)]
pub struct Button {
    label: String,
    variant: Variant,
    size: Size,
    leading: Option<IconSource>,
    trailing: Option<IconSource>,
    icon_only: bool,
    enabled: bool,
    loading: bool,
    tooltip: Option<String>,
    shortcut: Option<String>,
    radius: Radius,
    min_width: f32,
}

impl Button {
    /// Create a labeled accent button.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: Variant::Accent,
            size: Size::Md,
            leading: None,
            trailing: None,
            icon_only: false,
            enabled: true,
            loading: false,
            tooltip: None,
            shortcut: None,
            radius: Radius::Full,
            min_width: 0.,
        }
    }

    /// Set the button's visual treatment.
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Set the height and padding.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Set a minimum width for a text button, centering its label and icons.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = if width.is_finite() { width.max(0.) } else { 0. };
        self
    }

    /// Set the corner radius token.
    pub fn radius(mut self, radius: Radius) -> Self {
        self.radius = radius;
        self
    }

    /// Use the dense desktop treatment: 28 points tall with a nine-point radius.
    pub fn dense(self) -> Self {
        self.size(Size::Xs).radius(Radius::Control)
    }

    /// Set a leading Lucide or custom SVG icon.
    pub fn leading(mut self, icon: impl Into<IconSource>) -> Self {
        self.leading = Some(icon.into());
        self
    }

    /// Set a trailing Lucide or custom SVG icon.
    pub fn trailing(mut self, icon: impl Into<IconSource>) -> Self {
        self.trailing = Some(icon.into());
        self
    }

    /// Show the icon visually and use the label for accessibility and the tooltip.
    pub fn icon_only(mut self, icon: impl Into<IconSource>) -> Self {
        self.leading = Some(icon.into());
        self.trailing = None;
        self.icon_only = true;
        self
    }

    /// Disable pointer and keyboard activation while retaining the normal layout.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Show a spinner in the leading slot and suppress activation.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Provide a hover hint, including when the button is disabled.
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Show the hint as a compact tooltip with this keyboard shortcut chip.
    ///
    /// The hint text is the tooltip, or the label when none is set. A blank shortcut omits the chip.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Render the button.
    pub fn show(self, ui: &mut Ui) -> Response {
        self.ui(ui)
    }

    fn render(self, ui: &mut Ui, segment: Segment, selected: Option<bool>) -> Response {
        let enabled = self.enabled && !self.loading;
        let shortcut = self.shortcut.clone();
        let tooltip = self
            .tooltip
            .clone()
            .or_else(|| (self.icon_only || shortcut.is_some()).then(|| self.label.clone()));
        let response = if enabled {
            self.draw(ui, segment, selected)
        } else {
            ui.add_enabled_ui(false, |ui| self.draw(ui, segment, selected))
                .inner
        };
        if let Some(tooltip) = tooltip {
            if shortcut.is_some() {
                tooltip_with_kbd(response, &tooltip, shortcut.as_deref())
            } else if response.enabled() {
                response.on_hover_text(tooltip)
            } else {
                response.on_disabled_hover_text(tooltip)
            }
        } else {
            response
        }
    }

    fn label_galley(&self, ui: &Ui) -> Option<Arc<Galley>> {
        (!self.icon_only).then(|| {
            let mut font = Type::Label.font();
            font.size = self.size.dimensions().3;
            ui.painter()
                .layout_no_wrap(self.label.clone(), font, Color32::PLACEHOLDER)
        })
    }

    fn icon_slot_width(&self, present: bool) -> f32 {
        if present {
            self.size.dimensions().2 + primitives::SPACE[2]
        } else {
            0.
        }
    }

    fn width(&self, label: Option<&Galley>) -> f32 {
        let (height, padding, _, _) = self.size.dimensions();
        if self.icon_only {
            height
        } else {
            label.map_or(0., |text| text.size().x)
                + 2. * padding
                + self.icon_slot_width(self.leading.is_some() || self.loading)
                + self.icon_slot_width(self.trailing.is_some())
        }
    }

    pub(crate) fn natural_width(&self, ui: &Ui) -> f32 {
        self.width(self.label_galley(ui).as_deref())
            .max(self.min_width * f32::from(!self.icon_only))
    }

    fn draw(self, ui: &mut Ui, segment: Segment, selected: Option<bool>) -> Response {
        let (height, padding, icon_size, _) = self.size.dimensions();
        let galley = self.label_galley(ui);
        let natural_width = self.width(galley.as_deref());
        let width = natural_width.max(self.min_width * f32::from(!self.icon_only));
        let leading_width = self.icon_slot_width(self.leading.is_some() || self.loading);
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        response.widget_info(|| {
            let label = if self.loading {
                format!("{} (loading)", self.label)
            } else {
                self.label.clone()
            };
            if let Some(selected) = selected {
                WidgetInfo::selected(Role::Button, response.enabled(), selected, label)
            } else {
                WidgetInfo::labeled(Role::Button, response.enabled(), label)
            }
        });
        if !ui.is_rect_visible(rect) {
            return response;
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let colors = Theme::current(ui.ctx()).colors;
        let [base, hover, active, text, border] = match self.variant {
            Variant::Accent | Variant::Danger | Variant::Secondary => {
                let palette = match self.variant {
                    Variant::Accent => colors.accent,
                    Variant::Danger => colors.danger,
                    _ => colors.default,
                };
                [
                    palette.base,
                    palette.hover,
                    palette.active,
                    palette.foreground,
                    Color32::TRANSPARENT,
                ]
            }
            Variant::DangerSoft => [
                colors.danger.soft,
                colors.danger.soft_hover,
                colors.danger.soft_hover,
                colors.danger.ring,
                Color32::TRANSPARENT,
            ],
            Variant::Soft => [
                colors.accent.soft,
                colors.accent.soft_hover,
                colors.accent.soft_hover,
                colors.text_primary,
                Color32::TRANSPARENT,
            ],
            // Translucent feedback leaves the sliding selection visible underneath.
            Variant::Ghost if selected.is_some() => [
                Color32::TRANSPARENT,
                colors.text_primary.gamma_multiply(0.08),
                colors.text_primary.gamma_multiply(0.14),
                if selected == Some(true) {
                    colors.text_primary
                } else {
                    colors.text_secondary
                },
                Color32::TRANSPARENT,
            ],
            Variant::Outline | Variant::Ghost => [
                Color32::TRANSPARENT,
                colors.surface_subtle,
                colors.accent.soft_hover,
                colors.text_primary,
                if self.variant == Variant::Outline {
                    colors.border
                } else {
                    Color32::TRANSPARENT
                },
            ],
        };
        let over = motion::eased(
            ui.ctx(),
            response.id.with("hover"),
            response.hovered(),
            motion::FAST,
        );
        let press = motion::eased(
            ui.ctx(),
            response.id.with("press"),
            response.is_pointer_button_down_on(),
            motion::FAST,
        );
        let fill = mix(mix(base, hover, over), active, press);
        let radius = segment.radius(self.radius.for_size(rect.size()));
        let stroke = if segment == Segment::Single && border != Color32::TRANSPARENT {
            Stroke::new(1., border)
        } else {
            Stroke::NONE
        };
        ui.painter()
            .rect(rect, radius, fill, stroke, StrokeKind::Inside);

        let inset = padding + (width - natural_width) * 0.5;
        let x = if self.icon_only {
            rect.center().x - icon_size * 0.5
        } else {
            rect.left() + inset
        };
        let icon_rect = |x| {
            Rect::from_min_size(
                pos2(x, rect.center().y - icon_size * 0.5),
                vec2(icon_size, icon_size),
            )
        };
        if self.loading {
            egui::Spinner::new()
                .size(icon_size)
                .color(text)
                .paint_at(ui, icon_rect(x));
        } else if let Some(icon) = self.leading {
            let _ = icon.paint(ui, icon_rect(x), text);
        }
        if let Some(galley) = galley {
            ui.painter().galley(
                pos2(x + leading_width, rect.center().y - galley.size().y * 0.5),
                galley,
                text,
            );
        }
        if let Some(icon) = self.trailing {
            let _ = icon.paint(ui, icon_rect(rect.right() - inset - icon_size), text);
        }
        motion::focus_ring(ui, &response, radius);
        response
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        self.render(ui, Segment::Single, None)
    }
}

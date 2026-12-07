use egui::{
    Frame, Id, InnerResponse, Key, Margin, Popup, PopupCloseBehavior, PopupKind, RectAlign,
    Response, ScrollArea, Ui,
};

use crate::{Theme, theme::mix, typography::Type};

use super::{card, kbd, key, key_chip, set_input_surface};

/// Elevated, viewport-aware popup anchored to a widget.
pub struct Popover {
    id: Id,
    width: f32,
    outside: bool,
}

impl Popover {
    /// Create a popup with a stable identity.
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(id),
            width: 240.,
            outside: true,
        }
    }

    /// Set the preferred inner width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Control whether a click outside closes the popup.
    pub fn dismiss_on_click_outside(mut self, dismiss: bool) -> Self {
        self.outside = dismiss;
        self
    }

    /// Toggle on anchor click and render. The caller can also change the open flag.
    pub fn show<R>(
        self,
        anchor: &Response,
        open: &mut bool,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> Option<InnerResponse<R>> {
        if anchor.clicked() {
            *open = !*open;
            anchor.ctx.request_repaint();
        }
        if *open && (!anchor.enabled() || !anchor.interact_rect.is_positive()) {
            *open = false;
            anchor.ctx.request_repaint();
        }
        if !*open {
            return None;
        }
        let ctx = &anchor.ctx;
        let was_open = ctx.read_response(self.id).is_some();
        let width = self.width.min(ctx.content_rect().width() - 24.).max(1.);
        let height = (ctx.content_rect().height() - 24.).max(1.);
        let mut escape = false;
        let output = Popup::from_response(anchor)
            .id(self.id)
            .gap(5.)
            .width(width + 18.)
            .frame(card(ctx, 12, 8))
            .close_behavior(PopupCloseBehavior::IgnoreClicks)
            .show(|ui| {
                set_input_surface(ui);
                ui.set_width(width);
                let result = ScrollArea::vertical()
                    .max_height(height)
                    .show(ui, content)
                    .inner;
                escape = key(ui, Key::Escape);
                result
            })?;
        let on_anchor = ctx
            .pointer_interact_pos()
            .is_some_and(|point| anchor.interact_rect.contains(point));
        if escape || (was_open && self.outside && !on_anchor && output.response.clicked_elsewhere())
        {
            *open = false;
            if escape {
                anchor.request_focus();
            }
            ctx.request_repaint();
        }
        Some(output)
    }
}

/// Delayed, non-interactive help attached to a widget.
pub struct Tooltip<'a> {
    text: &'a str,
    shortcut: Option<&'a str>,
    delay: f64,
    compact: bool,
    disabled: bool,
}

impl<'a> Tooltip<'a> {
    /// Create a tooltip with a 350 millisecond delay.
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            shortcut: None,
            delay: 0.35,
            compact: false,
            disabled: false,
        }
    }

    /// Use the dense inverted treatment: a single line on the text color with a tinted chip.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Also show while the anchor is disabled.
    pub fn show_when_disabled(mut self, show: bool) -> Self {
        self.disabled = show;
        self
    }

    /// Add a trailing keyboard shortcut pill.
    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Set the hover delay in seconds.
    pub fn delay(mut self, seconds: f64) -> Self {
        self.delay = if seconds.is_finite() {
            seconds.max(0.)
        } else {
            0.35
        };
        self
    }

    /// Show when the anchor is hovered long enough. Returns the visible tooltip response.
    pub fn show(self, anchor: &Response) -> Option<Response> {
        let ctx = &anchor.ctx;
        let id = anchor.id.with("spenstar-tooltip");
        let hovered =
            anchor.hovered() || (self.disabled && !anchor.enabled() && anchor.contains_pointer());
        if !hovered || ctx.input(|input| input.pointer.any_down()) {
            ctx.data_mut(|data| data.remove::<f64>(id));
            return None;
        }
        let now = ctx.input(|input| input.time);
        let since = ctx.data_mut(|data| *data.get_temp_mut_or_insert_with(id, || now));
        let remaining = self.delay - (now - since);
        if remaining > 0. {
            ctx.request_repaint_after_secs(remaining as f32);
            return None;
        }
        let theme = Theme::current(ctx);
        let c = theme.colors;
        let frame = if self.compact {
            Frame::new()
                .fill(c.text_primary)
                .corner_radius(7)
                .shadow(theme.shadow())
                .inner_margin(Margin::symmetric(8, 4))
        } else {
            card(ctx, 8, 6)
        };
        Popup::from_response(anchor)
            .id(id)
            .kind(PopupKind::Tooltip)
            .interactable(false)
            .align(RectAlign::TOP)
            .gap(5.)
            .accessible_name(self.text)
            .frame(frame)
            .show(|ui| {
                ui.set_max_width((ctx.content_rect().width() - 16.).clamp(1., 300.));
                if self.compact {
                    // Let the label and chip keep their own line heights.
                    ui.spacing_mut().interact_size.y = 0.;
                }
                ui.horizontal_wrapped(|ui| {
                    if self.compact {
                        ui.spacing_mut().item_spacing.x = 8.;
                        ui.label(Type::Group.text(self.text).color(c.background));
                        if let Some(shortcut) = self.shortcut {
                            let fill = mix(c.text_primary, c.background, 0.2);
                            key_chip(ui, shortcut, 10.5, 5, (fill, c.background));
                        }
                    } else {
                        ui.label(Type::Description.text(self.text).color(c.text_primary));
                        if let Some(shortcut) = self.shortcut {
                            kbd(ui, shortcut);
                        }
                    }
                });
            })
            .map(|output| output.response)
    }
}

/// Attach a compact themed tooltip with an optional keyboard shortcut chip.
///
/// The hint also appears while the widget is disabled. A blank shortcut omits the chip.
pub fn tooltip_with_kbd(response: Response, label: &str, shortcut: Option<&str>) -> Response {
    let mut tooltip = Tooltip::new(label).compact(true).show_when_disabled(true);
    tooltip.shortcut = shortcut.map(str::trim).filter(|text| !text.is_empty());
    tooltip.show(&response);
    response
}

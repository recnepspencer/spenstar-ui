//! Floating dialogs, drawers, menus, popovers, and tooltips.
mod anchored;
mod dialog;
mod drawer;
mod menu;
mod menu_item;
mod menu_row;
mod panel;

pub use anchored::{Popover, Tooltip, tooltip_with_kbd};
pub use dialog::{AlertDialog, AlertDialogResponse};
pub use drawer::{Drawer, DrawerSide};
pub use menu::{ContextMenu, DropdownMenu, MenuItem};
pub use panel::{Modal, PanelResponse};

use egui::{Color32, Context, Frame, Key, Margin, Modifiers, Stroke, Ui};

use crate::{Theme, input::ShortcutGuard, typography::Type};

fn card(ctx: &Context, radius: u8, inset: i8) -> Frame {
    let theme = Theme::current(ctx);
    Frame::new()
        .fill(theme.colors.overlay)
        .stroke(Stroke::new(1., theme.colors.overlay_border))
        .corner_radius(radius)
        .shadow(theme.shadow())
        .inner_margin(Margin::same(inset))
}

fn set_input_surface(ui: &mut Ui) {
    ui.visuals_mut().extreme_bg_color = Theme::current(ui.ctx()).colors.surface_secondary;
}

fn key(ui: &Ui, key: Key) -> bool {
    ShortcutGuard::for_overlay(ui).owns_layer()
        && ui
            .ctx()
            .input_mut(|input| input.consume_key(Modifiers::NONE, key))
}

fn kbd(ui: &mut Ui, text: &str) {
    let c = Theme::current(ui.ctx()).colors;
    key_chip(ui, text, 11., 4, (c.surface_secondary, c.text_primary));
}

fn key_chip(ui: &mut Ui, text: &str, size: f32, radius: u8, (fill, ink): (Color32, Color32)) {
    let mut font = Type::Kbd.font();
    font.size = size;
    Frame::new()
        .fill(fill)
        .corner_radius(radius)
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).font(font).color(ink));
        });
}

use eframe::egui::{Color32, Sense, Ui, vec2};
use spenstar_ui::{
    Theme,
    controls::Tone,
    display::{Badge, BadgeVariant},
    layout::{Card, CardVariant, ResponsiveGrid},
    typography::Type,
};

const TONES: [&str; 7] = [
    "Neutral", "Accent", "Success", "Warning", "Danger", "Teal", "Violet",
];

pub(crate) fn show(ui: &mut Ui) {
    let c = Theme::current(ui.ctx()).colors;
    Card::new(CardVariant::Bordered).show(ui, |card| {
        card.header(
            "Semantic colors",
            Some("Canvas, text, and borders for the active appearance."),
        );
        card.body(|ui| {
            let tokens = [
                ("Chrome", c.chrome),
                ("Background", c.background),
                ("Surface", c.surface),
                ("Elevated", c.surface_elevated),
                ("Secondary", c.surface_secondary),
                ("Tertiary", c.surface_tertiary),
                ("Subtle", c.surface_subtle),
                ("Overlay", c.overlay),
                ("Border", c.border),
                ("Border strong", c.border_strong),
                ("Border subtle", c.border_subtle),
                ("Divider", c.divider),
                ("Separator", c.separator),
                ("Text primary", c.text_primary),
                ("Text secondary", c.text_secondary),
                ("Text muted", c.text_muted),
                ("Muted strong", c.text_muted_strong),
            ];
            ResponsiveGrid::new(126.).show(ui, tokens.len(), |ui, index| {
                let (name, color) = tokens[index];
                swatch(ui, name, color);
            });
        });
    });
    Card::new(CardVariant::Bordered).show(ui, |card| {
        card.header("Typography", None);
        card.body(|ui| {
            let samples = [
                ("Page title · 20 / Semibold", Type::H1, "Dispatch overview"),
                ("Section title · 16 / Medium", Type::H2, "Shipment volume"),
                ("Figure · 26 / Semibold", Type::Metric, "98.2%"),
                ("Label · 14 / Medium", Type::Label, "Dispatch coordinator"),
                ("Body · 14 / Regular", Type::Body, "Assigned to dispatch"),
                (
                    "Caption · 12 / Regular",
                    Type::Caption,
                    "Last updated 4 min ago",
                ),
                ("Mono · 13 / Regular", Type::Mono, "SHP-0482"),
                ("Shortcut · 11 / Medium", Type::Kbd, "Ctrl + K"),
            ];
            ResponsiveGrid::new(180.)
                .max_columns(4)
                .show(ui, samples.len(), |ui, index| {
                    let (label, role, sample) = samples[index];
                    ui.label(Type::Caption.text(label).color(c.text_muted));
                    ui.label(role.text(sample));
                });
        });
    });
    Card::new(CardVariant::Bordered).show(ui, |card| {
        card.header(
            "Dense typography",
            Some("Compact roles with fixed line heights for desktop rails, toolbars, and panels."),
        );
        card.body(|ui| {
            let samples = [
                ("Rail title · 15 / Semibold", "Workspace"),
                ("Body dense · 13 / Medium", "Quarterly report"),
                ("Body dense strong · 13 / Semibold", "Current selection"),
                ("Group · 12 / Medium", "Recent files"),
                ("Mono dense · 12 / Medium", "128.50 × 64.00"),
                ("Badge dense · 11 / Bold", "IN REVIEW"),
                ("Ribbon · 10.5 / Medium", "Duplicate"),
                ("Caption dense · 10 / Semibold", "VIEW OPTIONS"),
            ];
            ResponsiveGrid::new(180.)
                .max_columns(4)
                .show(ui, samples.len(), |ui, index| {
                    let (label, sample) = samples[index];
                    ui.label(Type::Caption.text(label).color(c.text_muted));
                    ui.label(Type::DENSE[index].text(sample));
                });
        });
    });
    Card::new(CardVariant::Bordered).show(ui, |card| {
        card.header(
            "Tones & navigation inks",
            Some("Seven semantic tones, and high-contrast inks for text and icons in dense rows."),
        );
        card.body(|ui| {
            ui.horizontal_wrapped(|ui| {
                for (tone, name) in Tone::ALL.into_iter().zip(TONES) {
                    for variant in [BadgeVariant::Soft, BadgeVariant::Solid] {
                        Badge {
                            tone,
                            variant,
                            ..Badge::new(name)
                        }
                        .show(ui);
                    }
                }
            });
            ui.add_space(12.);
            let inks = [
                ("Nav accent", c.nav_accent),
                ("Nav success", c.nav_success),
                ("Nav warning", c.nav_warning),
                ("Nav danger", c.nav_danger),
                ("Nav teal", c.nav_teal),
                ("Nav violet", c.nav_violet),
            ];
            ResponsiveGrid::new(126.).show(ui, inks.len(), |ui, index| {
                let (name, color) = inks[index];
                swatch(ui, name, color);
            });
        });
    });
    Card::new(CardVariant::Bordered).show(ui, |card| {
        card.header(
            "Action palettes",
            Some("Each family resolves its interaction states from a single color."),
        );
        card.body(|ui| {
            for (name, palette) in [
                ("Default", c.default),
                ("Accent", c.accent),
                ("Success", c.success),
                ("Warning", c.warning),
                ("Danger", c.danger),
                ("Teal", c.teal),
                ("Violet", c.violet),
            ] {
                ui.label(Type::H4.text(name));
                let states = [
                    ("Base", palette.base),
                    ("Foreground", palette.foreground),
                    ("Hover", palette.hover),
                    ("Active", palette.active),
                    ("Soft", palette.soft),
                    ("Soft hover", palette.soft_hover),
                    ("Ring", palette.ring),
                ];
                ResponsiveGrid::new(88.).max_columns(7).gap(8.).show(
                    ui,
                    states.len(),
                    |ui, index| {
                        let (name, color) = states[index];
                        swatch(ui, name, color);
                    },
                );
                ui.add_space(12.);
            }
        });
    });
}

fn swatch(ui: &mut Ui, name: &str, color: Color32) {
    let c = Theme::current(ui.ctx()).colors;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.), Sense::hover());
    ui.painter().rect_filled(rect, 4., c.surface_subtle);
    ui.painter().rect(
        rect,
        4.,
        color,
        eframe::egui::Stroke::new(1., c.border_subtle),
        eframe::egui::StrokeKind::Inside,
    );
    ui.label(Type::Small.text(name));
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let hex = if a == 255 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
    };
    ui.label(Type::Caption.text(hex).color(c.text_secondary));
}

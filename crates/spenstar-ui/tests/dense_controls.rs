//! Dense desktop sizing, type roles, supplementary tones, and shortcut tooltips.
#[path = "wave2/support.rs"]
mod support;

use spenstar_ui::{
    Theme,
    button::{Button, Size, Variant},
    controls::{Switch, Tone},
    display::{Badge, BadgeVariant, Chip},
    egui::{
        self, Color32, CornerRadius, Event, FontFamily, FullOutput, Rect, Ui, epaint::Shape, vec2,
    },
    feedback::{Alert, ProgressBar, Spinner, tooltip_with_kbd},
    form::TextField,
    icon::Icon,
    tags::{Tag, TagGroup},
    theme::{Accent, Mode, Palette, Radius},
    typography::Type,
};
use support::Harness;

#[derive(Default)]
struct Painted {
    rects: Vec<(Rect, Color32, CornerRadius)>,
    circles: Vec<Color32>,
    texts: Vec<(String, Color32)>,
}

impl Painted {
    fn of(frame: &FullOutput) -> Self {
        fn visit(shape: &Shape, out: &mut Painted) {
            match shape {
                Shape::Rect(rect) => out.rects.push((rect.rect, rect.fill, rect.corner_radius)),
                Shape::Circle(circle) => out.circles.push(circle.fill),
                Shape::Text(text) => {
                    let color = text.override_text_color.or_else(|| {
                        let section = text.galley.job.sections.first()?;
                        Some(section.format.color)
                    });
                    out.texts
                        .push((text.galley.text().to_owned(), color.unwrap_or_default()));
                }
                Shape::Vec(shapes) => shapes.iter().for_each(|shape| visit(shape, out)),
                _ => {}
            }
        }
        let mut painted = Self::default();
        for clipped in &frame.shapes {
            visit(&clipped.shape, &mut painted);
        }
        painted
    }

    fn radius_at(&self, target: Rect) -> Option<CornerRadius> {
        self.rects
            .iter()
            .find_map(|(rect, _, radius)| (*rect == target).then_some(*radius))
    }

    fn ink(&self, label: &str) -> Vec<Color32> {
        let matching = self.texts.iter().filter(|(text, _)| text == label);
        matching.map(|(_, color)| *color).collect()
    }

    fn has_fill(&self, fill: Color32) -> bool {
        self.rects.iter().any(|(_, color, _)| *color == fill)
    }
}

fn contrast(a: Color32, b: Color32) -> f64 {
    fn luminance(color: Color32) -> f64 {
        let [r, g, b, _] = color.to_srgba_unmultiplied().map(|channel| {
            let value = f64::from(channel) / 255.;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn xs_buttons_are_28_points_tall_with_dense_radii() {
    assert!(Size::Xs < Size::Sm && Size::Sm < Size::Md && Size::Md < Size::Lg);
    assert_eq!(Size::default(), Size::Md);
    for mode in [Mode::Light, Mode::Dark] {
        let mut harness = Harness::new(mode);
        let (frame, (rects, label_width)) = harness.draw(vec![], |ui| {
            let outline = |label: &str| Button::new(label).variant(Variant::Outline);
            let rects = [
                Button::new("Dense").dense().show(ui).rect,
                outline("Rail")
                    .size(Size::Xs)
                    .radius(Radius::Md)
                    .show(ui)
                    .rect,
                outline("Custom")
                    .size(Size::Xs)
                    .radius(Radius::Custom(6))
                    .show(ui)
                    .rect,
                outline("Pill").size(Size::Xs).show(ui).rect,
                outline("Close").dense().icon_only(Icon::X).show(ui).rect,
                outline("Small").size(Size::Sm).show(ui).rect,
            ];
            let label = ui.painter().layout_no_wrap(
                "Dense".to_owned(),
                Type::BodyDense.font(),
                Color32::PLACEHOLDER,
            );
            (rects, label.size().x)
        });
        let painted = Painted::of(&frame);
        for (rect, radius) in rects.iter().zip([9, 8, 6, 14, 9]) {
            assert_eq!(rect.height(), 28., "{mode:?}");
            assert_eq!(
                painted.radius_at(*rect),
                Some(CornerRadius::same(radius)),
                "{mode:?} {rect:?}"
            );
        }
        assert_eq!(rects[0].width(), label_width + 22.);
        assert_eq!(rects[4].size(), vec2(28., 28.));
        assert_eq!(rects[5].height(), 32.);
    }
}

#[test]
fn xs_fields_and_switches_follow_the_dense_scale() {
    for mode in [Mode::Light, Mode::Dark] {
        let mut harness = Harness::new(mode);
        let c = Theme::new(mode, Accent::Blue).colors;
        let (frame, _) = harness.draw(vec![], |ui| {
            ui.set_width(240.);
            TextField {
                size: Size::Xs,
                ..TextField::new("Filter")
            }
            .show(ui, &mut String::new());
            Switch {
                size: Size::Xs,
                ..Switch::new("Snap")
            }
            .show(ui, &mut true);
            ProgressBar::new(0.5).size(Size::Xs).show(ui);
            Spinner::new(Size::Xs).show(ui).rect
        });
        let painted = Painted::of(&frame);
        let field = painted.rects.iter().find(|(rect, fill, radius)| {
            rect.height() == 28. && *fill == c.surface_secondary && *radius == CornerRadius::same(9)
        });
        assert!(field.is_some_and(|(rect, ..)| rect.width() == 240.));
        assert!(
            painted
                .rects
                .iter()
                .any(|(rect, fill, _)| rect.size() == vec2(28., 16.) && *fill == c.accent.base),
            "{mode:?}"
        );
        assert!(
            painted
                .rects
                .iter()
                .any(|(rect, fill, _)| rect.height() == 3. && *fill == c.accent.base),
            "{mode:?}"
        );
    }
}

#[test]
fn dense_type_roles_resolve_sizes_weights_and_rhythm() {
    let roles = [
        (Type::RailTitle, 15., "inter-semibold", 22., -0.165),
        (Type::BodyDense, 13., "inter-medium", 18., 0.),
        (Type::BodyDenseStrong, 13., "inter-semibold", 18., 0.),
        (Type::Group, 12., "inter-medium", 16., 0.),
        (Type::MonoDense, 12., "mono-medium", 16., 0.),
        (Type::BadgeDense, 11., "inter-bold", 18., 0.44),
        (Type::Ribbon, 10.5, "inter-medium", 12., 0.),
        (Type::CaptionDense, 10., "inter-semibold", 12., 0.6),
    ];
    assert_eq!(Type::DENSE, roles.map(|(role, ..)| role));
    let mut harness = Harness::new(Mode::Light);
    harness.draw(vec![], |ui| {
        for (role, size, family, line, tracking) in roles {
            let font = role.font();
            assert_eq!(font.size, size, "{role:?}");
            assert_eq!(font.family, FontFamily::Name(family.into()), "{role:?}");
            assert_eq!(role.line_height(), Some(line), "{role:?}");
            assert_eq!(role.tracking(), tracking, "{role:?}");
            ui.fonts_mut(|fonts| {
                assert!(fonts.definitions().font_data.contains_key(family));
            });
            let spaced = ui.label(role.text("DENSE 0123")).rect;
            assert_eq!(spaced.height(), line, "{role:?}");
            let plain = ui.label(egui::RichText::new("DENSE 0123").font(font)).rect;
            let widened = spaced.width() - plain.width();
            assert!(
                (widened - tracking * 9.).abs() < 0.5,
                "{role:?} tracking widened the row by {widened}"
            );
        }
        for role in [Type::Body, Type::Label, Type::Badge, Type::Mono, Type::Kbd] {
            assert_eq!(role.line_height(), None);
            assert_eq!(role.tracking(), 0.);
            assert!(!Type::DENSE.contains(&role));
        }
    });
}

#[test]
fn teal_and_violet_tones_render_across_components() {
    assert_eq!(Tone::ALL.len(), 7);
    assert_eq!(Tone::ALL[5..], [Tone::Teal, Tone::Violet]);
    assert_eq!(Tone::default(), Tone::Accent);
    for mode in [Mode::Light, Mode::Dark] {
        let theme = Theme::new(mode, Accent::Blue);
        let c = theme.colors;
        let families: [(Tone, Palette); 2] = [(Tone::Teal, c.teal), (Tone::Violet, c.violet)];
        for (tone, palette) in families {
            let badge = |variant| Badge {
                tone,
                variant,
                ..Badge::new("Tone badge")
            };
            for (variant, fill) in [
                (BadgeVariant::Solid, palette.base),
                (BadgeVariant::Soft, palette.soft),
                (BadgeVariant::Outline, c.surface),
                (BadgeVariant::Dot, c.surface),
            ] {
                let (resolved, ink) = badge(variant).colors(theme, false);
                assert_eq!(resolved, fill, "{mode:?} {tone:?} {variant:?}");
                let ratio = contrast(ink, resolved);
                assert!(ratio >= 4.5, "{mode:?} {tone:?} {variant:?}: {ratio:.2}:1");
            }
            let mut harness = Harness::new(mode);
            let (frame, _) = harness.draw(vec![], |ui| {
                ui.set_width(420.);
                badge(BadgeVariant::Soft).show(ui);
                let mut chip = Chip::new("Tone chip");
                chip.badge.tone = tone;
                chip.badge.variant = BadgeVariant::Solid;
                chip.show(ui);
                TagGroup::default().show(
                    ui,
                    &[Tag {
                        tone,
                        ..Tag::new("Tone tag")
                    }],
                );
                Alert::new("Tone alert")
                    .description("Details")
                    .tone(tone)
                    .show(ui);
                Switch {
                    tone,
                    ..Switch::new("Tone switch")
                }
                .show(ui, &mut true);
                ProgressBar::new(0.5).tone(tone).show(ui);
                Spinner::new(Size::Sm).tone(tone).show(ui);
            });
            let painted = Painted::of(&frame);
            let (soft, soft_ink) = badge(BadgeVariant::Soft).colors(theme, false);
            assert_eq!(painted.ink("Tone badge"), [soft_ink], "{mode:?} {tone:?}");
            assert_eq!(painted.ink("Tone tag"), [soft_ink], "{mode:?} {tone:?}");
            assert_eq!(painted.ink("Tone chip"), [palette.foreground]);
            assert_eq!(painted.ink("Tone alert"), [c.text_primary]);
            for fill in [soft, palette.base] {
                assert!(painted.has_fill(fill), "{mode:?} {tone:?} missing {fill:?}");
            }
            assert_eq!(
                painted.circles.first(),
                Some(&palette.foreground),
                "{mode:?} {tone:?}"
            );
        }
    }
}

fn hover<T>(harness: &mut Harness, at: egui::Pos2, mut draw: impl FnMut(&mut Ui) -> T) -> Painted {
    harness
        .ctx
        .all_styles_mut(|style| style.animation_time = 0.);
    harness.draw(vec![Event::PointerMoved(at)], &mut draw);
    for _ in 0..30 {
        harness.draw(vec![], &mut draw);
    }
    Painted::of(&harness.draw(vec![], &mut draw).0)
}

#[test]
fn tooltip_with_kbd_paints_a_compact_inverted_hint_and_chip() {
    for mode in [Mode::Light, Mode::Dark] {
        let c = Theme::new(mode, Accent::Blue).colors;
        for (shortcut, chip) in [(Some("⌘S"), true), (Some("  "), false), (None, false)] {
            let mut harness = Harness::new(mode);
            let mut draw = |ui: &mut Ui| {
                let anchor = ui.add_enabled(shortcut.is_some(), egui::Button::new("Anchor"));
                tooltip_with_kbd(anchor, "Save changes", shortcut).rect
            };
            let (frame, anchor) = harness.draw(vec![], &mut draw);
            assert!(Painted::of(&frame).ink("Save changes").is_empty());
            let painted = hover(&mut harness, anchor.center(), &mut draw);
            assert_eq!(painted.ink("Save changes"), [c.background], "{mode:?}");
            let bubble = painted.rects.iter().find(|(_, fill, radius)| {
                *fill == c.text_primary && *radius == CornerRadius::same(7)
            });
            let Some((bubble, ..)) = bubble else {
                panic!("{mode:?} {shortcut:?}: missing tooltip surface");
            };
            assert_eq!(bubble.height(), 24., "{mode:?} {bubble:?}");
            assert!(!bubble.intersects(anchor), "{mode:?}");
            let chips: Vec<_> = painted
                .rects
                .iter()
                .filter(|(rect, _, radius)| {
                    *radius == CornerRadius::same(5) && bubble.contains_rect(*rect)
                })
                .collect();
            assert_eq!(chips.len(), usize::from(chip), "{mode:?} {shortcut:?}");
            assert_eq!(
                painted.ink("⌘S"),
                vec![c.background; usize::from(chip)],
                "{mode:?}"
            );
            for (_, fill, _) in chips {
                assert!(contrast(c.background, *fill) >= 4.5, "{mode:?}");
                assert_ne!(*fill, c.text_primary);
            }
            let away = hover(&mut harness, egui::pos2(500., 400.), &mut draw);
            assert!(away.ink("Save changes").is_empty(), "{mode:?}");
        }
    }
}

#[test]
fn button_shortcuts_replace_the_plain_tooltip_with_one_kbd_hint() {
    for enabled in [true, false] {
        let mut harness = Harness::new(Mode::Dark);
        let c = Theme::new(Mode::Dark, Accent::Blue).colors;
        let mut draw = |ui: &mut Ui| {
            Button::new("Zoom in")
                .icon_only(Icon::ZoomIn)
                .dense()
                .shortcut("⌘+")
                .enabled(enabled)
                .show(ui)
                .rect
        };
        let (_, anchor) = harness.draw(vec![], &mut draw);
        assert_eq!(anchor.size(), vec2(28., 28.));
        let painted = hover(&mut harness, anchor.center(), &mut draw);
        assert_eq!(painted.ink("Zoom in"), [c.background], "enabled: {enabled}");
        assert_eq!(painted.ink("⌘+"), [c.background], "enabled: {enabled}");
    }
    let mut harness = Harness::new(Mode::Dark);
    let mut draw = |ui: &mut Ui| Button::new("Run").shortcut("F5").show(ui).rect;
    let (_, anchor) = harness.draw(vec![], &mut draw);
    let painted = hover(&mut harness, anchor.center(), &mut draw);
    assert_eq!(painted.ink("Run").len(), 2);
    assert_eq!(painted.ink("F5").len(), 1);
}

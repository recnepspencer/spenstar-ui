//! Exact neutral, supplementary, and navigation token values for both appearances.
use spenstar_ui::{
    Theme,
    egui::{Color32, CornerRadius, vec2},
    theme::{Accent, Mode, Palette, Radius},
};

const fn hex(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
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

fn assert_tokens(mode: Mode, actual: &[(&str, Color32)], expected: &[(&str, u32)]) {
    assert_eq!(actual.len(), expected.len());
    for ((name, color), (expected_name, value)) in actual.iter().zip(expected) {
        assert_eq!(name, expected_name);
        assert_eq!(*color, hex(*value), "{mode:?} {name}");
    }
}

fn neutrals(theme: Theme) -> Vec<(&'static str, Color32)> {
    let c = theme.colors;
    vec![
        ("chrome", c.chrome),
        ("background", c.background),
        ("surface", c.surface),
        ("surface_secondary", c.surface_secondary),
        ("surface_tertiary", c.surface_tertiary),
        ("overlay", c.overlay),
        ("border", c.border),
        ("border_strong", c.border_strong),
        ("separator", c.separator),
        ("text_primary", c.text_primary),
        ("text_secondary", c.text_secondary),
        ("text_muted", c.text_muted),
        ("text_muted_strong", c.text_muted_strong),
    ]
}

fn inks(theme: Theme) -> Vec<(&'static str, Color32)> {
    let c = theme.colors;
    vec![
        ("nav_accent", c.nav_accent),
        ("nav_success", c.nav_success),
        ("nav_warning", c.nav_warning),
        ("nav_danger", c.nav_danger),
        ("nav_teal", c.nav_teal),
        ("nav_violet", c.nav_violet),
    ]
}

#[test]
fn light_neutral_and_navigation_tokens_match_pulse() {
    let theme = Theme::new(Mode::Light, Accent::Blue);
    assert_tokens(
        Mode::Light,
        &neutrals(theme),
        &[
            ("chrome", 0xF6F6F7),
            ("background", 0xFFFFFF),
            ("surface", 0xFFFFFF),
            ("surface_secondary", 0xF4F4F5),
            ("surface_tertiary", 0xE4E4E7),
            ("overlay", 0xFFFFFF),
            ("border", 0xE4E4E7),
            ("border_strong", 0xD4D4D8),
            ("separator", 0xECECEE),
            ("text_primary", 0x18181B),
            ("text_secondary", 0x52525B),
            ("text_muted", 0x71717A),
            ("text_muted_strong", 0x52525B),
        ],
    );
    assert_tokens(
        Mode::Light,
        &inks(theme),
        &[
            ("nav_accent", 0x0958B5),
            ("nav_success", 0x076B3F),
            ("nav_warning", 0x884900),
            ("nav_danger", 0xBA2341),
            ("nav_teal", 0x007476),
            ("nav_violet", 0x7937B4),
        ],
    );
    assert_eq!(theme.colors.teal.base, hex(0x007476));
    assert_eq!(theme.colors.violet.base, hex(0x7937B4));
}

#[test]
fn dark_neutral_and_navigation_tokens_match_pulse() {
    let theme = Theme::new(Mode::Dark, Accent::Blue);
    assert_tokens(
        Mode::Dark,
        &neutrals(theme),
        &[
            ("chrome", 0x1A1A1D),
            ("background", 0x0E0E10),
            ("surface", 0x151518),
            ("surface_secondary", 0x1C1C20),
            ("surface_tertiary", 0x27272A),
            ("overlay", 0x18181B),
            ("border", 0x27272A),
            ("border_strong", 0x3F3F46),
            ("separator", 0x1F1F23),
            ("text_primary", 0xFAFAFA),
            ("text_secondary", 0xD4D4D8),
            ("text_muted", 0xA1A1AA),
            ("text_muted_strong", 0xD4D4D8),
        ],
    );
    assert_tokens(
        Mode::Dark,
        &inks(theme),
        &[
            ("nav_accent", 0x80BBFF),
            ("nav_success", 0x54D995),
            ("nav_warning", 0xF0B653),
            ("nav_danger", 0xFF8799),
            ("nav_teal", 0x5BD4CD),
            ("nav_violet", 0xD0A0F8),
        ],
    );
    assert_eq!(theme.colors.teal.base, hex(0x5BD4CD));
    assert_eq!(theme.colors.violet.base, hex(0xD0A0F8));
}

#[test]
fn neutral_and_navigation_tokens_do_not_follow_the_accent() {
    for mode in [Mode::Light, Mode::Dark] {
        let reference = Theme::new(mode, Accent::Blue);
        for accent in Accent::PRESETS
            .into_iter()
            .chain([Accent::Custom(Color32::from_rgb(15, 80, 90))])
        {
            let theme = Theme::new(mode, accent);
            assert_eq!(neutrals(theme), neutrals(reference), "{mode:?} {accent:?}");
            assert_eq!(inks(theme), inks(reference), "{mode:?} {accent:?}");
            assert_eq!(theme.colors.teal.base, reference.colors.teal.base);
            assert_eq!(theme.colors.violet.base, reference.colors.violet.base);
        }
    }
}

#[test]
fn teal_and_violet_families_derive_legible_states() {
    fn check(mode: Mode, name: &str, palette: Palette, ink: Color32, surface: Color32) {
        assert_eq!(palette.base, ink, "{mode:?} {name}");
        assert_eq!(palette.ring, ink, "{mode:?} {name}");
        assert!(contrast(palette.foreground, palette.base) >= 4.5);
        assert!(contrast(palette.ring, surface) >= 4.5);
        assert!(contrast(palette.ring, palette.soft) >= 4.5);
        for state in [
            palette.hover,
            palette.active,
            palette.soft,
            palette.soft_hover,
        ] {
            assert_ne!(state, palette.base, "{mode:?} {name}");
            assert_ne!(state, surface, "{mode:?} {name}");
        }
        assert_ne!(palette.hover, palette.active);
        assert_ne!(palette.soft, palette.soft_hover);
    }

    for mode in [Mode::Light, Mode::Dark] {
        let c = Theme::new(mode, Accent::Blue).colors;
        check(mode, "teal", c.teal, c.nav_teal, c.surface);
        check(mode, "violet", c.violet, c.nav_violet, c.surface);
        assert_ne!(c.teal.base, c.violet.base);
    }
}

#[test]
fn navigation_inks_and_text_keep_aa_contrast_on_every_canvas() {
    for mode in [Mode::Light, Mode::Dark] {
        let theme = Theme::new(mode, Accent::Blue);
        let c = theme.colors;
        let text = [
            ("text_primary", c.text_primary),
            ("text_secondary", c.text_secondary),
            ("text_muted_strong", c.text_muted_strong),
        ];
        for canvas in [c.chrome, c.background, c.surface, c.surface_secondary] {
            for (name, ink) in inks(theme).into_iter().chain(text) {
                let ratio = contrast(ink, canvas);
                assert!(ratio >= 4.5, "{mode:?} {name} on {canvas:?}: {ratio:.2}:1");
            }
        }
        let muted = contrast(c.text_muted, c.surface);
        assert!(muted >= 4.5, "{mode:?} text_muted: {muted:.2}:1");
    }
}

#[test]
fn hairlines_step_from_separator_to_strong_border() {
    for mode in [Mode::Light, Mode::Dark] {
        let c = Theme::new(mode, Accent::Blue).colors;
        let separator = contrast(c.separator, c.surface);
        let border = contrast(c.border, c.surface);
        let strong = contrast(c.border_strong, c.surface);
        assert!(separator > 1., "{mode:?}");
        assert!(separator < border && border < strong, "{mode:?}");
        assert_ne!(c.chrome, c.background, "{mode:?}");
    }
}

#[test]
fn dense_radii_resolve_without_falling_back_to_pills() {
    let control = vec2(96., 28.);
    for (radius, expected) in [
        (Radius::Control, 9),
        (Radius::Md, 8),
        (Radius::Custom(6), 6),
        (Radius::Custom(0), 0),
        (Radius::Custom(40), 14),
        (Radius::Full, 14),
    ] {
        assert_eq!(
            radius.for_size(control),
            CornerRadius::same(expected),
            "{radius:?}"
        );
    }
    assert_eq!(
        Radius::Control.for_size(vec2(12., 12.)),
        CornerRadius::same(6)
    );
    assert_eq!(Radius::Custom(9), Radius::Custom(9));
    assert_ne!(Radius::Control, Radius::Md);
}

//! T3 Code Material 3 Expressive (2026 spec) theme target.
//!
//! Writes `~/.t3/userdata/themes/material-3-expressive.json` with dual dark and
//! light role palettes plus Expressive shape/spring-motion CSS when T3 Code's
//! themes directory exists. T3 Code's directory watcher hot-reloads on change.

use std::fmt::Write;
use std::path::Path;

use material_colors::color::Rgb;
use material_colors::hct::Hct;
use serde_json::{Map, Value, json};

use crate::palette::{Colors, Palette, hexcolor, rgb};

use super::{Result, mix, to_json, write_if_changed};

pub const THEME_ID: &str = "material-3-expressive";
pub const THEME_NAME: &str = "Material 3 Expressive";

const EXPRESSIVE_CSS: &str = include_str!("t3_expressive.css");

const CSS_VARS: [(&str, &str); 23] = [
    ("--success", "green"),
    ("--success-foreground", "greenBright"),
    ("--info", "blue"),
    ("--info-foreground", "blueBright"),
    ("--guest", "tertiary"),
    ("--guest-foreground", "tertiary"),
    ("--chart-1", "primary"),
    ("--chart-2", "tertiary"),
    ("--chart-3", "secondary"),
    ("--chart-4", "green"),
    ("--chart-5", "yellow"),
    ("--chart-6", "cyan"),
    ("--m3-primary", "primary"),
    ("--m3-on-primary", "onPrimary"),
    ("--m3-primary-container", "primaryContainer"),
    ("--m3-on-primary-container", "onPrimaryContainer"),
    ("--m3-secondary-container", "secondaryContainer"),
    ("--m3-on-secondary-container", "onSecondaryContainer"),
    ("--m3-tertiary", "tertiary"),
    ("--m3-surface-container", "surfaceContainer"),
    ("--m3-surface-container-high", "surfaceContainerHigh"),
    ("--m3-outline", "outline"),
    ("--m3-outline-variant", "outlineVariant"),
];

fn roles(c: &Colors, dark: bool) -> Map<String, Value> {
    let entries = [
        ("canvas", c["surface"].clone()),
        ("chrome", c["surfaceContainerLow"].clone()),
        ("toolbar", c["surface"].clone()),
        ("toolbarForeground", c["onSurface"].clone()),
        ("toolbarBorder", c["outlineVariant"].clone()),
        ("toolbarControl", c["surfaceContainerHigh"].clone()),
        ("toolbarControlForeground", c["onSurface"].clone()),
        ("toolbarControlHover", c["surfaceContainerHighest"].clone()),
        ("surface", c["surfaceContainer"].clone()),
        ("surfaceRaised", c["surfaceContainerHigh"].clone()),
        ("surfaceOverlay", c["surfaceContainerHighest"].clone()),
        ("text", c["onSurface"].clone()),
        ("textMuted", c["onSurfaceVariant"].clone()),
        ("border", c["outlineVariant"].clone()),
        ("input", c["outline"].clone()),
        ("focus", c["primary"].clone()),
        ("accent", c["primary"].clone()),
        ("accentForeground", c["onPrimary"].clone()),
        ("secondary", c["secondaryContainer"].clone()),
        ("secondaryForeground", c["onSecondaryContainer"].clone()),
        ("muted", c["surfaceContainerHigh"].clone()),
        ("mutedForeground", c["onSurfaceVariant"].clone()),
        ("placeholder", mix(&c["onSurfaceVariant"], &c["outline"], 0.65)),
        ("secondaryLabel", c["onSurfaceVariant"].clone()),
        ("iconMuted", c["onSurfaceVariant"].clone()),
        ("error", c["error"].clone()),
        ("errorForeground", c[if dark { "onErrorContainer" } else { "error" }].clone()),
        ("errorSurface", mix(&c["error"], &c["surface"], if dark { 0.18 } else { 0.10 })),
        ("warning", c["yellow"].clone()),
        ("warningForeground", c["yellowBright"].clone()),
        ("warningSurface", mix(&c["yellow"], &c["surface"], if dark { 0.16 } else { 0.12 })),
        ("update", c["tertiary"].clone()),
        ("updateForeground", c["tertiary"].clone()),
        ("updateSurface", mix(&c["tertiary"], &c["surface"], if dark { 0.16 } else { 0.12 })),
        ("accentSurface", c["primaryContainer"].clone()),
        ("accentSurfaceForeground", c["onPrimaryContainer"].clone()),
        ("messageSurface", c["primaryContainer"].clone()),
        ("messageForeground", c["onPrimaryContainer"].clone()),
        ("messageAction", c["primary"].clone()),
        ("messageActionForeground", c["onPrimary"].clone()),
        ("messageActionHover", mix(&c["onPrimary"], &c["primary"], 0.08)),
        ("codeBackground", c[if dark { "surfaceContainerLow" } else { "surfaceContainerLowest" }].clone()),
        ("codeForeground", c["onSurface"].clone()),
        ("searchMatchBackground", c["secondaryContainer"].clone()),
        ("searchMatchForeground", c["onSecondaryContainer"].clone()),
        ("searchMatchActiveBackground", c["tertiaryFixed"].clone()),
        ("searchMatchActiveForeground", c["onTertiaryFixed"].clone()),
        ("sidebar", c["surfaceContainerLow"].clone()),
        ("sidebarForeground", c["onSurface"].clone()),
        ("sidebarMutedForeground", c["onSurfaceVariant"].clone()),
        ("sidebarControlSurface", c["surfaceContainerHigh"].clone()),
        ("sidebarRowHover", c["surfaceContainer"].clone()),
        ("sidebarRowActive", c["surfaceContainerHigh"].clone()),
        ("sidebarRowSelected", c["secondaryContainer"].clone()),
        ("sidebarBorder", c["outlineVariant"].clone()),
        ("terminalBackground", c["surface"].clone()),
        ("terminalForeground", c["onSurface"].clone()),
        ("terminalCursor", c["primary"].clone()),
        ("terminalSelection", c["secondaryContainer"].clone()),
        ("terminalScrollbar", c["outlineVariant"].clone()),
        ("terminalScrollbarHover", c["outline"].clone()),
    ];
    entries.into_iter().map(|(k, v)| (k.to_string(), Value::String(v))).collect()
}

/// Shift hue into a luminous neighbor spectrum as brightness rises (Google 2026 "Energizing Colors").
pub(super) fn hue_shift_luminous(hue: f64) -> f64 {
    let h = hue.rem_euclid(360.0);
    if (40.0..185.0).contains(&h) { (h + 28.0).rem_euclid(360.0) } else { (h - 34.0).rem_euclid(360.0) }
}

pub(super) fn hct_from_hex(hex: &str) -> Hct {
    let [r, g, b] = rgb(hex);
    Hct::new(Rgb::new(r, g, b))
}

/// Derive AI-era hue-shifted Energy gradient tokens anchored to the scheme's primary and tertiary hues.
pub(super) fn energy_tokens(c: &Colors, dark: bool) -> [(&'static str, String); 4] {
    let primary = hct_from_hex(&c["primary"]);
    let tertiary = hct_from_hex(&c["tertiary"]);
    let (p_h, p_c) = (primary.get_hue(), primary.get_chroma());
    let (t_h, t_c) = (tertiary.get_hue(), tertiary.get_chroma());
    let shifted_h = hue_shift_luminous(p_h);
    let to_hex = |h, ch, t| hexcolor(Rgb::from(Hct::from(h, ch, t)));

    if dark {
        [
            ("--m3-energy-1", to_hex(p_h, p_c.clamp(48.0, 88.0), 82.0)),
            ("--m3-energy-2", to_hex(shifted_h, (p_c * 1.25).clamp(58.0, 96.0), 89.0)),
            ("--m3-energy-3", to_hex(t_h, t_c.clamp(52.0, 90.0), 84.0)),
            ("--m3-energy-glow", to_hex(shifted_h, (p_c * 1.15).clamp(50.0, 84.0), 74.0)),
        ]
    } else {
        [
            ("--m3-energy-1", to_hex(p_h, p_c.clamp(54.0, 90.0), 50.0)),
            ("--m3-energy-2", to_hex(shifted_h, (p_c * 1.25).clamp(62.0, 96.0), 58.0)),
            ("--m3-energy-3", to_hex(t_h, t_c.clamp(54.0, 90.0), 52.0)),
            ("--m3-energy-glow", to_hex(shifted_h, (p_c * 1.15).clamp(54.0, 86.0), 64.0)),
        ]
    }
}

fn format_vars(out: &mut String, selector: &str, c: &Colors, dark: bool) {
    let _ = writeln!(out, "{selector} {{");
    for (var, role) in CSS_VARS {
        let _ = writeln!(out, "  {var}: {};", c[role]);
    }
    for (var, hex) in energy_tokens(c, dark) {
        let _ = writeln!(out, "  {var}: {hex};");
    }
    out.push_str("}\n\n");
}

fn theme_css(pal: &Palette) -> String {
    let mut css = String::new();
    format_vars(&mut css, ":root:not(.dark)", &pal.light, false);
    // `:root.dark` matches Tailwind's `:root:is(.dark, .dark *)` (0,2,0) specificity in T3 Code.
    format_vars(&mut css, ":root.dark, .dark", &pal.dark, true);
    css.push_str(&EXPRESSIVE_CSS.replace("\r\n", "\n"));
    css
}

pub fn theme_json(pal: &Palette) -> Value {
    json!({
        "version": 1,
        "name": THEME_NAME,
        "appearance": "dark",
        "colors": roles(&pal.dark, true),
        "variants": {
            "light": roles(&pal.light, false),
        },
        "css": theme_css(pal),
    })
}

pub fn write_theme(pal: &Palette, themes_dir: &Path) -> Result<bool> {
    if !themes_dir.is_dir() {
        return Ok(false);
    }
    let path = themes_dir.join(format!("{THEME_ID}.json"));
    write_if_changed(&path, &(to_json(&theme_json(pal), 2) + "\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::from_source;

    fn is_hex6(s: &str) -> bool {
        s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
    }

    #[test]
    fn hue_shift_luminous_rotates_toward_neighboring_spectrums() {
        assert!((hue_shift_luminous(20.0) - 346.0).abs() < 1e-6);
        assert!((hue_shift_luminous(55.0) - 83.0).abs() < 1e-6);
        assert!((hue_shift_luminous(142.0) - 170.0).abs() < 1e-6);
        assert!((hue_shift_luminous(255.0) - 221.0).abs() < 1e-6);
    }

    #[test]
    fn energy_tokens_are_valid_hue_shifted_and_brighter_at_peak() {
        for source in [0x328D82, 0xCB2017, 0x2D76A5, 0xAE5F42, 0x4285F4, 0x808080] {
            let pal = from_source(Rgb::from_u32(source));
            for dark in [true, false] {
                let tokens = energy_tokens(pal.mode(dark), dark);
                for (name, hex) in &tokens {
                    assert!(is_hex6(hex), "{source:06X} dark={dark} {name}={hex}");
                }
                let e1 = hct_from_hex(&tokens[0].1);
                let e2 = hct_from_hex(&tokens[1].1);
                let hue_diff = (e1.get_hue() - e2.get_hue()).abs();
                let circular_diff = hue_diff.min(360.0 - hue_diff);
                assert!(
                    circular_diff > 10.0,
                    "{source:06X} dark={dark} expected distinct hue shift, got {:.2}",
                    circular_diff
                );
                assert!(
                    e2.get_tone() > e1.get_tone(),
                    "{source:06X} dark={dark} expected energy-2 tone ({:.2}) > energy-1 tone ({:.2})",
                    e2.get_tone(),
                    e1.get_tone()
                );
            }
        }
    }
}

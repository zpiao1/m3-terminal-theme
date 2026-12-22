//! Antigravity Desktop Material 3 Expressive UI theme plugin target.
//!
//! Writes `~/.gemini/config/plugins/m3-theme/` with paired dark and light
//! theme presets, subtle ambient SVG wallpapers for Home and Chat, and a
//! matching scalloped cookie logo when Antigravity's plugins directory exists.

use std::path::Path;

use material_colors::color::Rgb;
use material_colors::hct::Hct;
use serde_json::{Value, json};

use crate::palette::{Colors, Palette, hexcolor};

use super::t3_code::{energy_tokens, hct_from_hex, hue_shift_luminous};
use super::{Result, mix, to_json, write_if_changed};

pub const PLUGIN_DIR: &str = "m3-theme";
pub const THEME_LABEL: &str = "Material 3 Expressive";
pub const DARK_ID: &str = "material-3-expressive-dark";
pub const LIGHT_ID: &str = "material-3-expressive-light";

const COOKIE_PATH: &str = "M128.0,6.0 L132.2,6.5 L136.4,7.8 L140.4,9.9 L144.2,12.6 L147.8,15.7 L151.2,18.8 L154.5,21.8 L157.7,24.5 L160.9,26.7 L164.3,28.3 L167.9,29.2 L171.8,29.7 L176.0,29.7 L180.4,29.4 L185.0,29.2 L189.7,29.2 L194.4,29.6 L198.8,30.5 L202.9,32.2 L206.4,34.5 L209.4,37.6 L211.7,41.3 L213.4,45.5 L214.6,50.0 L215.4,54.7 L216.0,59.3 L216.5,63.7 L217.2,67.8 L218.3,71.5 L219.9,74.9 L222.1,78.0 L224.8,80.8 L227.9,83.5 L231.5,86.2 L235.2,89.0 L238.8,92.0 L242.1,95.3 L244.9,98.9 L247.0,102.7 L248.1,106.8 L248.4,111.1 L247.8,115.4 L246.4,119.7 L244.4,123.9 L242.1,128.0 L239.6,131.9 L237.1,135.6 L235.1,139.3 L233.5,142.8 L232.5,146.4 L232.2,150.1 L232.5,154.0 L233.2,158.2 L234.2,162.5 L235.2,167.0 L236.0,171.6 L236.5,176.3 L236.3,180.8 L235.4,185.1 L233.7,189.0 L231.1,192.4 L227.9,195.4 L224.1,197.8 L219.8,199.7 L215.4,201.3 L210.9,202.7 L206.7,204.0 L202.8,205.4 L199.3,207.2 L196.2,209.3 L193.6,211.9 L191.3,215.1 L189.2,218.7 L187.1,222.7 L185.0,226.8 L182.7,230.9 L180.0,234.7 L177.0,238.1 L173.6,240.8 L169.7,242.6 L165.6,243.7 L161.2,243.8 L156.7,243.2 L152.2,242.0 L147.8,240.3 L143.5,238.5 L139.4,236.8 L135.5,235.4 L131.7,234.5 L128.0,234.1 L124.3,234.5 L120.5,235.4 L116.6,236.8 L112.5,238.5 L108.2,240.3 L103.8,242.0 L99.3,243.2 L94.8,243.8 L90.4,243.7 L86.3,242.6 L82.4,240.8 L79.0,238.1 L76.0,234.7 L73.3,230.9 L71.0,226.8 L68.9,222.7 L66.8,218.7 L64.7,215.1 L62.4,211.9 L59.8,209.3 L56.7,207.2 L53.2,205.4 L49.3,204.0 L45.1,202.7 L40.6,201.3 L36.2,199.7 L31.9,197.8 L28.1,195.4 L24.9,192.4 L22.3,189.0 L20.6,185.1 L19.7,180.8 L19.5,176.3 L20.0,171.6 L20.8,167.0 L21.8,162.5 L22.8,158.2 L23.5,154.0 L23.8,150.1 L23.5,146.4 L22.5,142.8 L20.9,139.3 L18.9,135.6 L16.4,131.9 L13.9,128.0 L11.6,123.9 L9.6,119.7 L8.2,115.4 L7.6,111.1 L7.9,106.8 L9.0,102.7 L11.1,98.9 L13.9,95.3 L17.2,92.0 L20.8,89.0 L24.5,86.2 L28.1,83.5 L31.2,80.8 L33.9,78.0 L36.1,74.9 L37.7,71.5 L38.8,67.8 L39.5,63.7 L40.0,59.3 L40.6,54.7 L41.4,50.0 L42.6,45.5 L44.3,41.3 L46.6,37.6 L49.6,34.5 L53.1,32.2 L57.2,30.5 L61.6,29.6 L66.3,29.2 L71.0,29.2 L75.6,29.4 L80.0,29.7 L84.2,29.7 L88.1,29.2 L91.7,28.3 L95.1,26.7 L98.3,24.5 L101.5,21.8 L104.8,18.8 L108.2,15.7 L111.8,12.6 L115.6,9.9 L119.6,7.8 L123.8,6.5 Z";

/// Antigravity snapshots the 5 core seeds into synced custom theme settings on
/// Apply and treats later changes in the plugin JSON as manual overrides (the
/// `↶` reset arrow). Pinning core seeds to hue-neutral constants keeps every
/// live accent reload cohesive while extra seeds, syntax, and wallpapers update
/// automatically from disk.
const DARK_CORE_SEEDS: [&str; 5] = ["#121214", "#EAEAEF", "#E4E4EA", "#121214", "#D4D4DC"];
const LIGHT_CORE_SEEDS: [&str; 5] = ["#FAFAFB", "#18181B", "#222226", "#FAFAFB", "#34343B"];
const DARK_SURFACE_ANCHORS: [&str; 3] = ["#161619", "#1B1B1F", "#222227"];
const LIGHT_SURFACE_ANCHORS: [&str; 3] = ["#F3F3F6", "#ECECF0", "#E3E3E9"];
const SURFACE_BLEND: f64 = 0.45;

fn core_seeds(dark: bool) -> [&'static str; 5] {
    if dark { DARK_CORE_SEEDS } else { LIGHT_CORE_SEEDS }
}

fn blended_surfaces(c: &Colors, dark: bool) -> (String, String, String) {
    let [sb_a, card_a, cards_a] = if dark { DARK_SURFACE_ANCHORS } else { LIGHT_SURFACE_ANCHORS };
    (
        mix(&c["surfaceContainerLow"], sb_a, SURFACE_BLEND),
        mix(&c["surfaceContainer"], card_a, SURFACE_BLEND),
        mix(&c["surfaceContainerHigh"], cards_a, SURFACE_BLEND),
    )
}

fn with_alpha(hex: &str, alpha: u8) -> String {
    format!("{hex}{alpha:02X}")
}

pub fn plugin_manifest() -> Value {
    json!({
        "name": PLUGIN_DIR,
        "displayName": THEME_LABEL,
        "description": "Dynamic Material 3 Expressive UI theme synced from the Windows accent color by m3sync.",
        "version": "1.0.0",
        "logo": "assets/logo.svg",
    })
}

pub fn theme_json(pal: &Palette, dark: bool) -> Value {
    let c = pal.mode(dark);
    let [_, _, _, (_, ref glow)] = energy_tokens(c, dark);
    let (id, mode, home_src, chat_src) = if dark {
        (DARK_ID, "dark", "assets/home-dark.svg", "assets/chat-dark.svg")
    } else {
        (LIGHT_ID, "light", "assets/home-light.svg", "assets/chat-light.svg")
    };
    let home_glow = if dark { with_alpha(glow, 0x38) } else { with_alpha(&c["primary"], 0x26) };
    let card_border_alpha = if dark { 0xBF } else { 0xB8 };
    let [bg, fg, pri, on_pri, code_fg] = core_seeds(dark);
    let (sidebar, card, card_strong) = blended_surfaces(c, dark);

    json!({
        "id": id,
        "label": THEME_LABEL,
        "mode": mode,
        "seeds": {
            // Core seeds (opaque #RRGGBB only, kept constant across accents).
            "background": bg,
            "foreground": fg,
            "primary": pri,
            "primaryForeground": on_pri,
            "codeForeground": code_fg,
            // Extra seeds (#RRGGBB or #RRGGBBAA, live-reloaded by Antigravity).
            "sidebar": sidebar,
            "card": card,
            "homeGlow": home_glow,
            "border": with_alpha(&c["outlineVariant"], 0x99),
            "cardBorder": with_alpha(&c["outlineVariant"], card_border_alpha),
            "link": c["primary"],
            "success": c["green"],
            "warning": c["yellow"],
            "error": c["error"],
            "sidebarStrong": card,
            "cardStrong": card_strong,
            "borderStrong": with_alpha(&c["outline"], 0xCC),
            "cardBorderStrong": with_alpha(&c["outline"], 0xE6),
        },
        "syntax": {
            "comment": c["outline"],
            "punctuation": c["onSurfaceVariant"],
            "property": c["blue"],
            "deleted": c["error"],
            "inserted": c["green"],
            "tag": c["red"],
            "constant": c["yellow"],
            "number": c["yellow"],
            "string": c["green"],
            "attrName": c["tertiary"],
            "builtin": c["cyan"],
            "operator": c["onSurfaceVariant"],
            "variable": c["secondary"],
            "attrValue": c["green"],
            "keyword": c["magenta"],
            "function": c["primary"],
            "className": c["cyan"],
            "regex": c["redBright"],
        },
        "wallpapers": {
            "home": {
                "src": home_src,
                "rendering": "auto",
                "opacity": 1,
            },
            "chat": {
                "src": chat_src,
                "rendering": "auto",
                "opacity": 1,
            },
        },
    })
}

pub fn home_wallpaper_svg(pal: &Palette, dark: bool) -> String {
    let c = pal.mode(dark);
    let surface = core_seeds(dark)[0];
    let [(_, ref e1), (_, ref e2), (_, ref e3), _] = energy_tokens(c, dark);

    if dark {
        let primary_container = &c["primaryContainer"];
        let primary = &c["primary"];
        format!(
            concat!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1600 1000\" preserveAspectRatio=\"xMidYMid slice\">\n",
                "  <defs>\n",
                "    <radialGradient id=\"canopy\" cx=\"50%\" cy=\"8%\" r=\"62%\" fx=\"50%\" fy=\"4%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{e2}\" stop-opacity=\"0.34\"/>\n",
                "      <stop offset=\"38%\" stop-color=\"{e1}\" stop-opacity=\"0.18\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <radialGradient id=\"bloom-left\" cx=\"18%\" cy=\"24%\" r=\"48%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{primary_container}\" stop-opacity=\"0.36\"/>\n",
                "      <stop offset=\"45%\" stop-color=\"{primary}\" stop-opacity=\"0.14\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <radialGradient id=\"bloom-right\" cx=\"82%\" cy=\"22%\" r=\"46%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{e3}\" stop-opacity=\"0.24\"/>\n",
                "      <stop offset=\"52%\" stop-color=\"{e3}\" stop-opacity=\"0.08\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <linearGradient id=\"ribbon\" x1=\"0%\" y1=\"0%\" x2=\"100%\" y2=\"0%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{e1}\" stop-opacity=\"0\"/>\n",
                "      <stop offset=\"25%\" stop-color=\"{e1}\" stop-opacity=\"1\"/>\n",
                "      <stop offset=\"50%\" stop-color=\"{e2}\" stop-opacity=\"1\"/>\n",
                "      <stop offset=\"75%\" stop-color=\"{e3}\" stop-opacity=\"1\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{e3}\" stop-opacity=\"0\"/>\n",
                "    </linearGradient>\n",
                "  </defs>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"{surface}\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#canopy)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#bloom-left)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#bloom-right)\"/>\n",
                "  <g transform=\"translate(560 -190) scale(1.88)\" opacity=\"0.045\">\n",
                "    <path d=\"{cookie}\" fill=\"{e2}\"/>\n",
                "  </g>\n",
                "  <path d=\"M-40 320 C340 160 660 400 1020 230 C1240 126 1440 190 1640 120\" fill=\"none\" stroke=\"url(#ribbon)\" stroke-width=\"1.5\" stroke-opacity=\"0.16\"/>\n",
                "  <path d=\"M-40 410 C380 260 720 460 1080 310 C1300 218 1470 280 1640 210\" fill=\"none\" stroke=\"url(#ribbon)\" stroke-width=\"1.5\" stroke-opacity=\"0.16\"/>\n",
                "</svg>\n"
            ),
            surface = surface,
            e1 = e1,
            e2 = e2,
            e3 = e3,
            primary_container = primary_container,
            primary = primary,
            cookie = COOKIE_PATH,
        )
    } else {
        let primary_container = &c["primaryContainer"];
        let secondary_container = &c["secondaryContainer"];
        let tertiary_container = &c["tertiaryContainer"];
        let primary = &c["primary"];
        let tertiary = &c["tertiary"];
        format!(
            concat!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1600 1000\" preserveAspectRatio=\"xMidYMid slice\">\n",
                "  <defs>\n",
                "    <radialGradient id=\"canopy\" cx=\"50%\" cy=\"8%\" r=\"62%\" fx=\"50%\" fy=\"4%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{primary_container}\" stop-opacity=\"0.55\"/>\n",
                "      <stop offset=\"45%\" stop-color=\"{primary_container}\" stop-opacity=\"0.24\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <radialGradient id=\"bloom-left\" cx=\"18%\" cy=\"24%\" r=\"48%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{secondary_container}\" stop-opacity=\"0.48\"/>\n",
                "      <stop offset=\"50%\" stop-color=\"{secondary_container}\" stop-opacity=\"0.18\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <radialGradient id=\"bloom-right\" cx=\"82%\" cy=\"22%\" r=\"46%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{tertiary_container}\" stop-opacity=\"0.42\"/>\n",
                "      <stop offset=\"50%\" stop-color=\"{tertiary_container}\" stop-opacity=\"0.16\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <linearGradient id=\"ribbon\" x1=\"0%\" y1=\"0%\" x2=\"100%\" y2=\"0%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{primary}\" stop-opacity=\"0\"/>\n",
                "      <stop offset=\"30%\" stop-color=\"{primary}\" stop-opacity=\"1\"/>\n",
                "      <stop offset=\"70%\" stop-color=\"{tertiary}\" stop-opacity=\"1\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{tertiary}\" stop-opacity=\"0\"/>\n",
                "    </linearGradient>\n",
                "  </defs>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"{surface}\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#canopy)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#bloom-left)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#bloom-right)\"/>\n",
                "  <g transform=\"translate(560 -190) scale(1.88)\" opacity=\"0.10\">\n",
                "    <path d=\"{cookie}\" fill=\"{primary_container}\"/>\n",
                "  </g>\n",
                "  <path d=\"M-40 320 C340 160 660 400 1020 230 C1240 126 1440 190 1640 120\" fill=\"none\" stroke=\"url(#ribbon)\" stroke-width=\"1.5\" stroke-opacity=\"0.16\"/>\n",
                "  <path d=\"M-40 410 C380 260 720 460 1080 310 C1300 218 1470 280 1640 210\" fill=\"none\" stroke=\"url(#ribbon)\" stroke-width=\"1.5\" stroke-opacity=\"0.16\"/>\n",
                "</svg>\n"
            ),
            surface = surface,
            primary_container = primary_container,
            secondary_container = secondary_container,
            tertiary_container = tertiary_container,
            primary = primary,
            tertiary = tertiary,
            cookie = COOKIE_PATH,
        )
    }
}

pub fn chat_wallpaper_svg(pal: &Palette, dark: bool) -> String {
    let c = pal.mode(dark);
    let surface = core_seeds(dark)[0];
    let (wash, _, _) = blended_surfaces(c, dark);
    let [(_, ref e1), _, (_, ref e3), _] = energy_tokens(c, dark);

    if dark {
        let primary_container = &c["primaryContainer"];
        format!(
            concat!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1600 1000\" preserveAspectRatio=\"xMidYMid slice\">\n",
                "  <defs>\n",
                "    <linearGradient id=\"wash\" x1=\"0%\" y1=\"0%\" x2=\"0%\" y2=\"100%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{wash}\" stop-opacity=\"0.12\"/>\n",
                "      <stop offset=\"55%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </linearGradient>\n",
                "    <radialGradient id=\"crown\" cx=\"50%\" cy=\"0%\" r=\"55%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{e1}\" stop-opacity=\"0.13\"/>\n",
                "      <stop offset=\"45%\" stop-color=\"{primary_container}\" stop-opacity=\"0.06\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <radialGradient id=\"mist-right\" cx=\"88%\" cy=\"18%\" r=\"44%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{e3}\" stop-opacity=\"0.10\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <radialGradient id=\"mist-left\" cx=\"12%\" cy=\"88%\" r=\"46%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{primary_container}\" stop-opacity=\"0.14\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "  </defs>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"{surface}\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#wash)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#crown)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#mist-right)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#mist-left)\"/>\n",
                "</svg>\n"
            ),
            surface = surface,
            wash = wash,
            e1 = e1,
            e3 = e3,
            primary_container = primary_container,
        )
    } else {
        let primary_container = &c["primaryContainer"];
        let secondary_container = &c["secondaryContainer"];
        let tertiary_container = &c["tertiaryContainer"];
        format!(
            concat!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1600 1000\" preserveAspectRatio=\"xMidYMid slice\">\n",
                "  <defs>\n",
                "    <linearGradient id=\"wash\" x1=\"0%\" y1=\"0%\" x2=\"0%\" y2=\"100%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{wash}\" stop-opacity=\"0.18\"/>\n",
                "      <stop offset=\"55%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </linearGradient>\n",
                "    <radialGradient id=\"crown\" cx=\"50%\" cy=\"0%\" r=\"55%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{primary_container}\" stop-opacity=\"0.32\"/>\n",
                "      <stop offset=\"50%\" stop-color=\"{primary_container}\" stop-opacity=\"0.10\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <radialGradient id=\"mist-right\" cx=\"88%\" cy=\"18%\" r=\"44%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{tertiary_container}\" stop-opacity=\"0.26\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "    <radialGradient id=\"mist-left\" cx=\"12%\" cy=\"88%\" r=\"46%\">\n",
                "      <stop offset=\"0%\" stop-color=\"{secondary_container}\" stop-opacity=\"0.28\"/>\n",
                "      <stop offset=\"100%\" stop-color=\"{surface}\" stop-opacity=\"0\"/>\n",
                "    </radialGradient>\n",
                "  </defs>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"{surface}\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#wash)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#crown)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#mist-right)\"/>\n",
                "  <rect width=\"1600\" height=\"1000\" fill=\"url(#mist-left)\"/>\n",
                "</svg>\n"
            ),
            surface = surface,
            wash = wash,
            primary_container = primary_container,
            secondary_container = secondary_container,
            tertiary_container = tertiary_container,
        )
    }
}

pub fn logo_svg(pal: &Palette) -> String {
    let primary = hct_from_hex(&pal.dark["primary"]);
    let tertiary = hct_from_hex(&pal.dark["tertiary"]);
    let p_h = primary.get_hue();
    let p_c = primary.get_chroma();
    let t_h = tertiary.get_hue();
    let t_c = tertiary.get_chroma();
    let shifted_h = hue_shift_luminous(p_h);
    let to_hex = |h, ch, t| hexcolor(Rgb::from(Hct::from(h, ch, t)));

    let stop0 = to_hex(shifted_h, (p_c * 1.15).clamp(52.0, 88.0), 74.0);
    let stop1 = to_hex(p_h, p_c.clamp(48.0, 84.0), 68.0);
    let stop2 = to_hex(t_h, t_c.clamp(48.0, 86.0), 62.0);
    let ink = &pal.dark["onPrimaryFixed"];

    format!(
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 256 256\">\n",
            "  <defs>\n",
            "    <linearGradient id=\"g\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\n",
            "      <stop offset=\"0%\" stop-color=\"{stop0}\"/>\n",
            "      <stop offset=\"52%\" stop-color=\"{stop1}\"/>\n",
            "      <stop offset=\"100%\" stop-color=\"{stop2}\"/>\n",
            "    </linearGradient>\n",
            "  </defs>\n",
            "  <g transform=\"translate(12.8 12.8) scale(0.9)\">\n",
            "    <path d=\"{cookie}\" fill=\"url(#g)\"/>\n",
            "    <path d=\"M128 72 C133 108 148 123 184 128 C148 133 133 148 128 184 C123 148 108 133 72 128 C108 123 123 108 128 72 Z\" fill=\"{ink}\"/>\n",
            "  </g>\n",
            "</svg>\n"
        ),
        stop0 = stop0,
        stop1 = stop1,
        stop2 = stop2,
        ink = ink,
        cookie = COOKIE_PATH,
    )
}

pub fn write_theme(pal: &Palette, plugins_dir: &Path) -> Result<bool> {
    if !plugins_dir.is_dir() {
        return Ok(false);
    }
    let root = plugins_dir.join(PLUGIN_DIR);
    let themes_dir = root.join("themes");
    let assets_dir = root.join("assets");
    std::fs::create_dir_all(&themes_dir).map_err(|e| format!("{}: {e}", themes_dir.display()))?;
    std::fs::create_dir_all(&assets_dir).map_err(|e| format!("{}: {e}", assets_dir.display()))?;

    // Write manifest and SVG assets before theme JSONs so reloads never pair
    // new palette seeds with stale wallpapers.
    let mut changed = false;
    changed |= write_if_changed(&root.join("plugin.json"), &(to_json(&plugin_manifest(), 2) + "\n"))?;
    changed |= write_if_changed(&assets_dir.join("logo.svg"), &logo_svg(pal))?;
    changed |= write_if_changed(&assets_dir.join("home-dark.svg"), &home_wallpaper_svg(pal, true))?;
    changed |= write_if_changed(&assets_dir.join("home-light.svg"), &home_wallpaper_svg(pal, false))?;
    changed |= write_if_changed(&assets_dir.join("chat-dark.svg"), &chat_wallpaper_svg(pal, true))?;
    changed |= write_if_changed(&assets_dir.join("chat-light.svg"), &chat_wallpaper_svg(pal, false))?;
    changed |=
        write_if_changed(&themes_dir.join(format!("{DARK_ID}.json")), &(to_json(&theme_json(pal, true), 2) + "\n"))?;
    changed |=
        write_if_changed(&themes_dir.join(format!("{LIGHT_ID}.json")), &(to_json(&theme_json(pal, false), 2) + "\n"))?;
    Ok(changed)
}

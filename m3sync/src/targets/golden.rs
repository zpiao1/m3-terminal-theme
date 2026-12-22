//! Golden-file guard for everything m3sync writes. The goldens were recorded
//! from the build that replaced the Python (checked against it by parity.py,
//! since removed), so a failure here means the output changed. If that was
//! intended, rerun with UPDATE_GOLDEN=1 and review the diff in git.

use super::*;
use crate::palette::from_source;
use material_colors::color::Rgb;

/// Wallpaper sources seen in the log, plus the fallback and a grey.
const SOURCES: [u32; 6] = [0x328D82, 0xCB2017, 0x2D76A5, 0xAE5F42, 0x4285F4, 0x808080];

fn check(name: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden").join(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e} (UPDATE_GOLDEN=1 creates it)", path.display()));
    assert!(expected == actual, "{name} differs from its golden file; UPDATE_GOLDEN=1 to accept");
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("m3sync-golden-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn palettes() {
    for source in SOURCES {
        let pal = from_source(Rgb::from_u32(source));
        check(
            &format!("palette-{source:06X}.json"),
            &(to_json(&json!({"dark": pal.dark, "light": pal.light}), 2) + "\n"),
        );
    }
}

#[test]
fn statusline_powershell_and_cmd() {
    let pal = from_source(Rgb::from_u32(SOURCES[0]));
    let dir = scratch("files");
    let targets = Targets {
        out_dir: dir.clone(),
        terminal_settings: vec![],
        t3_themes_dir: dir.join("no-t3"),
        antigravity_plugins_dir: dir.join("no-antigravity"),
    };
    for dark in [true, false] {
        let mode = if dark { "dark" } else { "light" };
        let header = format!("# header ({mode})");
        assert_eq!(targets.statusline(pal.mode(dark), &header), Ok(true));
        assert_eq!(targets.powershell(pal.mode(dark), &header), Ok(true));
        // Unchanged input must not touch the files (terminals reload on write).
        assert_eq!(targets.statusline(pal.mode(dark), &header), Ok(false));
        assert_eq!(targets.powershell(pal.mode(dark), &header), Ok(false));
        for file in ["statusline.json", "statusline.sh", "palette.ps1"] {
            check(&format!("{mode}-{file}"), &std::fs::read_to_string(dir.join(file)).unwrap());
        }
        check(&format!("{mode}-cmd-prompt.txt"), &cmd_prompt_text(pal.mode(dark)));
    }
    // Windows PowerShell 5.1 reads a BOM-less script as ANSI.
    assert!(std::fs::read(dir.join("palette.ps1")).unwrap().is_ascii());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn terminal_settings_merge() {
    let pal = from_source(Rgb::from_u32(SOURCES[0]));
    let dir = scratch("wt");
    let path = dir.join("settings.json");
    // A user's own settings, CRLF + BOM as WT writes them, with a stale
    // copy of our scheme to replace and someone else's to keep.
    let user = r##"{"copyOnSelect": true, "profiles": {"defaults": {"font": {"face": "Cascadia Code"}}, "list": [{"name": "PowerShell"}]},
"schemes": [{"name": "Campbell", "background": "#0C0C0C"}, {"name": "Material You Dark", "background": "#000000"}], "theme": "dark"}"##;
    std::fs::write(&path, format!("\u{FEFF}{}", user.replace('\n', "\r\n"))).unwrap();

    assert_eq!(terminal_settings(&pal, true, &path), Ok(true));
    let dark = std::fs::read_to_string(&path).unwrap();
    check("settings-dark.json", &dark);
    let v: Value = serde_json::from_str(&dark).unwrap();
    let names = |key: &str| {
        v[key].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap().to_string()).collect::<Vec<_>>()
    };
    assert_eq!(names("schemes"), ["Campbell", "Material You Dark", "Material You Light"]);
    assert_eq!(names("themes"), ["Material You Dark", "Material You Light"]);
    assert_eq!(v["profiles"]["defaults"]["font"]["face"], "Cascadia Code");
    assert_eq!(v["copyOnSelect"], true);

    assert_eq!(terminal_settings(&pal, true, &path), Ok(false), "rewrite with no change");
    assert_eq!(terminal_settings(&pal, false, &path), Ok(true));
    let light: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(light["theme"], "Material You Light");
    assert_eq!(light["schemes"], v["schemes"], "both schemes are written in either mode");

    assert_eq!(terminal_settings(&pal, true, &dir.join("absent.json")), Ok(false), "no terminal installed");
    std::fs::write(&path, "[1]").unwrap();
    assert!(terminal_settings(&pal, true, &path).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mix_rounds_half_to_even() {
    assert_eq!(mix("#FFFFFF", "#000000", 0.5), "#808080"); // 127.5 -> 128
    assert_eq!(mix("#010101", "#000000", 0.5), "#000000"); // 0.5 -> 0
    assert_eq!(mix("#030303", "#000000", 0.5), "#020202"); // 1.5 -> 2
}

const T3_ROLES: [&str; 61] = [
    "canvas",
    "chrome",
    "toolbar",
    "toolbarForeground",
    "toolbarBorder",
    "toolbarControl",
    "toolbarControlForeground",
    "toolbarControlHover",
    "surface",
    "surfaceRaised",
    "surfaceOverlay",
    "text",
    "textMuted",
    "border",
    "input",
    "focus",
    "accent",
    "accentForeground",
    "secondary",
    "secondaryForeground",
    "muted",
    "mutedForeground",
    "placeholder",
    "secondaryLabel",
    "iconMuted",
    "error",
    "errorForeground",
    "errorSurface",
    "warning",
    "warningForeground",
    "warningSurface",
    "update",
    "updateForeground",
    "updateSurface",
    "accentSurface",
    "accentSurfaceForeground",
    "messageSurface",
    "messageForeground",
    "messageAction",
    "messageActionForeground",
    "messageActionHover",
    "codeBackground",
    "codeForeground",
    "searchMatchBackground",
    "searchMatchForeground",
    "searchMatchActiveBackground",
    "searchMatchActiveForeground",
    "sidebar",
    "sidebarForeground",
    "sidebarMutedForeground",
    "sidebarControlSurface",
    "sidebarRowHover",
    "sidebarRowActive",
    "sidebarRowSelected",
    "sidebarBorder",
    "terminalBackground",
    "terminalForeground",
    "terminalCursor",
    "terminalSelection",
    "terminalScrollbar",
    "terminalScrollbarHover",
];

const CONTRAST_PAIRS: [(&str, &str); 31] = [
    ("text", "canvas"),
    ("text", "surface"),
    ("text", "surfaceRaised"),
    ("text", "surfaceOverlay"),
    ("textMuted", "canvas"),
    ("textMuted", "surface"),
    ("toolbarForeground", "toolbar"),
    ("toolbarControlForeground", "toolbarControl"),
    ("toolbarControlForeground", "toolbarControlHover"),
    ("accentForeground", "accent"),
    ("secondaryForeground", "secondary"),
    ("mutedForeground", "muted"),
    ("mutedForeground", "canvas"),
    ("placeholder", "canvas"),
    ("placeholder", "surface"),
    ("secondaryLabel", "canvas"),
    ("iconMuted", "canvas"),
    ("errorForeground", "errorSurface"),
    ("warningForeground", "warningSurface"),
    ("updateForeground", "updateSurface"),
    ("accentSurfaceForeground", "accentSurface"),
    ("messageForeground", "messageSurface"),
    ("messageActionForeground", "messageAction"),
    ("messageActionForeground", "messageActionHover"),
    ("codeForeground", "codeBackground"),
    ("searchMatchForeground", "searchMatchBackground"),
    ("searchMatchActiveForeground", "searchMatchActiveBackground"),
    ("sidebarForeground", "sidebar"),
    ("sidebarMutedForeground", "sidebar"),
    ("sidebarForeground", "sidebarRowSelected"),
    ("terminalForeground", "terminalBackground"),
];

fn relative_luminance(hex: &str) -> f64 {
    let [r, g, b] = rgb(hex);
    let lin = |c: u8| {
        let s = f64::from(c) / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

fn wcag_contrast(fg: &str, bg: &str) -> f64 {
    let (l1, l2) = (relative_luminance(fg), relative_luminance(bg));
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

fn is_hex6(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_hex8(s: &str) -> bool {
    s.len() == 9 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

#[test]
fn t3_code_theme() {
    let dir = scratch("t3");
    let missing = dir.join("absent-themes");
    let pal0 = from_source(Rgb::from_u32(SOURCES[0]));
    assert_eq!(t3_code::write_theme(&pal0, &missing), Ok(false));
    assert!(!missing.exists(), "missing themes dir must not be created");

    let themes_dir = dir.join("themes");
    std::fs::create_dir_all(&themes_dir).unwrap();
    assert_eq!(t3_code::write_theme(&pal0, &themes_dir), Ok(true));
    let written_path = themes_dir.join(format!("{}.json", t3_code::THEME_ID));
    let written = std::fs::read_to_string(&written_path).unwrap();
    check("t3-material-3-expressive.json", &written);
    assert_eq!(t3_code::write_theme(&pal0, &themes_dir), Ok(false), "rewrite with no change");

    for source in SOURCES {
        let pal = from_source(Rgb::from_u32(source));
        let v = t3_code::theme_json(&pal);
        assert_eq!(v["version"], 1);
        assert_eq!(v["name"], t3_code::THEME_NAME);
        assert_eq!(v["appearance"], "dark");
        assert!(v.get("id").is_none(), "theme JSON must omit id");

        let variants = v["variants"].as_object().expect("variants object");
        assert_eq!(variants.len(), 1);
        assert!(variants.contains_key("light"));

        for (mode, map) in [
            ("dark", v["colors"].as_object().expect("colors object")),
            ("light", variants["light"].as_object().expect("light object")),
        ] {
            assert_eq!(map.len(), T3_ROLES.len(), "{source:06X} {mode} role count");
            for role in T3_ROLES {
                let hex = map.get(role).and_then(Value::as_str).expect("hex color");
                assert!(is_hex6(hex), "{source:06X} {mode} {role}={hex} not #RRGGBB");
            }
            for (fg_role, bg_role) in CONTRAST_PAIRS {
                let fg = map[fg_role].as_str().unwrap();
                let bg = map[bg_role].as_str().unwrap();
                let ratio = wcag_contrast(fg, bg);
                assert!(ratio >= 4.5, "{source:06X} {mode} ({fg_role}={fg}, {bg_role}={bg}) contrast {ratio:.2} < 4.5");
            }
        }

        let css = v["css"].as_str().expect("css string");
        assert!(!css.is_empty() && css.len() < 80_000, "css len={}", css.len());
        for token in ["--m3-energy-1:", "--m3-energy-2:", "--m3-energy-3:", "--m3-energy-glow:"] {
            assert_eq!(css.matches(token).count(), 2, "{source:06X} expected light+dark {token}");
        }
        let css_lower = css.to_ascii_lowercase();
        assert!(!css.contains('\\'), "css contains backslash");
        for forbidden in ["@import", "url(", "image-set(", "src("] {
            assert!(!css_lower.contains(forbidden), "css contains {forbidden}");
        }
        for decl in css_lower.split([';', '}']) {
            assert!(
                !(decl.contains("transition") && decl.contains("!important")),
                "transition rule must not use !important: {decl}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

const AGY_RESERVED_LABELS: [&str; 17] = [
    "Default",
    "Catppuccin",
    "Everforest",
    "Gruvbox Material",
    "Default Light",
    "Legacy Light",
    "One Light",
    "Solarized Light",
    "Default Dark",
    "Legacy Dark",
    "Dracula",
    "Monokai",
    "Nord",
    "One Dark Pro",
    "Solarized Dark",
    "Tokyo Night",
    "Vesper",
];

const AGY_CORE_SEEDS: [&str; 5] = ["background", "foreground", "primary", "primaryForeground", "codeForeground"];

const AGY_EXTRA_SEEDS: [&str; 13] = [
    "sidebar",
    "card",
    "homeGlow",
    "border",
    "cardBorder",
    "link",
    "success",
    "warning",
    "error",
    "sidebarStrong",
    "cardStrong",
    "borderStrong",
    "cardBorderStrong",
];

const AGY_ALPHA_SEEDS: [&str; 5] = ["homeGlow", "border", "cardBorder", "borderStrong", "cardBorderStrong"];

const AGY_SYNTAX_TOKENS: [&str; 18] = [
    "comment",
    "punctuation",
    "property",
    "deleted",
    "inserted",
    "tag",
    "constant",
    "number",
    "string",
    "attrName",
    "builtin",
    "operator",
    "variable",
    "attrValue",
    "keyword",
    "function",
    "className",
    "regex",
];

fn assert_valid_svg(label: &str, svg: &str) {
    assert!(svg.len() <= 512 * 1024, "{label} exceeds 512 KiB ({} bytes)", svg.len());
    assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""), "{label} missing xmlns root");
    assert!(svg.ends_with("</svg>\n"), "{label} must end with </svg>\\n");
    assert!(!svg.contains('\r'), "{label} contains CR");
    let lower = svg.to_ascii_lowercase();
    for forbidden in ["<!doctype", "<script", "<fegaussianblur"] {
        assert!(!lower.contains(forbidden), "{label} contains forbidden {forbidden}");
    }
    assert!(!svg.contains('{') && !svg.contains('}'), "{label} contains uninterpolated brace");
}

#[test]
fn antigravity_theme() {
    let dir = scratch("antigravity");
    let missing = dir.join("absent-plugins");
    let pal0 = from_source(Rgb::from_u32(SOURCES[0]));
    assert_eq!(antigravity::write_theme(&pal0, &missing), Ok(false));
    assert!(!missing.exists(), "missing plugins dir must not be created");

    let plugins_dir = dir.join("plugins");
    std::fs::create_dir_all(&plugins_dir).unwrap();
    assert_eq!(antigravity::write_theme(&pal0, &plugins_dir), Ok(true));

    let root = plugins_dir.join(antigravity::PLUGIN_DIR);
    let expected_files = [
        "plugin.json",
        "assets/logo.svg",
        "assets/home-dark.svg",
        "assets/home-light.svg",
        "assets/chat-dark.svg",
        "assets/chat-light.svg",
        "themes/material-3-expressive-dark.json",
        "themes/material-3-expressive-light.json",
    ];
    for rel in expected_files {
        assert!(root.join(rel).is_file(), "missing {rel}");
    }

    check("antigravity-plugin.json", &std::fs::read_to_string(root.join("plugin.json")).unwrap());
    check(
        "antigravity-dark.json",
        &std::fs::read_to_string(root.join(format!("themes/{}.json", antigravity::DARK_ID))).unwrap(),
    );
    check(
        "antigravity-light.json",
        &std::fs::read_to_string(root.join(format!("themes/{}.json", antigravity::LIGHT_ID))).unwrap(),
    );
    assert_eq!(antigravity::write_theme(&pal0, &plugins_dir), Ok(false), "rewrite with no change");

    assert!(!AGY_RESERVED_LABELS.contains(&antigravity::THEME_LABEL), "label must not be reserved");

    let base_dark = antigravity::theme_json(&pal0, true);
    let base_light = antigravity::theme_json(&pal0, false);

    for source in SOURCES {
        let pal = from_source(Rgb::from_u32(source));
        assert_valid_svg(&format!("{source:06X} logo"), &antigravity::logo_svg(&pal));

        for dark in [true, false] {
            let mode = if dark { "dark" } else { "light" };
            let base = if dark { &base_dark } else { &base_light };
            let v = antigravity::theme_json(&pal, dark);
            let serialized = to_json(&v, 2) + "\n";
            assert!(serialized.len() <= 65_536, "{source:06X} {mode} json len={}", serialized.len());
            assert_eq!(v["id"], if dark { antigravity::DARK_ID } else { antigravity::LIGHT_ID });
            assert_eq!(v["label"], antigravity::THEME_LABEL);
            assert_eq!(v["mode"], mode);

            let seeds = v["seeds"].as_object().expect("seeds object");
            assert_eq!(seeds.len(), AGY_CORE_SEEDS.len() + AGY_EXTRA_SEEDS.len());
            for key in AGY_CORE_SEEDS {
                let hex = seeds.get(key).and_then(Value::as_str).expect("core seed hex");
                assert!(is_hex6(hex), "{source:06X} {mode} core seed {key}={hex} not #RRGGBB");
                assert_eq!(
                    seeds[key], base["seeds"][key],
                    "{source:06X} {mode} core seed {key} must stay constant across accents"
                );
            }
            for key in AGY_EXTRA_SEEDS {
                let hex = seeds.get(key).and_then(Value::as_str).expect("extra seed hex");
                assert!(is_hex6(hex) || is_hex8(hex), "{source:06X} {mode} extra seed {key}={hex} not #RRGGBB(AA)");
            }
            for key in AGY_ALPHA_SEEDS {
                let hex = seeds[key].as_str().unwrap();
                assert!(is_hex8(hex), "{source:06X} {mode} alpha seed {key}={hex} not #RRGGBBAA");
            }

            let syntax = v["syntax"].as_object().expect("syntax object");
            assert_eq!(syntax.len(), AGY_SYNTAX_TOKENS.len());
            for key in AGY_SYNTAX_TOKENS {
                let hex = syntax.get(key).and_then(Value::as_str).expect("syntax hex");
                assert!(is_hex6(hex), "{source:06X} {mode} syntax.{key}={hex} not #RRGGBB");
            }

            let surfaces = [
                ("background", seeds["background"].as_str().unwrap()),
                ("card", seeds["card"].as_str().unwrap()),
                ("cardStrong", seeds["cardStrong"].as_str().unwrap()),
            ];
            let fg = seeds["foreground"].as_str().unwrap();
            let pri = seeds["primary"].as_str().unwrap();
            let pri_fg = seeds["primaryForeground"].as_str().unwrap();
            let pri_ratio = wcag_contrast(pri_fg, pri);
            assert!(pri_ratio >= 4.5, "{source:06X} {mode} primaryForeground/primary={pri_ratio:.2} < 4.5");

            for (sname, bg) in surfaces {
                let fg_ratio = wcag_contrast(fg, bg);
                assert!(fg_ratio >= 4.5, "{source:06X} {mode} foreground/{sname}={fg_ratio:.2} < 4.5");
                for key in ["codeForeground", "link", "success", "warning", "error"] {
                    let ratio = wcag_contrast(seeds[key].as_str().unwrap(), bg);
                    assert!(ratio >= 4.5, "{source:06X} {mode} {key}/{sname}={ratio:.2} < 4.5");
                }
                for key in AGY_SYNTAX_TOKENS {
                    let min_ratio = if key == "comment" { 3.0 } else { 4.5 };
                    let ratio = wcag_contrast(syntax[key].as_str().unwrap(), bg);
                    assert!(ratio >= min_ratio, "{source:06X} {mode} syntax.{key}/{sname}={ratio:.2} < {min_ratio}");
                }
            }

            let wallpapers = v["wallpapers"].as_object().expect("wallpapers object");
            assert_eq!(wallpapers.len(), 2);
            for (slot, expected_src) in
                [("home", format!("assets/home-{mode}.svg")), ("chat", format!("assets/chat-{mode}.svg"))]
            {
                let wp = wallpapers.get(slot).and_then(Value::as_object).expect("wallpaper entry");
                assert_eq!(wp.get("src").and_then(Value::as_str), Some(expected_src.as_str()));
                assert_eq!(wp.get("rendering").and_then(Value::as_str), Some("auto"));
                assert_eq!(wp.get("opacity").and_then(Value::as_i64), Some(1));
            }
            assert_valid_svg(&format!("{source:06X} {mode} home"), &antigravity::home_wallpaper_svg(&pal, dark));
            assert_valid_svg(&format!("{source:06X} {mode} chat"), &antigravity::chat_wallpaper_svg(&pal, dark));
        }
    }
    let pal3 = from_source(Rgb::from_u32(SOURCES[3]));
    for dark in [true, false] {
        let base = if dark { &base_dark } else { &base_light };
        let other = antigravity::theme_json(&pal3, dark);
        for key in ["sidebar", "card", "link"] {
            assert_ne!(
                other["seeds"][key], base["seeds"][key],
                "dark={dark} extra seed {key} must still track accent changes"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

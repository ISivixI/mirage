//! Colours and fonts derived from the user's appearance settings.

use egui::{Color32, FontData, FontDefinitions, FontFamily};

use crate::config::{Appearance, ThemeMode};

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub dock_fill: Color32,
    pub border: Color32,
    pub inner_highlight: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub tooltip_bg: Color32,
    pub tooltip_text: Color32,
    pub indicator: Color32,
    pub tile: Color32,
}

fn alpha(c: [u8; 3], a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8)
}

impl Palette {
    pub fn new(a: &Appearance, system_dark: bool) -> Self {
        let dark = match a.theme {
            ThemeMode::Auto => system_dark,
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        };
        let base = a
            .tint
            .unwrap_or(if dark { [28, 28, 32] } else { [246, 246, 250] });
        let text = if dark {
            Color32::from_gray(245)
        } else {
            Color32::from_gray(20)
        };
        Self {
            dark,
            dock_fill: alpha(base, a.dock_opacity),
            border: if dark {
                Color32::from_white_alpha(46)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 150)
            },
            inner_highlight: Color32::from_white_alpha(if dark { 18 } else { 70 }),
            text,
            text_dim: if dark {
                Color32::from_gray(170)
            } else {
                Color32::from_gray(90)
            },
            accent: Color32::from_rgb(a.accent[0], a.accent[1], a.accent[2]),
            tooltip_bg: if dark {
                Color32::from_rgba_unmultiplied(40, 40, 46, 235)
            } else {
                Color32::from_rgba_unmultiplied(250, 250, 252, 240)
            },
            tooltip_text: text,
            indicator: if dark {
                Color32::from_gray(225)
            } else {
                Color32::from_gray(40)
            },
            tile: if dark {
                Color32::from_white_alpha(28)
            } else {
                Color32::from_black_alpha(22)
            },
        }
    }
}

pub const BOLD: &str = "bold";
pub const ICONS: &str = "icons";

/// Windows' own icon font (Segoe Fluent Icons on Windows 11, Segoe MDL2 Assets on 10).
pub fn icons() -> FontFamily {
    FontFamily::Name(ICONS.into())
}

/// Glyphs in the Windows icon font.
pub mod glyph {
    pub const VOLUME: &str = "\u{E767}";
    pub const VOLUME_1: &str = "\u{E993}";
    pub const VOLUME_2: &str = "\u{E994}";
    pub const MUTE: &str = "\u{E74F}";
    pub const BRIGHTNESS: &str = "\u{E706}";
    pub const WIFI: &str = "\u{E701}";
    pub const ETHERNET: &str = "\u{E839}";
    pub const BLUETOOTH: &str = "\u{E702}";
    pub const NO_NETWORK: &str = "\u{F384}";
    pub const BATTERY: &str = "\u{E83F}";
    pub const CHARGING: &str = "\u{EA93}";
    pub const SETTINGS: &str = "\u{E713}";
    pub const LOCK: &str = "\u{E72E}";
    pub const POWER: &str = "\u{E7E8}";
    pub const CHEVRON_RIGHT: &str = "\u{E76C}";
    pub const CHEVRON_DOWN: &str = "\u{E70D}";
    pub const SPEAKERS: &str = "\u{E7F5}";
    pub const MOON: &str = "\u{E708}";
    pub const RESTART: &str = "\u{E72C}";
    pub const SIGN_OUT: &str = "\u{E748}";
    pub const NOTIFICATIONS: &str = "\u{E7E7}";
    pub const APPS: &str = "\u{ECAA}";
}

const POPPINS: &str = "poppins";

/// Where a clock font comes from.
enum FontSource {
    /// Shipped inside mirage.exe.
    Bundled(&'static [u8]),
    /// Comes with Windows (first file that exists in C:\Windows\Fonts).
    System(&'static [&'static str]),
    /// Downloaded once into %LOCALAPPDATA%\Mirage\fonts\<file>.
    Download {
        url: &'static str,
        file: &'static str,
    },
}

pub struct ClockFontInfo {
    pub font: crate::config::ClockFont,
    pub label: &'static str,
    key: &'static str,
    source: FontSource,
}

macro_rules! gf {
    ($path:literal, $file:literal) => {
        FontSource::Download { url: concat!("https://raw.githubusercontent.com/google/fonts/99c71a05dd6b9e1224bd42d3ecef52ad91f72f65/ofl/", $path), file: $file }
    };
}

/// Every font the desktop clock can use, in the order shown in Settings.
pub const CLOCK_FONTS: &[ClockFontInfo] = {
    use crate::config::ClockFont as F;
    &[
        // Anurati is free for personal use only, so it isn't shipped in this open-source
        // project: it's downloaded from the Modern Clock project, which bundles it.
        ClockFontInfo { font: F::Anurati, label: "Anurati", key: "anurati", source: FontSource::Download {
            url: "https://raw.githubusercontent.com/Tony-Rain/modern-clock-gnome/6fe176d984f5d706078a4f2f845863d0d81f1920/src/fonts/Anurati.otf",
            file: "Anurati.otf" } },
        ClockFontInfo { font: F::Poppins, label: "Poppins", key: "poppins", source: FontSource::Bundled(include_bytes!("../assets/fonts/Poppins.ttf")) },
        ClockFontInfo { font: F::Orbitron, label: "Orbitron", key: "orbitron", source: gf!("orbitron/Orbitron%5Bwght%5D.ttf", "Orbitron.ttf") },
        ClockFontInfo { font: F::Michroma, label: "Michroma", key: "michroma", source: gf!("michroma/Michroma-Regular.ttf", "Michroma.ttf") },
        ClockFontInfo { font: F::Audiowide, label: "Audiowide", key: "audiowide", source: gf!("audiowide/Audiowide-Regular.ttf", "Audiowide.ttf") },
        ClockFontInfo { font: F::BebasNeue, label: "Bebas Neue", key: "bebasneue", source: gf!("bebasneue/BebasNeue-Regular.ttf", "BebasNeue.ttf") },
        ClockFontInfo { font: F::Righteous, label: "Righteous", key: "righteous", source: gf!("righteous/Righteous-Regular.ttf", "Righteous.ttf") },
        ClockFontInfo { font: F::Quicksand, label: "Quicksand", key: "quicksand", source: gf!("quicksand/Quicksand%5Bwght%5D.ttf", "Quicksand.ttf") },
        ClockFontInfo { font: F::SpaceMono, label: "Space Mono", key: "spacemono", source: gf!("spacemono/SpaceMono-Regular.ttf", "SpaceMono.ttf") },
        ClockFontInfo { font: F::MajorMono, label: "Major Mono Display", key: "majormono", source: gf!("majormonodisplay/MajorMonoDisplay-Regular.ttf", "MajorMonoDisplay.ttf") },
        ClockFontInfo { font: F::Monoton, label: "Monoton", key: "monoton", source: gf!("monoton/Monoton-Regular.ttf", "Monoton.ttf") },
        ClockFontInfo { font: F::SegoeUi, label: "Segoe UI", key: "clock-segoe", source: FontSource::System(&["segoeui.ttf", "SegUIVar.ttf"]) },
        ClockFontInfo { font: F::SegoeUiLight, label: "Segoe UI Light", key: "clock-segoe-light", source: FontSource::System(&["segoeuil.ttf"]) },
        ClockFontInfo { font: F::Bahnschrift, label: "Bahnschrift", key: "clock-bahnschrift", source: FontSource::System(&["bahnschrift.ttf"]) },
        ClockFontInfo { font: F::Consolas, label: "Consolas", key: "clock-consolas", source: FontSource::System(&["consola.ttf"]) },
    ]
};

/// Font family for a desktop-clock line.
pub fn clock_family(f: crate::config::ClockFont) -> FontFamily {
    CLOCK_FONTS
        .iter()
        .find(|i| i.font == f)
        .map(|i| FontFamily::Name(i.key.into()))
        .unwrap_or(FontFamily::Proportional)
}

fn fonts_dir() -> std::path::PathBuf {
    crate::online::local_dir().join("fonts")
}

/// A real TrueType/OpenType file (not an error page).
fn looks_like_font(b: &[u8]) -> bool {
    b.starts_with(b"OTTO") || b.starts_with(&[0, 1, 0, 0]) || b.starts_with(b"true")
}

pub fn bold() -> FontFamily {
    FontFamily::Name(BOLD.into())
}

/// Uses the Windows system fonts (Segoe UI Variable / Segoe UI) when present so
/// Mirage looks native, with egui's bundled fonts as fallback.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let dir = std::path::Path::new("C:\\Windows\\Fonts");
    let read = |names: &[&str]| names.iter().find_map(|n| std::fs::read(dir.join(n)).ok());

    let regular = read(&["segoeui.ttf", "SegUIVar.ttf"]);
    let bold_font = read(&["seguisb.ttf", "segoeuib.ttf"]);
    let symbols = read(&["seguisym.ttf"]);
    let icon_font = read(&["SegoeIcons.ttf", "segmdl2.ttf"]);

    let mut prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if let Some(sym) = symbols {
        fonts
            .font_data
            .insert("segoe-symbol".into(), FontData::from_owned(sym).into());
        prop.push("segoe-symbol".into());
    }
    if let Some(r) = regular {
        fonts
            .font_data
            .insert("segoe".into(), FontData::from_owned(r).into());
        prop.insert(0, "segoe".into());
    }
    let mut bold_family = prop.clone();
    if let Some(b) = bold_font {
        fonts
            .font_data
            .insert("segoe-bold".into(), FontData::from_owned(b).into());
        bold_family.insert(0, "segoe-bold".into());
    }
    let mut icon_family = Vec::new();
    if let Some(f) = icon_font {
        fonts
            .font_data
            .insert("segoe-icons".into(), FontData::from_owned(f).into());
        icon_family.push("segoe-icons".to_string());
    }
    icon_family.extend(prop.iter().cloned());
    fonts.families.insert(icons(), icon_family);
    // Desktop-clock fonts. Each gets its own family that falls back to Poppins (and
    // then Segoe UI), so a font that hasn't downloaded yet still draws.
    let mut missing = false;
    let mut loaded: Vec<(&'static str, bool)> = Vec::new();
    for info in CLOCK_FONTS {
        let bytes: Option<std::borrow::Cow<'static, [u8]>> = match &info.source {
            FontSource::Bundled(b) => Some(std::borrow::Cow::Borrowed(*b)),
            FontSource::System(files) => read(files).map(std::borrow::Cow::Owned),
            FontSource::Download { file, .. } => {
                let b = std::fs::read(fonts_dir().join(file))
                    .ok()
                    .filter(|b| looks_like_font(b));
                missing |= b.is_none();
                b.map(std::borrow::Cow::Owned)
            }
        };
        if let Some(b) = bytes {
            let data = match b {
                std::borrow::Cow::Borrowed(s) => FontData::from_static(s),
                std::borrow::Cow::Owned(v) => FontData::from_owned(v),
            };
            fonts.font_data.insert(info.key.into(), data.into());
        }
        loaded.push((info.key, fonts.font_data.contains_key(info.key)));
    }
    let mut poppins_family = vec![POPPINS.to_string()];
    poppins_family.extend(prop.iter().cloned());
    for (key, ok) in loaded {
        let mut fam = Vec::new();
        if ok && key != POPPINS {
            fam.push(key.to_string());
        }
        fam.extend(poppins_family.iter().cloned());
        fonts.families.insert(FontFamily::Name(key.into()), fam);
    }
    if missing {
        fetch_clock_fonts(ctx);
    }
    fonts.families.insert(FontFamily::Proportional, prop);
    fonts.families.insert(bold(), bold_family);
    ctx.set_fonts(fonts);
}

/// Downloads any clock fonts that aren't on disk yet (once per run, in the
/// background), then reloads the fonts. Until then those fonts draw as Poppins.
fn fetch_clock_fonts(ctx: &egui::Context) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let mut got_any = false;
        for info in CLOCK_FONTS {
            let FontSource::Download { url, file } = &info.source else {
                continue;
            };
            let path = fonts_dir().join(file);
            if std::fs::read(&path)
                .map(|b| looks_like_font(&b))
                .unwrap_or(false)
            {
                continue;
            }
            if crate::platform::sys::download(url, &path)
                && std::fs::read(&path)
                    .map(|b| looks_like_font(&b))
                    .unwrap_or(false)
            {
                got_any = true;
            } else {
                let _ = std::fs::remove_file(&path);
            }
        }
        if got_any {
            install_fonts(&ctx);
            ctx.request_repaint();
            ctx.request_repaint_of(egui::ViewportId::from_hash_of("clock"));
        }
    });
}

pub fn apply_visuals(ctx: &egui::Context, p: &Palette, scale: f32) {
    let mut v = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.selection.bg_fill = p.accent;
    v.hyperlink_color = p.accent;
    v.window_corner_radius = egui::CornerRadius::same(12);
    v.menu_corner_radius = egui::CornerRadius::same(10);
    // Pin the theme so egui doesn't swap in its stock visuals when Windows flips light/dark.
    ctx.set_theme(if p.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ctx.set_visuals(v);
    ctx.set_zoom_factor(scale.clamp(0.6, 2.0));
}

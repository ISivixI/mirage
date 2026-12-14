//! Mirage's built-in icon library: original glyphs (white masks drawn in
//! `assets/glyphs.py`) recoloured into styles at runtime, so any app can get a
//! matching icon without downloading anything.

use std::sync::OnceLock;

use crate::platform::shell::Rgba;

/// (id, label, PNG mask).
pub const GLYPHS: &[(&str, &str, &[u8])] = &[
    (
        "archive",
        "Archive",
        include_bytes!("../assets/glyphs/archive.png"),
    ),
    ("bag", "Store", include_bytes!("../assets/glyphs/bag.png")),
    ("bolt", "Bolt", include_bytes!("../assets/glyphs/bolt.png")),
    ("book", "Book", include_bytes!("../assets/glyphs/book.png")),
    (
        "brush",
        "Brush",
        include_bytes!("../assets/glyphs/brush.png"),
    ),
    (
        "calculator",
        "Calculator",
        include_bytes!("../assets/glyphs/calculator.png"),
    ),
    (
        "calendar",
        "Calendar",
        include_bytes!("../assets/glyphs/calendar.png"),
    ),
    (
        "camera",
        "Camera",
        include_bytes!("../assets/glyphs/camera.png"),
    ),
    ("chat", "Chat", include_bytes!("../assets/glyphs/chat.png")),
    (
        "cloud",
        "Cloud",
        include_bytes!("../assets/glyphs/cloud.png"),
    ),
    ("code", "Code", include_bytes!("../assets/glyphs/code.png")),
    (
        "document",
        "Document",
        include_bytes!("../assets/glyphs/document.png"),
    ),
    (
        "download",
        "Download",
        include_bytes!("../assets/glyphs/download.png"),
    ),
    (
        "folder",
        "Folder",
        include_bytes!("../assets/glyphs/folder.png"),
    ),
    (
        "gamepad",
        "Game controller",
        include_bytes!("../assets/glyphs/gamepad.png"),
    ),
    ("gear", "Gear", include_bytes!("../assets/glyphs/gear.png")),
    (
        "globe",
        "Globe",
        include_bytes!("../assets/glyphs/globe.png"),
    ),
    (
        "headphones",
        "Headphones",
        include_bytes!("../assets/glyphs/headphones.png"),
    ),
    (
        "heart",
        "Heart",
        include_bytes!("../assets/glyphs/heart.png"),
    ),
    (
        "image",
        "Image",
        include_bytes!("../assets/glyphs/image.png"),
    ),
    (
        "letter",
        "First letter",
        include_bytes!("../assets/glyphs/letter.png"),
    ),
    ("mail", "Mail", include_bytes!("../assets/glyphs/mail.png")),
    ("mic", "Mic", include_bytes!("../assets/glyphs/mic.png")),
    (
        "monitor",
        "Monitor",
        include_bytes!("../assets/glyphs/monitor.png"),
    ),
    (
        "music",
        "Music",
        include_bytes!("../assets/glyphs/music.png"),
    ),
    (
        "pencil",
        "Pencil",
        include_bytes!("../assets/glyphs/pencil.png"),
    ),
    ("play", "Play", include_bytes!("../assets/glyphs/play.png")),
    (
        "presentation",
        "Slides",
        include_bytes!("../assets/glyphs/presentation.png"),
    ),
    (
        "rocket",
        "Rocket",
        include_bytes!("../assets/glyphs/rocket.png"),
    ),
    (
        "shield",
        "Shield",
        include_bytes!("../assets/glyphs/shield.png"),
    ),
    (
        "sparkle",
        "Sparkle",
        include_bytes!("../assets/glyphs/sparkle.png"),
    ),
    (
        "spreadsheet",
        "Spreadsheet",
        include_bytes!("../assets/glyphs/spreadsheet.png"),
    ),
    ("star", "Star", include_bytes!("../assets/glyphs/star.png")),
    (
        "terminal",
        "Terminal",
        include_bytes!("../assets/glyphs/terminal.png"),
    ),
    (
        "trophy",
        "Trophy",
        include_bytes!("../assets/glyphs/trophy.png"),
    ),
    (
        "video",
        "Video",
        include_bytes!("../assets/glyphs/video.png"),
    ),
];

const TILE: &[u8] = include_bytes!("../assets/glyphs/_tile.png");

#[derive(Clone, Copy)]
pub struct Style {
    pub name: &'static str,
    pub top: [u8; 3],
    pub bottom: [u8; 3],
    pub fg: [u8; 3],
    /// Translucent tile (frosted glass look).
    pub glass: bool,
    /// Each glyph uses its own signature colours.
    pub colorful: bool,
}

pub const STYLES: &[Style] = &[
    Style {
        name: "Colorful",
        top: [0, 0, 0],
        bottom: [0, 0, 0],
        fg: [255, 255, 255],
        glass: false,
        colorful: true,
    },
    Style {
        name: "Aurora",
        top: [124, 77, 255],
        bottom: [236, 72, 153],
        fg: [255, 255, 255],
        glass: false,
        colorful: false,
    },
    Style {
        name: "Ocean",
        top: [56, 189, 248],
        bottom: [30, 64, 175],
        fg: [255, 255, 255],
        glass: false,
        colorful: false,
    },
    Style {
        name: "Sunset",
        top: [253, 186, 116],
        bottom: [239, 68, 68],
        fg: [255, 255, 255],
        glass: false,
        colorful: false,
    },
    Style {
        name: "Mint",
        top: [52, 211, 153],
        bottom: [15, 118, 110],
        fg: [255, 255, 255],
        glass: false,
        colorful: false,
    },
    Style {
        name: "Rose",
        top: [255, 228, 230],
        bottom: [253, 164, 175],
        fg: [159, 18, 57],
        glass: false,
        colorful: false,
    },
    Style {
        name: "Graphite",
        top: [82, 82, 91],
        bottom: [24, 24, 27],
        fg: [255, 255, 255],
        glass: false,
        colorful: false,
    },
    Style {
        name: "Neon",
        top: [17, 17, 27],
        bottom: [9, 9, 14],
        fg: [34, 211, 238],
        glass: false,
        colorful: false,
    },
    Style {
        name: "Paper",
        top: [255, 255, 255],
        bottom: [226, 228, 233],
        fg: [31, 41, 55],
        glass: false,
        colorful: false,
    },
    Style {
        name: "Glass",
        top: [255, 255, 255],
        bottom: [210, 214, 230],
        fg: [255, 255, 255],
        glass: true,
        colorful: false,
    },
];

pub fn style(name: &str) -> Style {
    STYLES
        .iter()
        .copied()
        .find(|s| s.name.eq_ignore_ascii_case(name))
        .unwrap_or(STYLES[0])
}

/// Signature gradient for each glyph in the Colorful style.
fn signature(glyph: &str) -> ([u8; 3], [u8; 3]) {
    match glyph {
        "folder" | "archive" => ([96, 165, 250], [37, 99, 235]),
        "globe" | "cloud" => ([56, 189, 248], [2, 132, 199]),
        "chat" => ([129, 140, 248], [79, 70, 229]),
        "music" | "headphones" | "mic" => ([251, 113, 133], [225, 29, 72]),
        "gamepad" | "trophy" | "rocket" => ([74, 222, 128], [22, 163, 74]),
        "terminal" | "code" => ([82, 82, 91], [24, 24, 27]),
        "gear" | "shield" => ([161, 161, 170], [82, 82, 91]),
        "calculator" | "spreadsheet" => ([52, 211, 153], [5, 150, 105]),
        "mail" => ([96, 165, 250], [29, 78, 216]),
        "calendar" | "heart" => ([248, 113, 113], [220, 38, 38]),
        "camera" | "image" | "brush" => ([251, 191, 36], [234, 88, 12]),
        "play" | "video" => ([248, 113, 113], [185, 28, 28]),
        "document" | "pencil" | "book" => ([125, 211, 252], [59, 130, 246]),
        "presentation" | "bolt" => ([251, 146, 60], [234, 88, 12]),
        "bag" | "download" => ([45, 212, 191], [13, 148, 136]),
        "sparkle" | "star" => ([192, 132, 252], [124, 58, 237]),
        "monitor" => ([148, 163, 184], [71, 85, 105]),
        _ => ([167, 139, 250], [109, 40, 217]),
    }
}

/// Picks a glyph that fits an app from its name.
pub fn auto_glyph(name: &str) -> &'static str {
    let n = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| n.contains(w));
    if has(&["explorer", "files", "folder", "finder"]) && !has(&["internet explorer"]) {
        "folder"
    } else if has(&[
        "chrome", "edge", "firefox", "opera", "brave", "vivaldi", "browser", "safari", "internet",
    ]) {
        "globe"
    } else if has(&[
        "discord",
        "teams",
        "slack",
        "whatsapp",
        "telegram",
        "messenger",
        "signal",
        "skype",
        "chat",
    ]) && !has(&["chatgpt"])
    {
        "chat"
    } else if has(&[
        "spotify", "music", "itunes", "tidal", "deezer", "audio", "winamp", "foobar",
    ]) {
        "music"
    } else if has(&[
        "steam",
        "epic",
        "game",
        "xbox",
        "riot",
        "battle.net",
        "ubisoft",
        "ea app",
        "origin",
        "gog",
        "minecraft",
        "launcher",
        "valorant",
        "league of",
    ]) {
        "gamepad"
    } else if has(&[
        "terminal",
        "command prompt",
        "powershell",
        "bash",
        "cmd",
        "shell",
        "wsl",
        "ubuntu",
    ]) {
        "terminal"
    } else if has(&[
        "visual studio",
        "code",
        "git",
        "python",
        "idle",
        "jetbrains",
        "intellij",
        "pycharm",
        "android studio",
        "node",
        "sublime",
        "notepad++",
        "cursor",
    ]) {
        "code"
    } else if has(&[
        "setting",
        "control panel",
        "config",
        "manager",
        "nvidia",
        "amd",
        "afterburner",
        "signalrgb",
        "armoury",
        "utility",
    ]) {
        "gear"
    } else if has(&["calculator"]) {
        "calculator"
    } else if has(&["mail", "outlook", "thunderbird"]) {
        "mail"
    } else if has(&["calendar"]) {
        "calendar"
    } else if has(&["camera", "obs", "capture", "snip", "screenshot"]) {
        "camera"
    } else if has(&["photo", "image", "gallery", "lightroom"]) {
        "image"
    } else if has(&[
        "vlc",
        "player",
        "netflix",
        "youtube",
        "prime video",
        "disney",
        "media",
        "movies",
        "twitch",
        "plex",
    ]) {
        "play"
    } else if has(&["excel", "sheets", "spreadsheet"]) {
        "spreadsheet"
    } else if has(&["powerpoint", "slides", "keynote"]) {
        "presentation"
    } else if has(&[
        "word", "docs", "notepad", "wordpad", "pdf", "acrobat", "reader", "office",
    ]) {
        "document"
    } else if has(&["onenote", "notes", "obsidian", "notion", "sticky"]) {
        "pencil"
    } else if has(&["store", "shop", "amazon"]) {
        "bag"
    } else if has(&["torrent", "download", "installer", "update"]) {
        "download"
    } else if has(&["zip", "rar", "archive", "7-zip", "winrar", "breezip"]) {
        "archive"
    } else if has(&[
        "paint",
        "photoshop",
        "illustrator",
        "gimp",
        "krita",
        "figma",
        "design",
        "canva",
        "blender",
        "draw",
    ]) {
        "brush"
    } else if has(&[
        "claude",
        "chatgpt",
        "copilot",
        "gemini",
        " ai",
        "assistant",
        "click to do",
    ]) {
        "sparkle"
    } else if has(&["onedrive", "dropbox", "drive", "icloud", "cloud", "backup"]) {
        "cloud"
    } else if has(&[
        "defender",
        "security",
        "antivirus",
        "vpn",
        "password",
        "bitwarden",
        "1password",
        "malware",
    ]) {
        "shield"
    } else if has(&["record", "voice", "audacity", "podcast"]) {
        "mic"
    } else if has(&[
        "zoom",
        "meet",
        "webex",
        "video",
        "clipchamp",
        "premiere",
        "davinci",
    ]) {
        "video"
    } else if has(&[
        "book",
        "kindle",
        "dictionary",
        "learn",
        "school",
        "study",
        "anki",
    ]) {
        "book"
    } else if has(&["remote", "display", "monitor", "screen"]) {
        "monitor"
    } else if has(&["headphone", "sound", "volume", "equalizer"]) {
        "headphones"
    } else {
        "letter"
    }
}

fn decode_alpha(bytes: &[u8]) -> Vec<u8> {
    image::load_from_memory(bytes)
        .map(|i| i.to_rgba8().pixels().map(|p| p.0[3]).collect())
        .unwrap_or_else(|_| vec![0; 256 * 256])
}

fn tile_mask() -> &'static [u8] {
    static T: OnceLock<Vec<u8>> = OnceLock::new();
    T.get_or_init(|| decode_alpha(TILE))
}

/// The rounded app-tile shape at any size (alpha only).
pub fn tile_mask_sized(size: usize) -> Vec<u8> {
    if size == 256 {
        return tile_mask().to_vec();
    }
    let img = image::GrayImage::from_raw(256, 256, tile_mask().to_vec()).unwrap_or_default();
    image::imageops::resize(
        &img,
        size as u32,
        size as u32,
        image::imageops::FilterType::Triangle,
    )
    .into_raw()
}

fn font() -> Option<&'static ab_glyph::FontVec> {
    static F: OnceLock<Option<ab_glyph::FontVec>> = OnceLock::new();
    F.get_or_init(|| {
        ["seguisb.ttf", "segoeuib.ttf", "arialbd.ttf"]
            .iter()
            .find_map(|n| {
                let bytes =
                    std::fs::read(std::path::Path::new("C:\\Windows\\Fonts").join(n)).ok()?;
                ab_glyph::FontVec::try_from_vec(bytes).ok()
            })
    })
    .as_ref()
}

/// A 256×256 mask of one character, centred like the other glyphs.
fn letter_mask(ch: char) -> Vec<u8> {
    use ab_glyph::{Font, ScaleFont};
    let mut out = vec![0u8; 256 * 256];
    let Some(font) = font() else { return out };
    let scaled = font.as_scaled(150.0);
    let g = scaled.scaled_glyph(ch);
    if let Some(outlined) = font.outline_glyph(g) {
        let b = outlined.px_bounds();
        let ox = (256.0 - b.width()) / 2.0;
        let oy = (256.0 - b.height()) / 2.0;
        outlined.draw(|x, y, c| {
            let px = (ox + x as f32) as i32;
            let py = (oy + y as f32) as i32;
            if (0..256).contains(&px) && (0..256).contains(&py) {
                let i = (py * 256 + px) as usize;
                out[i] = out[i].max((c * 255.0) as u8);
            }
        });
    }
    out
}

fn glyph_mask(glyph: &str, letter: char) -> Vec<u8> {
    if glyph == "letter" {
        return letter_mask(letter.to_uppercase().next().unwrap_or('?'));
    }
    let bytes = GLYPHS
        .iter()
        .find(|g| g.0 == glyph)
        .map(|g| g.2)
        .unwrap_or(GLYPHS[0].2);
    decode_alpha(bytes)
}

fn lerp(a: u8, b: u8, t: f32) -> f32 {
    a as f32 + (b as f32 - a as f32) * t
}

/// Renders a 256×256 icon: gradient tile, soft glyph shadow, glyph, glass sheen.
pub fn render(glyph: &str, style_name: &str, letter: char) -> Rgba {
    const N: usize = 256;
    let st = style(style_name);
    let (top, bottom) = if st.colorful {
        signature(glyph)
    } else {
        (st.top, st.bottom)
    };
    let tile = tile_mask();
    let g = glyph_mask(glyph, letter);
    let mut px = vec![0u8; N * N * 4];
    for y in 0..N {
        let t = y as f32 / (N - 1) as f32;
        let bg = [
            lerp(top[0], bottom[0], t),
            lerp(top[1], bottom[1], t),
            lerp(top[2], bottom[2], t),
        ];
        // Glass sheen across the upper part.
        let sheen = if y < 120 {
            0.16 * (1.0 - y as f32 / 120.0)
        } else {
            0.0
        };
        for x in 0..N {
            let i = y * N + x;
            let ta = tile[i] as f32 / 255.0;
            if ta <= 0.0 {
                continue;
            }
            let shadow = if y >= 4 {
                g[i - 4 * N] as f32 / 255.0 * 0.22
            } else {
                0.0
            };
            let ga = g[i] as f32 / 255.0;
            let mut c = [0f32; 3];
            for k in 0..3 {
                let base = bg[k] * (1.0 - shadow);
                let base = base + (255.0 - base) * sheen;
                c[k] = base * (1.0 - ga) + st.fg[k] as f32 * ga;
            }
            let alpha = if st.glass {
                ta * (0.42 + 0.58 * ga)
            } else {
                ta
            };
            let o = i * 4;
            px[o] = c[0].clamp(0.0, 255.0) as u8;
            px[o + 1] = c[1].clamp(0.0, 255.0) as u8;
            px[o + 2] = c[2].clamp(0.0, 255.0) as u8;
            px[o + 3] = (alpha * 255.0) as u8;
        }
    }
    Rgba {
        width: N,
        height: N,
        pixels: px,
        premultiplied: false,
    }
}

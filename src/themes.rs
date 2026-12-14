//! Icon style presets backed by popular open-source icon themes on GitHub.
//!
//! Each theme's list of icon names (with aliases already resolved) is built into
//! Mirage, so matching an app is instant; the SVG itself is downloaded from GitHub the
//! first time it's needed and cached under %LOCALAPPDATA%\Mirage.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::platform::shell::Rgba;
use crate::platform::sys;

pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    repo: &'static str,
    branch: &'static str,
    dir: &'static str,
    index: &'static str,
}

pub const THEMES: &[Theme] = &[
    Theme {
        id: "whitesur",
        name: "macOS Big Sur",
        blurb: "WhiteSur — rounded, glossy macOS-style app icons",
        repo: "vinceliuice/WhiteSur-icon-theme",
        branch: "master",
        dir: "src/apps/scalable",
        index: include_str!("../assets/themes/whitesur.txt"),
    },
    Theme {
        id: "mactahoe",
        name: "macOS Tahoe",
        blurb: "MacTahoe — the newest macOS look",
        repo: "vinceliuice/MacTahoe-icon-theme",
        branch: "main",
        dir: "src/apps/scalable",
        index: include_str!("../assets/themes/mactahoe.txt"),
    },
    Theme {
        id: "fluent",
        name: "Windows 11 Fluent",
        blurb: "Fluent — soft, colourful Windows 11-style icons",
        repo: "vinceliuice/Fluent-icon-theme",
        branch: "master",
        dir: "src/scalable/apps",
        index: include_str!("../assets/themes/fluent.txt"),
    },
    Theme {
        id: "papirus",
        name: "Papirus",
        blurb: "Papirus — clean, flat circles and shapes",
        repo: "PapirusDevelopmentTeam/papirus-icon-theme",
        branch: "master",
        dir: "Papirus/64x64/apps",
        index: include_str!("../assets/themes/papirus.txt"),
    },
    Theme {
        id: "colloid",
        name: "Colloid",
        blurb: "Colloid — modern rounded squares",
        repo: "vinceliuice/Colloid-icon-theme",
        branch: "main",
        dir: "src/apps/scalable",
        index: include_str!("../assets/themes/colloid.txt"),
    },
    Theme {
        id: "telacircle",
        name: "Tela Circle",
        blurb: "Tela Circle — every icon in a circle",
        repo: "vinceliuice/Tela-circle-icon-theme",
        branch: "master",
        dir: "src/scalable/apps",
        index: include_str!("../assets/themes/telacircle.txt"),
    },
];

pub fn theme(id: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.id == id)
}

/// lower-cased name -> real file name, per theme.
fn index(t: &Theme) -> &'static HashMap<String, String> {
    static CACHE: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();
    let all = CACHE.get_or_init(|| {
        THEMES
            .iter()
            .map(|t| {
                let mut m = HashMap::new();
                for line in t.index.lines() {
                    match line.split_once('>') {
                        Some((alias, real)) => {
                            m.entry(alias.to_lowercase())
                                .or_insert_with(|| real.to_string());
                        }
                        None if !line.is_empty() => {
                            m.insert(line.to_lowercase(), line.to_string());
                        }
                        None => {}
                    }
                }
                (t.id, m)
            })
            .collect()
    });
    &all[t.id]
}

/// Linux icon names worth trying for common Windows apps.
const ALIASES: &[(&[&str], &[&str])] = &[
    (
        &["file explorer", "explorer"],
        &[
            "system-file-manager",
            "org.gnome.nautilus",
            "nautilus",
            "file-manager",
        ],
    ),
    (
        &["microsoft edge", "msedge"],
        &["microsoft-edge", "msedge", "com.microsoft.edge"],
    ),
    (&["google chrome", "chrome"], &["google-chrome", "chrome"]),
    (&["firefox"], &["firefox"]),
    (&["brave"], &["brave-browser", "brave"]),
    (&["opera gx", "opera"], &["opera", "opera-gx"]),
    (
        &["settings"],
        &[
            "preferences-system",
            "org.gnome.settings",
            "gnome-settings",
            "systemsettings",
        ],
    ),
    (
        &["control panel"],
        &[
            "preferences-desktop",
            "gnome-control-center",
            "systemsettings",
        ],
    ),
    (
        &["microsoft store", "store"],
        &[
            "gnome-software",
            "org.gnome.software",
            "software-store",
            "plasmadiscover",
        ],
    ),
    (
        &["calculator"],
        &[
            "accessories-calculator",
            "org.gnome.calculator",
            "gnome-calculator",
            "kcalc",
        ],
    ),
    (
        &["calendar"],
        &[
            "org.gnome.calendar",
            "gnome-calendar",
            "office-calendar",
            "calendar",
        ],
    ),
    (&["outlook"], &["ms-outlook", "outlook", "mail-client"]),
    (&["mail"], &["mail-client", "internet-mail"]),
    (
        &[
            "windows terminal",
            "terminal",
            "command prompt",
            "git bash",
            "git cmd",
        ],
        &[
            "utilities-terminal",
            "org.gnome.terminal",
            "gnome-terminal",
            "terminal",
            "konsole",
        ],
    ),
    (&["powershell"], &["powershell", "utilities-terminal"]),
    (&["notepad++"], &["notepad++", "accessories-text-editor"]),
    (
        &["notepad"],
        &[
            "accessories-text-editor",
            "org.gnome.texteditor",
            "gedit",
            "text-editor",
        ],
    ),
    (
        &["task manager"],
        &[
            "utilities-system-monitor",
            "gnome-system-monitor",
            "org.gnome.systemmonitor",
        ],
    ),
    (
        &["photos"],
        &["org.gnome.eog", "eog", "gnome-photos", "image-viewer"],
    ),
    (
        &["camera"],
        &["org.gnome.snapshot", "cheese", "camera-app", "camera"],
    ),
    (
        &["snipping tool"],
        &["org.gnome.screenshot", "gnome-screenshot"],
    ),
    (
        &["media player", "films & tv", "movies & tv"],
        &["multimedia-video-player", "org.gnome.totem", "totem"],
    ),
    (&["clock", "alarms"], &["org.gnome.clocks", "gnome-clocks"]),
    (&["weather"], &["org.gnome.weather", "weather"]),
    (&["maps"], &["org.gnome.maps", "maps"]),
    (&["word"], &["ms-word"]),
    (&["excel"], &["ms-excel"]),
    (&["powerpoint"], &["ms-powerpoint"]),
    (&["onenote"], &["ms-onenote", "onenote"]),
    (&["access"], &["ms-access"]),
    (&["teams"], &["teams", "teams-for-linux", "ms-teams"]),
    (
        &["visual studio code", "vs code", "vscode"],
        &["visual-studio-code", "vscode", "com.visualstudio.code"],
    ),
    (&["visual studio"], &["visual-studio", "visualstudio"]),
    (&["github desktop"], &["github-desktop"]),
    (&["git gui", "git"], &["git", "git-gui"]),
    (&["idle", "python"], &["python", "python3", "idle"]),
    (&["obs studio", "obs"], &["com.obsproject.studio", "obs"]),
    (&["epic games"], &["epic-games", "epicgameslauncher"]),
    (&["battle.net"], &["battle.net", "battlenet"]),
    (&["ea app", "ea"], &["ea", "origin"]),
    (&["ubisoft connect"], &["ubisoft-connect", "uplay"]),
    (&["xbox"], &["xbox"]),
    (&["utorrent", "bittorrent"], &["utorrent", "bittorrent"]),
    (
        &["7-zip", "winrar", "breezip", "archive"],
        &[
            "7zip",
            "org.gnome.fileroller",
            "file-roller",
            "ark",
            "archive-manager",
        ],
    ),
    (&["nvidia"], &["nvidia-settings", "nvidia"]),
    (&["signalrgb"], &["signalrgb"]),
    (&["chatgpt"], &["chatgpt", "openai"]),
    (&["claude"], &["claude"]),
    (
        &["whatsapp"],
        &["whatsapp", "com.github.eneshecan.whatsappfordesktop"],
    ),
    (&["telegram"], &["telegram", "org.telegram.desktop"]),
    (&["recycle bin"], &["user-trash-full", "user-trash"]),
    (&["get help", "tips"], &["help-browser"]),
];

/// Names to look for, most specific first.
pub fn candidates(app_name: &str, exe_stem: Option<&str>) -> Vec<String> {
    let n = app_name.to_lowercase();
    let mut out: Vec<String> = Vec::new();
    let mut push = |s: String| {
        if !s.is_empty() && !out.contains(&s) {
            out.push(s);
        }
    };
    let words: Vec<String> = n
        .replace(['(', ')', '[', ']', ':', ',', '®', '™'], " ")
        .split_whitespace()
        .filter(|w| {
            !matches!(
                *w,
                "microsoft"
                    | "app"
                    | "desktop"
                    | "for"
                    | "windows"
                    | "the"
                    | "x64"
                    | "x86"
                    | "64-bit"
                    | "32-bit"
            )
        })
        .map(str::to_string)
        .collect();
    // Known Windows-to-icon-theme names first, then the app's own name.
    let core = words.join(" ");
    for (keys, names) in ALIASES {
        let hit = |k: &&str| {
            core == *k
                || n == *k
                || n.starts_with(&format!("{k} "))
                || (k.len() > 5 && n.contains(*k))
        };
        if keys.iter().any(hit) {
            for name in names.iter() {
                push(name.to_string());
            }
        }
    }
    // A bare name that collides with a system icon ("access" = accessibility) is skipped.
    const AMBIGUOUS: &[&str] = &[
        "access", "files", "run", "help", "tips", "store", "photos", "camera", "music", "video",
        "mail", "news", "maps", "phone", "people", "clock",
    ];
    let mut push_name = |s: String| {
        if !AMBIGUOUS.contains(&s.as_str()) {
            push(s);
        }
    };
    if !words.is_empty() {
        push_name(words.join("-"));
        push_name(words.join(""));
    }
    push_name(n.replace(' ', "-"));
    if let Some(stem) = exe_stem {
        push(stem.to_lowercase());
    }
    if let Some(first) = words
        .first()
        .filter(|w| w.len() >= 4 && !AMBIGUOUS.contains(&w.as_str()))
    {
        push(first.clone());
    }
    out
}

/// The real icon name for an app in a theme, if it has one.
pub fn find(theme_id: &str, app_name: &str, exe_stem: Option<&str>) -> Option<String> {
    let t = theme(theme_id)?;
    let idx = index(t);
    candidates(app_name, exe_stem)
        .into_iter()
        .find_map(|c| idx.get(&c).cloned())
}

/// The real file name for an icon name (or alias) in a theme.
pub fn resolve(theme_id: &str, name: &str) -> Option<String> {
    index(theme(theme_id)?).get(&name.to_lowercase()).cloned()
}

/// Icon names in a theme that contain `query` (for manual search).
pub fn search(theme_id: &str, query: &str, limit: usize) -> Vec<String> {
    let Some(t) = theme(theme_id) else {
        return vec![];
    };
    let q = query.to_lowercase().replace(' ', "-");
    if q.len() < 2 {
        return vec![];
    }
    let mut hits: Vec<String> = index(t)
        .iter()
        .filter(|(k, _)| k.contains(&q))
        .map(|(_, real)| real.clone())
        .collect();
    hits.sort_by_key(|h| (!h.to_lowercase().starts_with(&q), h.len()));
    hits.dedup();
    hits.truncate(limit);
    hits
}

fn svg_file(t: &Theme, real: &str) -> Option<PathBuf> {
    let dir = crate::online::local_dir().join("themes").join(t.id);
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join(format!("{real}.svg"));
    if file.is_file() {
        return Some(file);
    }
    let url = format!(
        "https://raw.githubusercontent.com/{}/{}/{}/{}.svg",
        t.repo, t.branch, t.dir, real
    );
    if sys::download(&url, &file) && file.is_file() {
        Some(file)
    } else {
        let _ = std::fs::remove_file(&file);
        None
    }
}

pub fn render(theme_id: &str, real: &str, size: u32) -> Option<Rgba> {
    let t = theme(theme_id)?;
    let data = std::fs::read(svg_file(t, real)?).ok()?;
    let pixels = crate::online::render_svg(&data, size, 0.03)?;
    Some(Rgba {
        width: size as usize,
        height: size as usize,
        pixels,
        premultiplied: false,
    })
}

/// Renders a theme icon at full size and saves it as a PNG; returns the file.
pub fn save(theme_id: &str, real: &str) -> Option<PathBuf> {
    let img = render(theme_id, real, 256)?;
    let dir = crate::online::local_dir()
        .join("themes")
        .join(theme_id)
        .join("png");
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join(format!("{real}.png"));
    image::RgbaImage::from_raw(256, 256, img.pixels)?
        .save_with_format(&file, image::ImageFormat::Png)
        .ok()?;
    Some(file)
}

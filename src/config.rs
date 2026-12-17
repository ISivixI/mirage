//! User settings, persisted as JSON in %APPDATA%\Mirage\config.json.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskbarMode {
    /// Hide the Windows taskbar completely while Mirage runs.
    Hide,
    /// Switch the Windows taskbar to auto-hide.
    AutoHide,
    /// Leave the taskbar alone.
    Keep,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Bottom,
    Left,
    Right,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    None,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Auto,
    Light,
    Dark,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortMode {
    Alphabetical,
    MostUsed,
    Custom,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchpadBackground {
    /// Your desktop, blurred and tinted (macOS style).
    BlurredDesktop,
    /// Your desktop, tinted but sharp.
    TintedDesktop,
    /// The wallpaper alone, blurred.
    Wallpaper,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndicatorStyle {
    Dot,
    Bar,
    None,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Hotkey {
    pub enabled: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub key: String,
}

impl Default for Hotkey {
    fn default() -> Self {
        Self {
            enabled: true,
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
            key: "Space".into(),
        }
    }
}

impl Hotkey {
    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.win {
            parts.push("Win");
        }
        parts.push(&self.key);
        parts.join(" + ")
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct General {
    pub taskbar_mode: TaskbarMode,
    pub start_with_windows: bool,
    pub launchpad_hotkey: Hotkey,
    pub hot_corner: Corner,
    pub hide_in_fullscreen: bool,
    /// Keep maximized windows from covering the dock and menu bar.
    pub reserve_space: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            taskbar_mode: TaskbarMode::Hide,
            start_with_windows: false,
            launchpad_hotkey: Hotkey::default(),
            hot_corner: Corner::None,
            hide_in_fullscreen: true,
            reserve_space: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct DockCfg {
    pub position: Edge,
    pub icon_size: f32,
    pub magnification: bool,
    /// Size of the hovered icon relative to the resting size.
    pub magnification_scale: f32,
    /// How many neighbouring icons the magnification wave reaches.
    pub magnification_range: f32,
    pub autohide: bool,
    /// Slide away (and give the space to the app) while a maximized window is in use.
    pub hide_when_maximized: bool,
    pub autohide_delay_ms: u32,
    pub indicator: IndicatorStyle,
    pub show_running_apps: bool,
    pub show_launchpad: bool,
    pub show_trash: bool,
    /// Control Center button in the dock.
    pub show_control_center: bool,
    pub show_labels: bool,
    pub bounce_on_launch: bool,
    pub minimize_on_click: bool,
    pub icon_shadow: bool,
    /// Gap between the dock and the screen edge.
    pub margin: f32,
    pub padding: f32,
    pub spacing: f32,
    /// Stretch the dock across the full screen width (Windows-taskbar style).
    pub full_width: bool,
}

impl Default for DockCfg {
    fn default() -> Self {
        Self {
            position: Edge::Bottom,
            icon_size: 50.0,
            magnification: true,
            magnification_scale: 1.7,
            magnification_range: 2.6,
            autohide: false,
            hide_when_maximized: true,
            autohide_delay_ms: 350,
            indicator: IndicatorStyle::Dot,
            show_running_apps: true,
            show_launchpad: true,
            show_trash: true,
            show_control_center: true,
            show_labels: true,
            bounce_on_launch: true,
            minimize_on_click: true,
            icon_shadow: true,
            margin: 6.0,
            padding: 7.0,
            spacing: 6.0,
            full_width: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockFont {
    Anurati,
    Poppins,
    SegoeUi,
    SegoeUiLight,
    Bahnschrift,
    Consolas,
    Orbitron,
    Michroma,
    Audiowide,
    BebasNeue,
    Righteous,
    Quicksand,
    SpaceMono,
    MajorMono,
    Monoton,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateStyle {
    /// 10 OCT 2026
    Text,
    /// 10 OCTOBER 2026
    Long,
    /// 10.10.2026
    Numeric,
    /// 10/10/2026
    NumericUs,
}

/// One line of the desktop clock (weekday, date or time).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ClockLine {
    pub enabled: bool,
    pub font: ClockFont,
    /// 0..1 slider; 0.5 = the reference size. Maps to 0.25x..4x.
    pub size: f32,
    /// 0..1 slider for letter spacing; 0.5 = reference.
    pub spacing: f32,
    pub color: [u8; 4],
    pub prefix: String,
    pub suffix: String,
}

impl Default for ClockLine {
    fn default() -> Self {
        Self {
            enabled: true,
            font: ClockFont::Poppins,
            size: 0.5,
            spacing: 0.5,
            color: [255, 255, 255, 255],
            prefix: String::new(),
            suffix: String::new(),
        }
    }
}

/// The "Modern Clock" desktop widget.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ClockCfg {
    pub enabled: bool,
    /// Centre of the clock as a fraction of the screen (0..1).
    pub x: f32,
    pub y: f32,
    pub weekday: ClockLine,
    pub date: ClockLine,
    pub time: ClockLine,
    pub weekday_long: bool,
    pub date_style: DateStyle,
    pub time_24h: bool,
    /// Colour every line with the accent colour instead of its own colour.
    pub use_accent: bool,
    /// Soft shadow behind the text (helps on light wallpapers).
    pub shadow: bool,
}

impl Default for ClockCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            x: 0.5,
            y: 0.5,
            weekday: ClockLine {
                font: ClockFont::Anurati,
                ..Default::default()
            },
            date: ClockLine::default(),
            time: ClockLine {
                prefix: "-".into(),
                suffix: "-".into(),
                ..Default::default()
            },
            weekday_long: true,
            date_style: DateStyle::Text,
            time_24h: false,
            use_accent: false,
            shadow: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct LaunchpadCfg {
    pub columns: u32,
    pub rows: u32,
    pub icon_size: f32,
    pub show_labels: bool,
    pub label_size: f32,
    pub background: LaunchpadBackground,
    pub background_dim: f32,
    pub sort: SortMode,
    pub hide_uninstallers: bool,
    /// Hide system tools, documentation, developer prompts and other clutter.
    pub hide_clutter: bool,
    /// Only show everyday essentials (plus anything added with +).
    pub essentials_only: bool,
    /// Show each app on a translucent card.
    pub cards: bool,
    pub close_after_launch: bool,
    pub animate: bool,
}

impl Default for LaunchpadCfg {
    fn default() -> Self {
        Self {
            columns: 7,
            rows: 5,
            icon_size: 66.0,
            show_labels: true,
            label_size: 13.0,
            background: LaunchpadBackground::BlurredDesktop,
            background_dim: 0.28,
            sort: SortMode::Alphabetical,
            hide_uninstallers: true,
            hide_clutter: true,
            essentials_only: true,
            cards: true,
            close_after_launch: true,
            animate: true,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Appearance {
    pub theme: ThemeMode,
    /// Dock / menu bar glass tint; None = derived from light/dark theme.
    pub tint: Option<[u8; 3]>,
    pub dock_opacity: f32,
    pub menubar_opacity: f32,
    pub corner_radius: f32,
    pub border: bool,
    pub accent: [u8; 3],
    pub ui_scale: f32,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Auto,
            tint: None,
            dock_opacity: 0.62,
            menubar_opacity: 0.55,
            corner_radius: 20.0,
            border: true,
            accent: [10, 132, 255],
            ui_scale: 1.0,
        }
    }
}

/// Something kept in the dock.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Pin {
    /// "app:<parsing name>" for entries from Start's app list, "path:<file>" for anything else.
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub apps: Vec<String>,
}

/// An icon from Mirage's built-in library.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LibIcon {
    pub glyph: String,
    pub style: String,
}

/// Something added to Launchpad that isn't in Start's app list (a game, shortcut, program).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ExtraApp {
    pub id: String,
    pub name: String,
    /// Where its icon comes from: an image file or anything the shell can give an icon for.
    #[serde(default)]
    pub icon: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub dock: DockCfg,
    pub clock: ClockCfg,
    pub launchpad: LaunchpadCfg,
    pub appearance: Appearance,
    pub pinned: Vec<Pin>,
    pub folders: Vec<Folder>,
    pub hidden_apps: Vec<String>,
    pub renames: BTreeMap<String, String>,
    pub custom_icons: BTreeMap<String, String>,
    /// Per-app picks from the icon library ("original" glyph = keep the app's own icon).
    pub library_icons: BTreeMap<String, LibIcon>,
    /// Library style applied to every app that has no individual pick.
    pub icon_pack: Option<String>,
    /// Icon style preset last applied ("whitesur", "logos", … or None for originals).
    pub icon_preset: Option<String>,
    /// Apps whose current icon came from the preset (replaced when the preset changes).
    pub preset_icons: std::collections::BTreeSet<String>,
    /// When a preset has no icon for an app, use its brand logo from Iconify instead.
    pub icon_fill_gaps: bool,
    /// Background behind downloaded brand logos.
    pub logo_tile: crate::online::Tile,
    /// Apps added to Launchpad by hand (games, shortcuts, programs).
    pub launchpad_extra: Vec<ExtraApp>,
    /// Start-menu apps the user chose to show even though the clutter filter hides them.
    pub launchpad_shown: Vec<String>,
    pub launch_counts: BTreeMap<String, u32>,
    /// Launchpad order when sort == Custom (app ids and folder ids).
    pub launchpad_order: Vec<String>,
    pub first_run_done: bool,
    /// The first-run setup has been completed (or skipped).
    pub setup_done: bool,
    /// Mirage version that last ran setup; a new feature version shows setup again once.
    pub setup_version: String,
    /// Settings format version, for one-time upgrades of older config files.
    pub version: u32,
    /// Taskbar auto-hide state before Mirage changed it, kept so a crash can be undone.
    pub original_taskbar_autohide: Option<bool>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: General::default(),
            dock: DockCfg::default(),
            clock: ClockCfg::default(),
            launchpad: LaunchpadCfg::default(),
            appearance: Appearance::default(),
            pinned: Vec::new(),
            folders: Vec::new(),
            hidden_apps: Vec::new(),
            renames: BTreeMap::new(),
            custom_icons: BTreeMap::new(),
            library_icons: BTreeMap::new(),
            icon_pack: None,
            icon_preset: None,
            preset_icons: Default::default(),
            icon_fill_gaps: true,
            logo_tile: crate::online::Tile::Light,
            launchpad_extra: Vec::new(),
            launchpad_shown: Vec::new(),
            launch_counts: BTreeMap::new(),
            launchpad_order: Vec::new(),
            first_run_done: false,
            setup_done: false,
            setup_version: String::new(),
            version: CONFIG_VERSION,
            original_taskbar_autohide: None,
        }
    }
}

pub fn config_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Mirage")
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub const CONFIG_VERSION: u32 = 5;

impl Config {
    pub fn load() -> Self {
        let mut cfg: Config = std::fs::read_to_string(config_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if cfg.version < 2 {
            // v2: compact Launchpad grid and the Essentials-only view.
            let d = LaunchpadCfg::default();
            cfg.launchpad.columns = d.columns;
            cfg.launchpad.rows = d.rows;
            cfg.launchpad.icon_size = d.icon_size;
            cfg.launchpad.essentials_only = true;
        }
        if cfg.version < 3 {
            // v3: medium-size Launchpad with app cards.
            let d = LaunchpadCfg::default();
            cfg.launchpad.columns = d.columns;
            cfg.launchpad.rows = d.rows;
            cfg.launchpad.icon_size = d.icon_size;
            cfg.launchpad.cards = true;
        }
        if cfg.version < 5 {
            // v5: show setup once more so the new Clock step can be chosen.
            cfg.setup_done = false;
        }
        // Setup shows again for a new feature version (0.1 -> 0.2), not for bug fixes.
        let minor = |v: &str| v.split('.').take(2).collect::<Vec<_>>().join(".");
        if minor(&cfg.setup_version) != minor(env!("CARGO_PKG_VERSION")) {
            cfg.setup_done = false;
        }
        cfg.version = CONFIG_VERSION;
        cfg
    }

    pub fn save(&self) {
        let dir = config_dir();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(s) = serde_json::to_string_pretty(self) {
            // Write then rename so a crash never leaves a half-written file.
            let tmp = dir.join("config.json.tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(&tmp, config_path());
            }
        }
    }

    pub fn display_name(&self, id: &str, fallback: &str) -> String {
        self.renames
            .get(id)
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    }

    pub fn is_pinned(&self, id: &str) -> bool {
        self.pinned.iter().any(|p| p.id == id)
    }

    pub fn folder_of(&self, app_id: &str) -> Option<usize> {
        self.folders
            .iter()
            .position(|f| f.apps.iter().any(|a| a == app_id))
    }
}

pub fn app_id(parsing: &str) -> String {
    format!("app:{parsing}")
}
pub fn path_id(path: &str) -> String {
    format!("path:{path}")
}

pub fn url_id(url: &str) -> String {
    format!("url:{url}")
}

pub enum Target<'a> {
    App(&'a str),
    Path(&'a str),
    /// A launch URL such as steam://rungameid/123.
    Url(&'a str),
}

pub fn parse_id(id: &str) -> Target<'_> {
    if let Some(p) = id.strip_prefix("app:") {
        Target::App(p)
    } else if let Some(u) = id.strip_prefix("url:") {
        Target::Url(u)
    } else {
        Target::Path(id.strip_prefix("path:").unwrap_or(id))
    }
}

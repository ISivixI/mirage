//! The eframe application: owns config + state, hosts the dock (root window),
//! and spawns the menu bar, Launchpad and Settings as extra native windows.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use egui::{
    ColorImage, TextureHandle, TextureId, TextureOptions, ViewportBuilder, ViewportCommand,
    ViewportId,
};

use crate::config::{self, parse_id, Config, Corner, Edge, Pin, Target, TaskbarMode};
use crate::platform::shell::{self, AppEntry, Rgba};
use crate::platform::sys::{self, HotkeySpec, Hwnd, MenuItem, Monitor, WinInfo};
use crate::services::{BackdropKind, IconSource, Live, Services};
use crate::theme::{self, Palette};
use crate::{dock, launchpad, settings};

pub const DOCK_TITLE: &str = "Mirage Dock";
pub const SETTINGS_TITLE: &str = "Mirage Settings";

pub const LAUNCHPAD_ID: &str = "special:launchpad";
pub const CONTROL_CENTER_ID: &str = "special:control-center";
pub const TRASH_ID: &str = "special:trash";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemKind {
    Launchpad,
    ControlCenter,
    Pinned(usize),
    Running,
    Separator,
    Trash,
}

#[derive(Clone, Debug)]
pub struct DockItem {
    pub id: String,
    pub name: String,
    pub kind: ItemKind,
    pub windows: Vec<WinInfo>,
}

/// Things the UI asks for; executed after drawing so menus/dialogs never fight the borrow checker.
pub enum Action {
    Click(DockItem),
    Launch(String),
    ItemMenu(DockItem),
    DockMenu,
    TrashMenu,
    CloseLaunchpad,
    Pin { id: String, name: String },
    Unpin(String),
    MovePin { from: usize, to: usize },
    PickIcon(String),
    AddToLaunchpadFromFile,
    ToggleTaskbarPeek,
    Quit,
    Uninstall,
}

#[derive(Default)]
struct OwnWindows {
    dock: Option<Hwnd>,
    clock: Option<Hwnd>,
}

/// (menu bar reservation, dock reservation) as (edge, thickness px).
type AppBarKey = (Option<(u32, i32)>, Option<(u32, i32)>);

/// What has been pushed to Windows already, so side effects only run on change.
#[derive(Default, PartialEq, Clone)]
struct Applied {
    hotkey: Option<Option<HotkeySpec>>,
    start_with_windows: Option<bool>,
    taskbar_mode: Option<TaskbarMode>,
    menu_dark: Option<bool>,
    appbars: Option<AppBarKey>,
    visuals: Option<(bool, u32, [u8; 3])>,
}

pub struct Mirage {
    pub cfg: Config,
    saved_cfg: Config,
    dirty_since: Option<Instant>,
    pub services: Services,
    pub catalog: Vec<AppEntry>,
    by_parsing: HashMap<String, usize>,
    by_exe: HashMap<String, usize>,
    by_aumid: HashMap<String, usize>,
    catalog_time: Option<Instant>,
    textures: HashMap<String, Option<TextureHandle>>,
    pending_icons: HashSet<String>,
    pub wallpaper: Option<TextureHandle>,
    wallpaper_path: Option<String>,
    /// Blurred snapshot of the desktop taken as Launchpad opens.
    pub desktop_backdrop: Option<TextureHandle>,
    region: Option<Vec<[i32; 4]>>,
    pub monitor: Monitor,
    pub palette: Palette,
    system_dark: bool,
    last_theme_check: Instant,
    pub live: Live,
    pub dock: dock::DockState,
    pub launchpad: launchpad::LaunchpadState,
    pub show_launchpad: bool,
    /// Apps found by the "Add apps" panel (None until the first scan finishes).
    pub discovered: Option<Vec<crate::discover::Found>>,
    pub show_settings: bool,
    pub settings: settings::SettingsState,
    pub control: crate::control::ControlState,
    /// Set when the user confirmed Uninstall; shutdown cleans up instead of saving.
    uninstalling: bool,
    /// What the desktop clock window draws (shared with its own repaint loop).
    clock_state: std::sync::Arc<std::sync::Mutex<(config::ClockCfg, egui::Color32, f32)>>,
    last_clock_place: Instant,
    /// Window region the clock asked for, and the one applied.
    clock_region: std::sync::Arc<std::sync::Mutex<Option<[i32; 4]>>>,
    clock_region_applied: Option<[i32; 4]>,
    pub setup: crate::setup::SetupState,
    logo: Option<TextureHandle>,
    pub actions: Vec<Action>,
    hwnds: OwnWindows,
    placed: HashMap<&'static str, [i32; 4]>,
    applied: Applied,
    pub taskbar_peek: bool,
    corner_armed: bool,
    last_appbar_check: Instant,
    ctx: egui::Context,
    launchpad_activate: bool,
    last_frame: Option<Instant>,
    frame_interval: Duration,
    link_targets: HashMap<String, Option<String>>,
    icon_px: i32,
}

impl Mirage {
    pub fn new(cc: &eframe::CreationContext<'_>, cfg: Config) -> Self {
        let ctx = cc.egui_ctx.clone();
        theme::install_fonts(&ctx);
        let services = Services::start(ctx.clone());
        services.refresh_catalog();
        let system_dark = sys::system_dark_mode();
        let palette = Palette::new(&cfg.appearance, system_dark);
        let monitor = sys::primary_monitor();
        let icon_px = icon_pixels(&cfg, &monitor);
        Self {
            saved_cfg: cfg.clone(),
            cfg,
            dirty_since: None,
            services,
            catalog: Vec::new(),
            by_parsing: HashMap::new(),
            by_exe: HashMap::new(),
            by_aumid: HashMap::new(),
            catalog_time: None,
            textures: HashMap::new(),
            pending_icons: HashSet::new(),
            wallpaper: None,
            wallpaper_path: None,
            desktop_backdrop: None,
            region: None,
            monitor,
            palette,
            system_dark,
            last_theme_check: Instant::now(),
            live: Live::default(),
            dock: dock::DockState::default(),
            launchpad: launchpad::LaunchpadState::default(),
            show_launchpad: false,
            discovered: None,
            show_settings: false,
            settings: settings::SettingsState::default(),
            control: Default::default(),
            uninstalling: false,
            clock_state: Default::default(),
            last_clock_place: Instant::now(),
            clock_region: Default::default(),
            clock_region_applied: None,
            setup: Default::default(),
            logo: None,
            actions: Vec::new(),
            hwnds: OwnWindows::default(),
            placed: HashMap::new(),
            applied: Applied::default(),
            taskbar_peek: false,
            corner_armed: true,
            last_appbar_check: Instant::now(),
            ctx: ctx.clone(),
            launchpad_activate: false,
            last_frame: None,
            frame_interval: Duration::from_secs_f64(1.0 / sys::refresh_rate() as f64),
            link_targets: HashMap::new(),
            icon_px,
        }
    }

    // ------------------------------------------------------------------
    // Geometry (physical pixels on the primary monitor)
    // ------------------------------------------------------------------

    pub fn ppp(&self) -> f32 {
        self.monitor.scale * self.cfg.appearance.ui_scale
    }

    /// Thickness of the dock body itself (what maximized windows should stay clear of).
    pub fn dock_reserved_pts(&self) -> f32 {
        let d = &self.cfg.dock;
        d.icon_size + d.padding * 2.0 + d.margin
    }

    /// The dock's window covers the whole monitor (it also hosts Launchpad); a window
    /// region limits drawing and clicks to the dock itself. It is 1px short at the top so
    /// Windows never mistakes it for a fullscreen app (which would mute notifications).
    pub fn dock_window_rect(&self) -> [i32; 4] {
        let m = self.monitor;
        [m.x, m.y + 1, m.w, m.h - 1]
    }

    /// The strip along the dock's edge where pointer movement matters (physical px).
    fn dock_zone_rect(&self) -> [i32; 4] {
        let d = &self.cfg.dock;
        let m = self.monitor;
        let mag = if d.magnification {
            d.magnification_scale.max(1.0)
        } else {
            1.0
        };
        let mut thick = d.icon_size * mag + d.padding * 2.0 + d.margin + 46.0;
        if d.position != Edge::Bottom {
            thick += 200.0;
        }
        let t = (thick * self.ppp()).ceil() as i32;
        match d.position {
            Edge::Bottom => [m.x, m.y + m.h - t, m.w, t],
            Edge::Left => [m.x, m.y, t, m.h],
            Edge::Right => [m.x + m.w - t, m.y, t, m.h],
        }
    }

    /// Limits drawing/clicks of the dock window to these rects (physical px, window-relative).
    pub fn set_region(&mut self, rects: Vec<[i32; 4]>) {
        let h = self.dock_hwnd();
        if h != 0 && self.region.as_ref() != Some(&rects) {
            sys::set_window_region(h, &rects);
            self.region = Some(rects);
        }
    }

    /// Converts a point rect of the dock window into window-relative pixels.
    pub fn px_rect(&self, r: egui::Rect) -> [i32; 4] {
        let ppp = self.ctx.pixels_per_point();
        let px = |v: f32| (v * ppp).round() as i32;
        [
            px(r.left()),
            px(r.top()) + 1,
            px(r.right()),
            px(r.bottom()) + 1,
        ]
    }

    pub fn placed_rect(&self, which: &'static str) -> Option<[i32; 4]> {
        self.placed.get(which).copied()
    }

    fn place(&mut self, which: &'static str, h: Option<Hwnd>, r: [i32; 4]) {
        let Some(h) = h else { return };
        if self.placed.get(which) != Some(&r) {
            sys::place_window(h, r[0], r[1], r[2], r[3], true);
            self.placed.insert(which, r);
        }
    }

    pub fn dock_hwnd(&self) -> Hwnd {
        self.hwnds.dock.unwrap_or(0)
    }

    // ------------------------------------------------------------------
    // Catalogue & identity
    // ------------------------------------------------------------------

    fn set_catalog(&mut self, apps: Vec<AppEntry>) {
        self.by_parsing.clear();
        self.by_exe.clear();
        self.by_aumid.clear();
        for (i, a) in apps.iter().enumerate() {
            self.by_parsing.insert(a.parsing.to_lowercase(), i);
            if let Some(e) = &a.exe {
                self.by_exe.entry(e.clone()).or_insert(i);
            }
            if let Some(id) = &a.aumid {
                self.by_aumid.entry(id.to_lowercase()).or_insert(i);
            }
        }
        self.catalog = apps;
        self.catalog_time = Some(Instant::now());
        if !self.cfg.first_run_done && !self.catalog.is_empty() {
            self.pin_defaults();
        }
        // Warm every Launchpad icon in the background so opening it is instant.
        let ids: Vec<String> = self
            .catalog
            .iter()
            .map(|a| config::app_id(&a.parsing))
            .filter(|id| !self.cfg.hidden_apps.contains(id))
            .collect();
        for id in ids {
            self.icon(&id);
        }
    }

    fn preload_wallpaper(&mut self) {
        if self.cfg.launchpad.background != config::LaunchpadBackground::Wallpaper {
            return;
        }
        let path = shell::wallpaper_path();
        if path != self.wallpaper_path {
            self.wallpaper_path = path.clone();
            if let Some(p) = path {
                self.services.load_wallpaper(p);
            }
        }
    }

    fn pin_defaults(&mut self) {
        const WANTED: &[&str] = &[
            "File Explorer",
            "Microsoft Edge",
            "Google Chrome",
            "Firefox",
            "Outlook",
            "Mail",
            "Spotify",
            "Discord",
            "Steam",
            "Microsoft Store",
            "Terminal",
            "Calculator",
            "Settings",
        ];
        for want in WANTED {
            if self.cfg.pinned.len() >= 10 {
                break;
            }
            if let Some(a) = self
                .catalog
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case(want))
            {
                let id = config::app_id(&a.parsing);
                if !self.cfg.is_pinned(&id) {
                    self.cfg.pinned.push(Pin {
                        id,
                        name: a.name.clone(),
                    });
                }
            }
        }
        self.cfg.first_run_done = true;
    }

    pub fn catalog_entry(&self, parsing: &str) -> Option<&AppEntry> {
        self.by_parsing
            .get(&parsing.to_lowercase())
            .map(|&i| &self.catalog[i])
    }

    /// Best-known name for a dock / launchpad id.
    pub fn name_for(&self, id: &str, fallback: &str) -> String {
        if let Some(n) = self.cfg.renames.get(id) {
            return n.clone();
        }
        if let Target::App(p) = parse_id(id) {
            if let Some(a) = self.catalog_entry(p) {
                return a.name.clone();
            }
        }
        fallback.to_string()
    }

    /// Lower-cased exe a pinned id launches, when known.
    fn exe_for_id(&mut self, id: &str) -> Option<String> {
        match parse_id(id) {
            Target::App(p) => self.catalog_entry(p).and_then(|a| a.exe.clone()),
            Target::Url(_) => None,
            Target::Path(p) => {
                let lower = p.to_lowercase();
                if lower.ends_with(".exe") {
                    return Some(lower);
                }
                if lower.ends_with(".lnk") {
                    if !self.link_targets.contains_key(&lower) {
                        let t = shell::link_target(p).map(|s| s.to_lowercase());
                        self.link_targets.insert(lower.clone(), t);
                    }
                    return self.link_targets.get(&lower).cloned().flatten();
                }
                None
            }
        }
    }

    pub fn file_location(&mut self, id: &str) -> Option<String> {
        match parse_id(id) {
            Target::Path(p) if !p.starts_with("::") => Some(p.to_string()),
            _ => self.exe_for_id(id),
        }
    }

    /// Identifies which app a window belongs to: (id, display name).
    pub fn identify(&self, w: &WinInfo) -> (String, String) {
        let hit = w
            .aumid
            .as_ref()
            .and_then(|a| {
                let a = a.to_lowercase();
                self.by_aumid.get(&a).or_else(|| self.by_parsing.get(&a))
            })
            .or_else(|| self.by_exe.get(&w.exe));
        if let Some(&i) = hit {
            let a = &self.catalog[i];
            let id = config::app_id(&a.parsing);
            return (id.clone(), self.name_for(&id, &a.name));
        }
        let stem = std::path::Path::new(&w.exe)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let name = if stem.is_empty() {
            w.title.clone()
        } else {
            pretty_exe_name(&stem)
        };
        (format!("exe:{}", w.exe), name)
    }

    pub fn dock_items(&mut self) -> Vec<DockItem> {
        let mut items = Vec::new();
        if self.cfg.dock.show_launchpad {
            items.push(DockItem {
                id: LAUNCHPAD_ID.into(),
                name: "Launchpad".into(),
                kind: ItemKind::Launchpad,
                windows: vec![],
            });
        }
        let pins = self.cfg.pinned.clone();
        let pin_exes: Vec<Option<String>> = pins.iter().map(|p| self.exe_for_id(&p.id)).collect();
        let base = items.len();
        for (i, p) in pins.iter().enumerate() {
            let name = self.name_for(&p.id, &p.name);
            items.push(DockItem {
                id: p.id.clone(),
                name,
                kind: ItemKind::Pinned(i),
                windows: vec![],
            });
        }

        let mut running: Vec<DockItem> = Vec::new();
        let windows = self.live.windows.clone();
        for w in windows {
            let (id, name) = self.identify(&w);
            let pinned_slot = pins.iter().position(|p| p.id == id).or_else(|| {
                pin_exes
                    .iter()
                    .position(|e| e.as_deref() == Some(w.exe.as_str()) && !w.exe.is_empty())
            });
            if let Some(slot) = pinned_slot {
                items[base + slot].windows.push(w);
            } else if let Some(r) = running.iter_mut().find(|r| r.id == id) {
                r.windows.push(w);
            } else {
                running.push(DockItem {
                    id,
                    name,
                    kind: ItemKind::Running,
                    windows: vec![w],
                });
            }
        }
        if self.cfg.dock.show_running_apps && !running.is_empty() {
            items.push(DockItem {
                id: "sep:running".into(),
                name: String::new(),
                kind: ItemKind::Separator,
                windows: vec![],
            });
            items.extend(running);
        }
        if self.cfg.dock.show_control_center || self.cfg.dock.show_trash {
            items.push(DockItem {
                id: "sep:trash".into(),
                name: String::new(),
                kind: ItemKind::Separator,
                windows: vec![],
            });
        }
        if self.cfg.dock.show_control_center {
            items.push(DockItem {
                id: CONTROL_CENTER_ID.into(),
                name: "Control Center".into(),
                kind: ItemKind::ControlCenter,
                windows: vec![],
            });
        }
        if self.cfg.dock.show_trash {
            items.push(DockItem {
                id: TRASH_ID.into(),
                name: "Recycle Bin".into(),
                kind: ItemKind::Trash,
                windows: vec![],
            });
        }
        // Don't show two separators back to back.
        items.dedup_by(|b, a| a.kind == ItemKind::Separator && b.kind == ItemKind::Separator);
        if items
            .first()
            .map(|i| i.kind == ItemKind::Separator)
            .unwrap_or(false)
        {
            items.remove(0);
        }
        items
    }

    // ------------------------------------------------------------------
    // Icons
    // ------------------------------------------------------------------

    /// Best-known display name for any id (renames, Start list, added apps, dock pins).
    pub fn any_name(&self, id: &str) -> String {
        if let Some(n) = self.cfg.renames.get(id) {
            return n.clone();
        }
        if let Target::App(p) = parse_id(id) {
            if let Some(a) = self.catalog_entry(p) {
                return a.name.clone();
            }
        }
        if let Some(e) = self.cfg.launchpad_extra.iter().find(|e| e.id == id) {
            return e.name.clone();
        }
        if let Some(p) = self.cfg.pinned.iter().find(|p| p.id == id) {
            return p.name.clone();
        }
        let tail = id.rsplit(['\\', '/', ':']).next().unwrap_or(id);
        tail.trim_end_matches(".exe")
            .trim_end_matches(".lnk")
            .to_string()
    }

    /// Which icon an id should show, in priority order: a custom image, a per-app library
    /// pick, the icon pack, then the app's own icon.
    fn icon_source(&self, id: &str) -> (String, IconSource) {
        let lib = |glyph: &str, style: &str, name: &str| {
            let letter = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('?');
            (
                format!("lib:{glyph}:{style}:{letter}"),
                IconSource::Library {
                    glyph: glyph.to_string(),
                    style: style.to_string(),
                    letter,
                },
            )
        };
        if let Some(p) = self.cfg.custom_icons.get(id) {
            return (format!("custom:{p}"), IconSource::ImageFile(p.clone()));
        }
        let special = id == TRASH_ID || id == LAUNCHPAD_ID;
        let pick = self.cfg.library_icons.get(id);
        let keep_original = pick.map(|p| p.glyph == "original").unwrap_or(false);
        if let Some(p) = pick.filter(|_| !keep_original) {
            return lib(&p.glyph, &p.style, &self.any_name(id));
        }
        if let (Some(pack), false, false) = (self.cfg.icon_pack.as_ref(), keep_original, special) {
            let name = self.any_name(id);
            return lib(crate::iconlib::auto_glyph(&name), pack, &name);
        }
        if id == TRASH_ID {
            return (id.to_string(), IconSource::Shell(shell::RECYCLE_BIN.into()));
        }
        if let Some(exe) = id.strip_prefix("exe:") {
            return (id.to_string(), IconSource::Shell(exe.to_string()));
        }
        if let Some(icon) = self
            .cfg
            .launchpad_extra
            .iter()
            .find(|e| e.id == id)
            .and_then(|e| e.icon.clone())
        {
            let lower = icon.to_lowercase();
            let image = [".png", ".jpg", ".jpeg", ".bmp", ".webp", ".ico"]
                .iter()
                .any(|x| lower.ends_with(x));
            let source = if image {
                IconSource::ImageFile(icon.clone())
            } else {
                IconSource::Shell(icon.clone())
            };
            return (format!("extra:{icon}"), source);
        }
        match parse_id(id) {
            Target::App(p) => (id.to_string(), IconSource::Shell(shell::appsfolder_path(p))),
            Target::Path(p) => (id.to_string(), IconSource::Shell(p.to_string())),
            Target::Url(_) => {
                let name = self.any_name(id);
                lib(crate::iconlib::auto_glyph(&name), "Colorful", &name)
            }
        }
    }

    /// Texture for an id, requesting it in the background on first use.
    pub fn icon(&mut self, id: &str) -> Option<TextureId> {
        let (key, source) = self.icon_source(id);
        self.texture_for(key, source)
    }

    /// The app's own Windows icon, ignoring any icon style or custom icon.
    pub fn original_icon(&mut self, id: &str) -> Option<TextureId> {
        let source = match parse_id(id) {
            Target::App(p) => IconSource::Shell(shell::appsfolder_path(p)),
            Target::Path(p) => IconSource::Shell(p.to_string()),
            Target::Url(_) => return None,
        };
        self.texture_for(format!("original:{id}"), source)
    }

    /// Mirage's own app icon as a texture.
    pub fn logo_texture(&mut self) -> Option<TextureId> {
        if self.logo.is_none() {
            let img = image::load_from_memory(include_bytes!("../assets/mirage.png"))
                .ok()?
                .to_rgba8();
            let (w, h) = img.dimensions();
            let ci = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &img.into_raw());
            self.logo = Some(
                self.ctx
                    .load_texture("mirage-logo", ci, TextureOptions::LINEAR),
            );
        }
        self.logo.as_ref().map(|t| t.id())
    }

    /// Icon for something not added yet (image file or anything the shell can draw).
    pub fn found_icon(&mut self, path: &str) -> Option<TextureId> {
        let lower = path.to_lowercase();
        let image = [".png", ".jpg", ".jpeg", ".bmp", ".webp", ".ico"]
            .iter()
            .any(|x| lower.ends_with(x));
        let source = if image {
            IconSource::ImageFile(path.to_string())
        } else {
            IconSource::Shell(path.to_string())
        };
        self.texture_for(format!("extra:{path}"), source)
    }

    fn on_icon_event(&mut self, ev: crate::services::IconEvent) {
        use crate::services::IconEvent;
        match ev {
            IconEvent::PresetStarted(preset) => {
                for id in std::mem::take(&mut self.cfg.preset_icons) {
                    self.cfg.custom_icons.remove(&id);
                }
                self.cfg.icon_preset = (preset != "original").then_some(preset);
                self.settings.icon_busy = true;
            }
            IconEvent::Applied {
                app_id,
                path,
                preset,
            } => {
                self.cfg.library_icons.remove(&app_id);
                self.cfg.custom_icons.insert(app_id.clone(), path);
                if preset {
                    self.cfg.preset_icons.insert(app_id);
                } else {
                    self.cfg.preset_icons.remove(&app_id);
                }
            }
            IconEvent::Progress { done, total } => {
                self.settings.icon_status = format!("Getting icons… {done} of {total}");
            }
            IconEvent::Finished(msg) => {
                self.settings.icon_status = msg;
                self.settings.icon_busy = false;
            }
            IconEvent::Logos { query, icons } => {
                if query == self.settings.logo_sent {
                    self.settings.logo_results = Some(icons);
                }
            }
        }
    }

    /// Every app whose icon Mirage shows: (id, name, exe file stem).
    pub fn icon_targets(&self) -> Vec<(String, String, Option<String>)> {
        let mut out: Vec<(String, String, Option<String>)> = Vec::new();
        let stem = |p: &str| {
            std::path::Path::new(p)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
        };
        let push = |id: String, name: String, out: &mut Vec<(String, String, Option<String>)>| {
            if out.iter().any(|(i, _, _)| *i == id) {
                return;
            }
            let exe = match parse_id(&id) {
                Target::App(p) => self
                    .catalog_entry(p)
                    .and_then(|a| a.exe.as_deref().and_then(stem)),
                Target::Path(p) => stem(p),
                Target::Url(_) => None,
            };
            out.push((id, name, exe));
        };
        for p in &self.cfg.pinned {
            push(p.id.clone(), self.any_name(&p.id), &mut out);
        }
        for (id, name) in launchpad::visible_apps(self) {
            push(id, name, &mut out);
        }
        out
    }

    pub fn theme_icon(&mut self, theme: &str, name: &str) -> Option<TextureId> {
        self.texture_for(
            format!("theme:{theme}:{name}"),
            IconSource::Theme {
                theme: theme.into(),
                name: name.into(),
            },
        )
    }

    pub fn logo_icon(&mut self, icon: &str) -> Option<TextureId> {
        let tile = self.cfg.logo_tile;
        self.texture_for(
            format!("logo:{icon}:{tile:?}"),
            IconSource::Online {
                icon: icon.into(),
                tile,
            },
        )
    }

    fn texture_for(&mut self, key: String, source: IconSource) -> Option<TextureId> {
        if let Some(t) = self.textures.get(&key) {
            return t.as_ref().map(|t| t.id());
        }
        if self.pending_icons.insert(key.clone()) {
            self.services.request_icon(key, source, self.icon_px);
        }
        None
    }

    fn texture_from(ctx: &egui::Context, key: &str, img: &Rgba) -> TextureHandle {
        let size = [img.width, img.height];
        let ci = if img.premultiplied {
            ColorImage::from_rgba_premultiplied(size, &img.pixels)
        } else {
            ColorImage::from_rgba_unmultiplied(size, &img.pixels)
        };
        let opts = TextureOptions {
            mipmap_mode: Some(egui::TextureFilter::Linear),
            ..TextureOptions::LINEAR
        };
        ctx.load_texture(key, ci, opts)
    }

    // ------------------------------------------------------------------
    // Launching & window control
    // ------------------------------------------------------------------

    pub fn launch(&mut self, id: &str) {
        let ok = if let Some(exe) = id.strip_prefix("exe:") {
            sys::shell_open(exe, None)
        } else {
            match parse_id(id) {
                Target::App(p) => sys::launch_appsfolder(p),
                Target::Path(p) => sys::shell_open(p, None),
                Target::Url(u) => sys::shell_open(u, None),
            }
        };
        if ok {
            *self.cfg.launch_counts.entry(id.to_string()).or_insert(0) += 1;
            if self.cfg.dock.bounce_on_launch {
                self.dock.bounce.insert(id.to_string(), Instant::now());
            }
        }
    }

    fn click_item(&mut self, item: DockItem) {
        match item.kind {
            ItemKind::Launchpad => self.toggle_launchpad(),
            ItemKind::ControlCenter => crate::control::toggle(self),
            ItemKind::Trash => sys::open_recycle_bin(),
            ItemKind::Separator => {}
            ItemKind::Pinned(_) | ItemKind::Running => {
                if item.windows.is_empty() {
                    self.launch(&item.id);
                    return;
                }
                let fg = self.live.last_external_fg;
                let focused = item
                    .windows
                    .iter()
                    .find(|w| w.hwnd == fg && !w.minimized && sys::foreground() == fg);
                if let (Some(w), true) = (focused, self.cfg.dock.minimize_on_click) {
                    sys::minimize(w.hwnd);
                } else if let Some(w) = item
                    .windows
                    .iter()
                    .find(|w| !w.minimized)
                    .or(item.windows.first())
                {
                    sys::activate(w.hwnd);
                }
            }
        }
    }

    /// Opens Settings → Icons with this app selected.
    pub fn open_icon_picker(&mut self, id: &str) {
        self.settings.tab = settings::Tab::Icons;
        self.settings.icon_target = Some(id.to_string());
        self.show_settings = true;
        if self.show_launchpad {
            self.close_launchpad();
        }
        self.ctx.request_repaint();
    }

    pub fn toggle_launchpad(&mut self) {
        if self.show_launchpad {
            self.close_launchpad();
        } else {
            self.open_launchpad();
        }
    }

    pub fn open_launchpad(&mut self) {
        if self.show_launchpad {
            return;
        }
        // Snapshot the desktop *before* Launchpad draws over it, for the frosted backdrop.
        if self.cfg.launchpad.background == config::LaunchpadBackground::BlurredDesktop {
            self.desktop_backdrop = None;
            let m = self.monitor;
            self.services.capture_desktop([m.x, m.y, m.w, m.h]);
        }
        self.show_launchpad = true;
        self.launchpad.on_open();
        // Launchpad is drawn by the dock's own (already visible, transparent) window,
        // so nothing new has to appear on screen. It just needs keyboard focus.
        self.launchpad_activate = true;
        self.ctx.request_repaint();
        let stale = self
            .catalog_time
            .map(|t| t.elapsed() > Duration::from_secs(20))
            .unwrap_or(true);
        if stale {
            self.services.refresh_catalog();
        }
        self.preload_wallpaper();
    }

    pub fn close_launchpad(&mut self) {
        self.show_launchpad = false;
        self.launchpad_activate = false;
        self.ctx.request_repaint();
        // Hand focus back to whatever the user was using.
        let fg = self.live.last_external_fg;
        if fg != 0 && sys::is_window(fg) {
            sys::force_foreground(fg);
        }
    }

    // ------------------------------------------------------------------
    // Per-frame plumbing
    // ------------------------------------------------------------------

    fn poll(&mut self, ctx: &egui::Context) {
        for done in self.services.icon_rx.try_iter().collect::<Vec<_>>() {
            self.pending_icons.remove(&done.key);
            let tex = done
                .image
                .as_ref()
                .map(|img| Self::texture_from(ctx, &done.key, img));
            self.textures.insert(done.key, tex);
        }
        for ev in self.services.icon_events.try_iter().collect::<Vec<_>>() {
            self.on_icon_event(ev);
        }
        if let Some(found) = self.services.discover_rx.try_iter().last() {
            self.discovered = Some(found);
        }
        if let Some(apps) = self.services.catalog_rx.try_iter().last() {
            self.set_catalog(apps);
        }
        for (kind, img) in self.services.backdrop_rx.try_iter().collect::<Vec<_>>() {
            let ci = ColorImage::from_rgba_unmultiplied([img.width, img.height], &img.pixels);
            match kind {
                BackdropKind::Wallpaper => {
                    self.wallpaper =
                        Some(ctx.load_texture("wallpaper", ci, TextureOptions::LINEAR));
                }
                BackdropKind::Desktop => {
                    if self.show_launchpad {
                        self.desktop_backdrop =
                            Some(ctx.load_texture("desktop-backdrop", ci, TextureOptions::LINEAR));
                        self.launchpad.backdrop_arrived = Some(Instant::now());
                    }
                }
            }
        }
        self.live = self.services.shared.live.lock().unwrap().clone();
        if self
            .services
            .shared
            .hotkey_fired
            .swap(false, std::sync::atomic::Ordering::SeqCst)
        {
            self.toggle_launchpad();
        }
        if self.last_theme_check.elapsed() > Duration::from_secs(3) {
            self.last_theme_check = Instant::now();
            self.system_dark = sys::system_dark_mode();
            // Keep the blurred wallpaper ready before Launchpad is opened.
            if !self.show_launchpad {
                self.preload_wallpaper();
            }
            let m = sys::primary_monitor();
            if m != self.monitor {
                self.monitor = m;
                self.placed.clear();
            }
        }
        self.palette = Palette::new(&self.cfg.appearance, self.system_dark);
        self.icon_px = icon_pixels(&self.cfg, &self.monitor);
    }

    fn apply_side_effects(&mut self, ctx: &egui::Context) {
        use std::sync::atomic::Ordering;
        let g = self.cfg.general.clone();

        let hk = &g.launchpad_hotkey;
        let spec = if hk.enabled {
            sys::key_to_vk(&hk.key).map(|vk| HotkeySpec {
                mods: sys::hotkey_mods(hk.ctrl, hk.alt, hk.shift, hk.win),
                vk,
            })
        } else {
            None
        };
        if self.applied.hotkey != Some(spec) {
            self.services.set_hotkey(spec);
            self.applied.hotkey = Some(spec);
        }

        if self.applied.start_with_windows != Some(g.start_with_windows) {
            if self.applied.start_with_windows.is_some()
                || g.start_with_windows != sys::starts_with_windows()
            {
                sys::set_start_with_windows(g.start_with_windows);
            }
            self.applied.start_with_windows = Some(g.start_with_windows);
        }

        if self.applied.taskbar_mode != Some(g.taskbar_mode) {
            crate::apply_taskbar_mode(&mut self.cfg, g.taskbar_mode);
            self.applied.taskbar_mode = Some(g.taskbar_mode);
            self.taskbar_peek = false;
        }
        self.services.shared.keep_taskbar_hidden.store(
            g.taskbar_mode == TaskbarMode::Hide && !self.taskbar_peek,
            Ordering::Relaxed,
        );
        self.services
            .shared
            .hide_in_fullscreen
            .store(g.hide_in_fullscreen, Ordering::Relaxed);
        {
            let m = self.monitor;
            *self.services.shared.dock_monitor.lock().unwrap() = [m.x, m.y, m.x + m.w, m.y + m.h];
        }

        if self.applied.menu_dark != Some(self.palette.dark) {
            sys::set_menu_theme(self.palette.dark);
            self.applied.menu_dark = Some(self.palette.dark);
        }

        let vis_key = (
            self.palette.dark,
            (self.cfg.appearance.ui_scale * 100.0) as u32,
            self.cfg.appearance.accent,
        );
        if self.applied.visuals != Some(vis_key) {
            theme::apply_visuals(ctx, &self.palette, self.cfg.appearance.ui_scale);
            self.applied.visuals = Some(vis_key);
        }

        // Keep maximized windows clear of the dock and menu bar by registering them as
        // AppBars; Explorer then manages the work area itself.
        if let Some(dock_h) = self.hwnds.dock {
            let ppp = self.ppp();
            let d = &self.cfg.dock;
            let managed = g.taskbar_mode != TaskbarMode::Keep && g.reserve_space;
            // (The top menu bar was removed; nothing is reserved at the top any more.)
            let want_mb: Option<(u32, i32)> = None;
            // While a maximized window is in use, the dock hides and its space goes to the app.
            let maximized_hide = d.hide_when_maximized && self.live.fg_maximized;
            let want_dock = (managed && !d.autohide && !maximized_hide).then(|| {
                let t = (self.dock_reserved_pts() * ppp).round() as i32;
                let edge = match d.position {
                    Edge::Bottom => sys::EDGE_BOTTOM,
                    Edge::Left => sys::EDGE_LEFT,
                    Edge::Right => sys::EDGE_RIGHT,
                };
                (edge, t)
            });
            let key = (want_mb, want_dock);
            let changed = self.applied.appbars != Some(key);
            let recheck = self.last_appbar_check.elapsed() > Duration::from_secs(5);
            if changed || recheck {
                self.last_appbar_check = Instant::now();
                let drifted = recheck && !self.taskbar_peek && managed && {
                    let m = self.monitor;
                    let mut e = [m.x, m.y, m.x + m.w, m.y + m.h];
                    if let Some((_, t)) = want_mb {
                        e[1] += t;
                    }
                    if let Some((edge, t)) = want_dock {
                        match edge {
                            sys::EDGE_BOTTOM => e[3] -= t,
                            sys::EDGE_LEFT => e[0] += t,
                            _ => e[2] -= t,
                        }
                    }
                    let wa = sys::work_area();
                    [wa.left, wa.top, wa.right, wa.bottom] != e
                };
                if changed || drifted {
                    match want_dock {
                        Some((edge, t)) => sys::appbar_reserve(dock_h, edge, t),
                        None => sys::appbar_release(dock_h),
                    }
                    self.applied.appbars = Some(key);
                }
            }
        }
    }

    fn find_windows(&mut self) {
        let mut overlay_changed = false;
        if self.hwnds.dock.is_none() {
            if let Some(h) = sys::find_own_window(DOCK_TITLE) {
                sys::style_overlay_window(h, true);
                self.hwnds.dock = Some(h);
                overlay_changed = true;
            }
        }
        if self.cfg.clock.enabled {
            if self.hwnds.clock.is_none() {
                if let Some(h) = sys::find_own_window(crate::clock::TITLE) {
                    sys::style_overlay_window(h, true);
                    self.hwnds.clock = Some(h);
                    self.placed.remove("clock");
                    self.clock_region_applied = None;
                    overlay_changed = true;
                }
            }
        } else if self.hwnds.clock.take().is_some() {
            self.placed.remove("clock");
            overlay_changed = true;
        }
        if let Some(h) = self.hwnds.dock {
            // Launchpad needs the keyboard (search); the dock never takes focus.
            sys::ensure_overlay_style(h, !self.show_launchpad);
        }
        if let Some(h) = self.hwnds.clock {
            sys::ensure_overlay_style(h, true);
        }
        let _ = overlay_changed;

        let dock_rect = self.dock_window_rect();
        self.place("dock", self.hwnds.dock, dock_rect);
        // The clock lives on the desktop: just above the icons, under every window.
        if let Some(h) = self.hwnds.clock {
            let r = crate::clock::window_rect(&self.cfg.clock, &self.monitor);
            let moved = self.placed.get("clock") != Some(&r);
            if moved || self.last_clock_place.elapsed() > Duration::from_millis(700) {
                sys::place_on_desktop(h, r[0], r[1], r[2], r[3], moved);
                self.placed.insert("clock", r);
                self.last_clock_place = Instant::now();
            }
            let want = *self.clock_region.lock().unwrap();
            if let Some(w) = want.filter(|_| want != self.clock_region_applied) {
                sys::set_window_region(h, &[w]);
                self.clock_region_applied = want;
            }
        }
        if self.launchpad_activate && self.show_launchpad {
            if let Some(d) = self.hwnds.dock {
                self.launchpad_activate = false;
                // Above the menu bar too, then take focus for typing.
                sys::place_window(
                    d,
                    dock_rect[0],
                    dock_rect[1],
                    dock_rect[2],
                    dock_rect[3],
                    true,
                );
                sys::force_foreground(d);
                self.ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
        }
    }

    fn update_hot_zones(&mut self) {
        let mut rects = Vec::new();
        if self.placed_rect("dock").is_some() {
            let r = self.dock_zone_rect();
            rects.push([r[0], r[1], r[0] + r[2], r[1] + r[3]]);
        }
        let m = self.monitor;
        let s = 6;
        let corner = match self.cfg.general.hot_corner {
            Corner::None => None,
            Corner::TopLeft => Some([m.x, m.y]),
            Corner::TopRight => Some([m.x + m.w - s, m.y]),
            Corner::BottomLeft => Some([m.x, m.y + m.h - s]),
            Corner::BottomRight => Some([m.x + m.w - s, m.y + m.h - s]),
        };
        if let Some([x, y]) = corner {
            rects.push([x - 40, y - 40, x + s + 40, y + s + 40]);
            let (cx, cy) = sys::cursor_pos();
            let inside = cx >= x && cy >= y && cx < x + s && cy < y + s;
            if inside && self.corner_armed {
                self.corner_armed = false;
                self.toggle_launchpad();
            } else if !inside {
                self.corner_armed = true;
            }
        }
        *self.services.shared.hot_rects.lock().unwrap() = rects;
    }

    fn save_if_dirty(&mut self) {
        if self.cfg != self.saved_cfg {
            let since = *self.dirty_since.get_or_insert_with(Instant::now);
            if since.elapsed() > Duration::from_millis(600) {
                self.cfg.save();
                self.saved_cfg = self.cfg.clone();
                self.dirty_since = None;
            }
        } else {
            self.dirty_since = None;
        }
    }

    // ------------------------------------------------------------------
    // Actions (menus, dialogs)
    // ------------------------------------------------------------------

    fn process_actions(&mut self, ctx: &egui::Context) {
        let actions = std::mem::take(&mut self.actions);
        for a in actions {
            match a {
                Action::Click(item) => self.click_item(item),
                Action::Launch(id) => self.launch(&id),
                Action::ItemMenu(item) => self.item_menu(item),
                Action::DockMenu => self.dock_menu(ctx),
                Action::TrashMenu => self.trash_menu(),
                Action::CloseLaunchpad => self.close_launchpad(),
                Action::Pin { id, name } => {
                    if !self.cfg.is_pinned(&id) {
                        self.cfg.pinned.push(Pin { id, name });
                    }
                }
                Action::Unpin(id) => self.cfg.pinned.retain(|p| p.id != id),
                Action::MovePin { from, to } => {
                    if from < self.cfg.pinned.len() {
                        let p = self.cfg.pinned.remove(from);
                        let to = to.min(self.cfg.pinned.len());
                        self.cfg.pinned.insert(to, p);
                    }
                }
                Action::PickIcon(id) => {
                    let owner = self.hwnds.dock;
                    if let Some(path) = shell::pick_file(
                        owner,
                        "Choose an icon",
                        ("Images", "*.png;*.ico;*.jpg;*.jpeg;*.bmp;*.webp"),
                    ) {
                        self.cfg.custom_icons.insert(id, path);
                    }
                }
                Action::AddToLaunchpadFromFile => {
                    let owner = self.hwnds.dock;
                    if let Some(path) = shell::pick_file(
                        owner,
                        "Add to Launchpad",
                        ("Programs and shortcuts", "*.exe;*.lnk;*.url;*.bat;*.cmd"),
                    ) {
                        let name = std::path::Path::new(&path)
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_default();
                        launchpad::add_extra(self, config::path_id(&path), name, Some(path));
                    }
                }
                Action::ToggleTaskbarPeek => {
                    if self.cfg.general.taskbar_mode == TaskbarMode::Hide {
                        self.taskbar_peek = !self.taskbar_peek;
                        // Peek shows a normal (non auto-hiding) taskbar so tray icons are reachable.
                        sys::set_taskbar_autohide(!self.taskbar_peek);
                        sys::set_taskbar_visible(self.taskbar_peek);
                    }
                }
                Action::Quit => ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close),
                Action::Uninstall => {
                    if sys::confirm(
                        "Uninstall Mirage",
                        "Uninstall Mirage?\n\nThis puts the Windows taskbar back, stops Mirage starting with Windows, deletes its settings and downloaded icons and fonts, and deletes mirage.exe.\n\nThis can't be undone.",
                    ) {
                        self.uninstalling = true;
                        ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close);
                    }
                }
            }
        }
        if !self.actions.is_empty() {
            ctx.request_repaint();
        }
    }

    fn item_menu(&mut self, item: DockItem) {
        const OPEN: u32 = 1;
        const UNPIN: u32 = 2;
        const PIN: u32 = 3;
        const ICON: u32 = 4;
        const RESET_ICON: u32 = 5;
        const REVEAL: u32 = 6;
        const QUIT: u32 = 7;
        const MIN_ALL: u32 = 8;
        const WIN_BASE: u32 = 1000;

        if matches!(item.kind, ItemKind::Launchpad | ItemKind::ControlCenter) {
            self.dock_menu_at_cursor();
            return;
        }
        let pinned = matches!(item.kind, ItemKind::Pinned(_));
        let location = if item.id.starts_with("exe:") {
            item.id.strip_prefix("exe:").map(str::to_string)
        } else {
            self.file_location(&item.id)
        };
        let fg = self.live.last_external_fg;

        let mut menu = vec![MenuItem::disabled(item.name.clone()), MenuItem::Separator];
        if !item.windows.is_empty() {
            for (i, w) in item.windows.iter().enumerate().take(20) {
                let mut title = w.title.clone();
                if title.chars().count() > 60 {
                    title = title.chars().take(57).collect::<String>() + "…";
                }
                menu.push(MenuItem::check(WIN_BASE + i as u32, title, w.hwnd == fg));
            }
            menu.push(MenuItem::Separator);
        }
        menu.push(MenuItem::item(
            OPEN,
            if item.windows.is_empty() {
                "Open"
            } else {
                "New Window"
            },
        ));
        if pinned {
            menu.push(MenuItem::item(UNPIN, "Remove from Dock"));
        } else {
            menu.push(MenuItem::item(PIN, "Keep in Dock"));
        }
        menu.push(MenuItem::item(ICON, "Change Icon…"));
        if self.cfg.custom_icons.contains_key(&item.id) {
            menu.push(MenuItem::item(RESET_ICON, "Reset Icon"));
        }
        if location.is_some() {
            menu.push(MenuItem::item(REVEAL, "Show in File Explorer"));
        }
        if !item.windows.is_empty() {
            menu.push(MenuItem::Separator);
            menu.push(MenuItem::item(MIN_ALL, "Minimize All Windows"));
            menu.push(MenuItem::item(QUIT, "Quit"));
        }

        let (x, y) = sys::cursor_pos();
        let up = self.cfg.dock.position == Edge::Bottom;
        let picked = sys::popup_menu(self.dock_hwnd(), &menu, x, y, up);
        match picked {
            Some(OPEN) => self.launch(&item.id),
            Some(UNPIN) => self.cfg.pinned.retain(|p| p.id != item.id),
            Some(PIN) => {
                let id = if let Some(exe) = item.id.strip_prefix("exe:") {
                    config::path_id(exe)
                } else {
                    item.id.clone()
                };
                if !self.cfg.is_pinned(&id) {
                    self.cfg.pinned.push(Pin {
                        id,
                        name: item.name.clone(),
                    });
                }
            }
            Some(ICON) => self.open_icon_picker(&item.id),
            Some(RESET_ICON) => {
                self.cfg.custom_icons.remove(&item.id);
            }
            Some(REVEAL) => {
                if let Some(l) = location {
                    sys::reveal_in_explorer(&l);
                }
            }
            Some(MIN_ALL) => item.windows.iter().for_each(|w| sys::minimize(w.hwnd)),
            Some(QUIT) => item.windows.iter().for_each(|w| sys::close_window(w.hwnd)),
            Some(n) if n >= WIN_BASE => {
                if let Some(w) = item.windows.get((n - WIN_BASE) as usize) {
                    sys::activate(w.hwnd);
                }
            }
            _ => {
                if fg != 0 && sys::is_window(fg) {
                    sys::force_foreground(fg);
                }
            }
        }
    }

    fn dock_menu_at_cursor(&mut self) {
        self.actions.push(Action::DockMenu);
    }

    fn dock_menu(&mut self, ctx: &egui::Context) {
        let d = &self.cfg.dock;
        let pos = d.position;
        let menu = vec![
            MenuItem::check(10, "Magnification", d.magnification),
            MenuItem::check(11, "Automatically Hide and Show the Dock", d.autohide),
            MenuItem::Sub {
                label: "Position on Screen".into(),
                items: vec![
                    MenuItem::check(12, "Left", pos == Edge::Left),
                    MenuItem::check(13, "Bottom", pos == Edge::Bottom),
                    MenuItem::check(14, "Right", pos == Edge::Right),
                ],
            },
            MenuItem::Separator,
            MenuItem::item(15, "Open Launchpad"),
            MenuItem::item(16, "Dock Settings…"),
            MenuItem::Separator,
            MenuItem::check(17, "Show Windows Taskbar", self.taskbar_peek),
            MenuItem::item(18, "Quit Mirage"),
        ];
        let (x, y) = sys::cursor_pos();
        match sys::popup_menu(self.dock_hwnd(), &menu, x, y, pos == Edge::Bottom) {
            Some(10) => self.cfg.dock.magnification = !self.cfg.dock.magnification,
            Some(11) => self.cfg.dock.autohide = !self.cfg.dock.autohide,
            Some(12) => self.cfg.dock.position = Edge::Left,
            Some(13) => self.cfg.dock.position = Edge::Bottom,
            Some(14) => self.cfg.dock.position = Edge::Right,
            Some(15) => self.open_launchpad(),
            Some(16) => {
                self.settings.tab = settings::Tab::Dock;
                self.show_settings = true;
            }
            Some(17) => self.actions.push(Action::ToggleTaskbarPeek),
            Some(18) => ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Close),
            _ => {}
        }
    }

    fn trash_menu(&mut self) {
        let menu = vec![
            MenuItem::item(1, "Open"),
            MenuItem::Separator,
            MenuItem::item(2, "Empty Recycle Bin…"),
        ];
        let (x, y) = sys::cursor_pos();
        match sys::popup_menu(
            self.dock_hwnd(),
            &menu,
            x,
            y,
            self.cfg.dock.position == Edge::Bottom,
        ) {
            Some(1) => sys::open_recycle_bin(),
            Some(2)
                if sys::confirm(
                    "Empty Recycle Bin",
                    "Permanently delete everything in the Recycle Bin? This can't be undone.",
                ) =>
            {
                sys::empty_recycle_bin();
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------
    // Shutdown
    // ------------------------------------------------------------------

    pub fn shutdown(&mut self) {
        crate::restore_taskbar(&mut self.cfg);
        if self.uninstalling {
            sys::set_start_with_windows(false);
            let _ = std::fs::remove_dir_all(config::config_dir());
            let _ = std::fs::remove_dir_all(crate::online::local_dir());
            // The exe can't delete itself while running: a hidden helper waits a
            // moment for Mirage to exit, then removes it.
            if let Ok(exe) = std::env::current_exe() {
                sys::delete_after_exit(&exe);
            }
            return;
        }
        self.cfg.save();
    }
}

fn icon_pixels(cfg: &Config, m: &Monitor) -> i32 {
    let biggest =
        (cfg.dock.icon_size * cfg.dock.magnification_scale.max(1.0)).max(cfg.launchpad.icon_size);
    let px = biggest * m.scale * cfg.appearance.ui_scale;
    if px > 128.0 {
        256
    } else {
        128
    }
}

fn pretty_exe_name(stem: &str) -> String {
    let mut c = stem.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

impl eframe::App for Mirage {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Frame pacing (vsync is off): never draw faster than the display refreshes.
        if let Some(last) = self.last_frame {
            let elapsed = last.elapsed();
            if elapsed < self.frame_interval {
                std::thread::sleep(self.frame_interval - elapsed);
            }
        }
        self.last_frame = Some(Instant::now());
        self.poll(&ctx);
        self.apply_side_effects(&ctx);
        self.find_windows();

        // Launchpad and the dock share the dock's window: while Launchpad is up (or fading
        // out) it fills the screen and the dock is hidden.
        let lp_t = ctx.animate_bool_with_time(
            egui::Id::unique("launchpad-visible"),
            self.show_launchpad,
            0.18,
        );
        let whole = {
            let r = self.dock_window_rect();
            vec![[0, 0, r[2], r[3] + 1]]
        };
        if self.show_launchpad || lp_t > 0.001 {
            crate::control::close(self);
            self.set_region(whole);
            launchpad::show(self, ui, lp_t);
        } else if self.live.fullscreen {
            // A fullscreen app is in front on the dock's screen: draw nothing and let
            // every click through. (The window stays open, so nothing else that lives
            // in Mirage, like the clock, is disturbed.)
            crate::control::close(self);
            self.set_region(vec![[0, 0, 0, 0]]);
        } else {
            let mut regions = vec![dock::show(self, ui)];
            if let Some(r) = crate::control::show(self, ui) {
                regions.push(self.px_rect(r));
            }
            self.set_region(regions);
        }

        if self.cfg.clock.enabled {
            // A separate, independently repainting window (once a minute), so the
            // dock's animations never redraw it.
            let r = crate::clock::window_rect(&self.cfg.clock, &self.monitor);
            let ppp = self.ppp();
            let shared = (
                self.cfg.clock.clone(),
                crate::design::accent(self.cfg.appearance.accent),
                self.monitor.w.min(self.monitor.h) as f32,
            );
            let changed = {
                let mut cur = self.clock_state.lock().unwrap();
                let changed = *cur != shared;
                *cur = shared;
                changed
            };
            let id = ViewportId::from_hash_of("clock");
            if changed {
                ctx.request_repaint_of(id);
            }
            let builder = ViewportBuilder::default()
                .with_title(crate::clock::TITLE)
                .with_decorations(false)
                .with_transparent(true)
                .with_resizable(false)
                .with_taskbar(false)
                .with_mouse_passthrough(true)
                .with_position(egui::pos2(r[0] as f32 / ppp, r[1] as f32 / ppp))
                .with_inner_size(egui::vec2(r[2] as f32 / ppp, r[3] as f32 / ppp));
            let state = self.clock_state.clone();
            let region = self.clock_region.clone();
            let repaint_main = self.ctx.clone();
            ctx.show_viewport_deferred(id, builder, move |ui, _| {
                let (cfg, accent, px) = state.lock().unwrap().clone();
                let r = crate::clock::show(ui, &cfg, accent, px);
                let mut cur = region.lock().unwrap();
                if *cur != Some(r) {
                    *cur = Some(r);
                    // Let the main loop apply it.
                    repaint_main.request_repaint();
                }
            });
        }

        if !self.cfg.setup_done {
            // First-run setup in its own window; the dock updates live behind it.
            let m = self.monitor;
            let ppp = self.ppp();
            let size = crate::setup::SIZE;
            let pos = egui::pos2(
                m.x as f32 / ppp + (m.w as f32 / ppp - size.x) / 2.0,
                m.y as f32 / ppp + (m.h as f32 / ppp - size.y) / 2.0,
            );
            let builder = ViewportBuilder::default()
                .with_title("Welcome to Mirage")
                .with_icon(app_icon())
                .with_inner_size(size)
                .with_resizable(false)
                .with_maximize_button(false)
                .with_position(pos)
                .with_transparent(false)
                .with_decorations(true)
                .with_taskbar(true)
                .with_always_on_top()
                .with_active(true);
            ctx.show_viewport_immediate(ViewportId::from_hash_of("setup"), builder, |ui, _| {
                if ui.input(|i| i.viewport().close_requested()) {
                    crate::setup::finish(self);
                } else {
                    crate::setup::show(self, ui);
                }
            });
        }

        if self.show_settings {
            let m = self.monitor;
            let ppp = self.ppp();
            let size = egui::vec2(780.0, 580.0);
            let pos = egui::pos2(
                m.x as f32 / ppp + (m.w as f32 / ppp - size.x) / 2.0,
                m.y as f32 / ppp + (m.h as f32 / ppp - size.y) / 2.0,
            );
            let builder = ViewportBuilder::default()
                .with_title(SETTINGS_TITLE)
                .with_icon(app_icon())
                .with_inner_size(size)
                .with_min_inner_size([640.0, 440.0])
                .with_position(pos)
                .with_transparent(false)
                .with_decorations(true)
                .with_taskbar(true);
            ctx.show_viewport_immediate(ViewportId::from_hash_of("settings"), builder, |ui, _| {
                if ui.input(|i| i.viewport().close_requested()) {
                    self.show_settings = false;
                }
                settings::show(self, ui);
            });
        }

        self.update_hot_zones();
        self.process_actions(&ctx);
        self.save_if_dirty();
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.shutdown();
    }
}

pub fn app_icon() -> std::sync::Arc<egui::IconData> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/mirage.png"))
        .unwrap_or_default();
    std::sync::Arc::new(icon)
}

/// Borderless, transparent, always-on-top window at a physical rect.
pub fn overlay_builder(title: &str, r: [i32; 4], ppp: f32) -> ViewportBuilder {
    ViewportBuilder::default()
        .with_title(title)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_taskbar(false)
        .with_always_on_top()
        .with_position(egui::pos2(r[0] as f32 / ppp, r[1] as f32 / ppp))
        .with_inner_size(egui::vec2(r[2] as f32 / ppp, r[3] as f32 / ppp))
}

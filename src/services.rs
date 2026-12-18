//! Background threads. The UI thread never blocks on the shell: window polling,
//! the app catalogue, icon extraction, wallpaper blurring and the global hotkey
//! all run here and hand results back through channels / shared state.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::platform::shell::{self, AppEntry, Rgba};
use crate::platform::sys::{self, HotkeySpec, Hwnd, WinInfo};

#[derive(Default, Clone, PartialEq)]
pub struct Live {
    pub windows: Vec<WinInfo>,
    /// Last foreground window that isn't one of Mirage's own surfaces.
    pub last_external_fg: Hwnd,
    pub fullscreen: bool,
    /// The window you're using is maximized on the dock's screen.
    pub fg_maximized: bool,
    pub battery: Option<(u8, bool)>,
}

/// Live state shown in the Control Center.
#[derive(Clone, Default, PartialEq)]
pub struct SysStatus {
    pub volume: Option<(f32, bool)>,
    pub brightness: Option<f32>,
    pub brightness_checked: bool,
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub network: crate::platform::system::Network,
}

pub enum SysCmd {
    SetVolume(f32),
    SetMute(bool),
    SetBrightness(f32),
    SetRadio(crate::platform::system::RadioKindSimple, bool),
    /// The Control Center opened: refresh everything, including slow brightness.
    RefreshAll,
}

#[derive(Default)]
pub struct Shared {
    pub sys: Mutex<SysStatus>,
    pub live: Mutex<Live>,
    /// Physical-pixel rects; the cursor moving inside one wakes the UI.
    pub hot_rects: Mutex<Vec<[i32; 4]>>,
    pub hide_in_fullscreen: AtomicBool,
    /// The dock's monitor, [left, top, right, bottom] in physical pixels.
    pub dock_monitor: Mutex<[i32; 4]>,
    pub keep_taskbar_hidden: AtomicBool,
    pub hotkey_fired: AtomicBool,
}

pub enum IconSource {
    /// Anything SHCreateItemFromParsingName understands.
    Shell(String),
    /// A user-chosen image file.
    ImageFile(String),
    /// A built-in library icon.
    Library {
        glyph: String,
        style: String,
        letter: char,
    },
    /// An icon from an open-source icon theme (downloaded from GitHub).
    Theme { theme: String, name: String },
    /// A brand logo from Iconify.
    Online {
        icon: String,
        tile: crate::online::Tile,
    },
}

/// Work for the icon-style thread.
pub enum IconJob2 {
    /// Apply a style preset to these apps: (id, name, exe stem).
    ApplyPreset {
        preset: String,
        apps: Vec<(String, String, Option<String>)>,
        fill_gaps: bool,
        tile: crate::online::Tile,
    },
    /// Search brand logos for the per-app picker.
    SearchLogos(String),
    /// Save one chosen icon for an app.
    ApplyOne { app_id: String, choice: IconChoice },
    /// Match a downloaded pack (.zip or folder) to apps.
    ImportPack {
        path: String,
        apps: Vec<(String, String)>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconChoice {
    Theme {
        theme: String,
        name: String,
    },
    Logo {
        icon: String,
        tile: crate::online::Tile,
    },
}

pub enum IconEvent {
    /// An icon file was saved for an app. `preset` marks icons that came from a preset.
    Applied {
        app_id: String,
        path: String,
        preset: bool,
    },
    /// A preset run started: previous preset icons should be cleared.
    PresetStarted(String),
    Progress {
        done: usize,
        total: usize,
    },
    Finished(String),
    Logos {
        query: String,
        icons: Option<Vec<String>>,
    },
}

pub struct IconJob {
    pub key: String,
    pub source: IconSource,
    pub size: i32,
}

pub struct IconDone {
    pub key: String,
    pub image: Option<Rgba>,
}

pub enum BackdropJob {
    Wallpaper(String),
    /// Already-captured (downscaled) screen pixels to blur.
    Desktop(Vec<u8>, usize, usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BackdropKind {
    Wallpaper,
    Desktop,
}

pub struct Services {
    pub shared: Arc<Shared>,
    icon_tx: Sender<IconJob>,
    pub icon_rx: Receiver<IconDone>,
    catalog_tx: Sender<()>,
    pub catalog_rx: Receiver<Vec<AppEntry>>,
    backdrop_tx: Sender<BackdropJob>,
    pub backdrop_rx: Receiver<(BackdropKind, Rgba)>,
    pub hotkey: Arc<Mutex<Option<HotkeySpec>>>,
    discover_tx: Sender<()>,
    pub discover_rx: Receiver<Vec<crate::discover::Found>>,
    icon2_tx: Sender<IconJob2>,
    pub icon_events: Receiver<IconEvent>,
    sys_tx: Sender<SysCmd>,
    hotkey_thread: u32,
}

impl Services {
    pub fn start(ctx: egui::Context) -> Self {
        let shared = Arc::new(Shared::default());

        spawn_watcher(shared.clone(), ctx.clone());

        let (icon_tx, icon_jobs) = channel::<IconJob>();
        let (icon_done_tx, icon_rx) = channel();
        {
            // A few icons (some Office / click-to-run entries) can make the shell hang.
            // Each extraction runs on its own short-lived thread with a timeout, and four
            // dispatchers work in parallel, so one stuck icon never blocks the rest.
            let jobs = Arc::new(Mutex::new(icon_jobs));
            for n in 0..4 {
                let jobs = jobs.clone();
                let done = icon_done_tx.clone();
                let ctx = ctx.clone();
                std::thread::Builder::new()
                    .name(format!("mirage-icons-{n}"))
                    .spawn(move || loop {
                        let job = match jobs.lock().unwrap().recv() {
                            Ok(j) => j,
                            Err(_) => break,
                        };
                        let (tx, rx) = channel();
                        let IconJob { key, source, size } = job;
                        let spawned = std::thread::Builder::new()
                            .name("mirage-icon".into())
                            .spawn(move || {
                                shell::com_init();
                                let image = match &source {
                                    IconSource::Shell(p) => cached_shell_icon(p, size),
                                    IconSource::ImageFile(p) => load_image_file(p, size as u32),
                                    IconSource::Library {
                                        glyph,
                                        style,
                                        letter,
                                    } => Some(crate::iconlib::render(glyph, style, *letter)),
                                    IconSource::Theme { theme, name } => {
                                        crate::themes::render(theme, name, size as u32)
                                    }
                                    IconSource::Online { icon, tile } => {
                                        crate::online::render_icon(icon, size as u32, *tile)
                                    }
                                };
                                let _ = tx.send(image);
                            });
                        let image = match spawned {
                            Ok(_) => rx.recv_timeout(Duration::from_secs(4)).ok().flatten(),
                            Err(_) => None,
                        };
                        if done.send(IconDone { key, image }).is_err() {
                            break;
                        }
                        ctx.request_repaint();
                    })
                    .expect("spawn icon dispatcher");
            }
        }

        let (catalog_tx, catalog_jobs) = channel::<()>();
        let (catalog_done_tx, catalog_rx) = channel();
        {
            let ctx = ctx.clone();
            std::thread::Builder::new()
                .name("mirage-catalog".into())
                .spawn(move || {
                    shell::com_init();
                    while catalog_jobs.recv().is_ok() {
                        while catalog_jobs.try_recv().is_ok() {} // coalesce
                        if catalog_done_tx.send(shell::enumerate_apps()).is_err() {
                            break;
                        }
                        ctx.request_repaint();
                    }
                })
                .expect("spawn catalog thread");
        }

        let (backdrop_tx, backdrop_jobs) = channel::<BackdropJob>();
        let (backdrop_done_tx, backdrop_rx) = channel();
        {
            let ctx = ctx.clone();
            std::thread::Builder::new()
                .name("mirage-backdrop".into())
                .spawn(move || {
                    for job in backdrop_jobs {
                        let result = match job {
                            BackdropJob::Wallpaper(path) => {
                                blurred_wallpaper(&path).map(|i| (BackdropKind::Wallpaper, i))
                            }
                            BackdropJob::Desktop(px, w, h) => {
                                blur_pixels(px, w, h).map(|i| (BackdropKind::Desktop, i))
                            }
                        };
                        if let Some(r) = result {
                            if backdrop_done_tx.send(r).is_err() {
                                break;
                            }
                            ctx.request_repaint();
                        }
                    }
                })
                .expect("spawn backdrop thread");
        }

        let (discover_tx, discover_jobs) = channel::<()>();
        let (discover_done_tx, discover_rx) = channel();
        {
            let ctx = ctx.clone();
            std::thread::Builder::new()
                .name("mirage-discover".into())
                .spawn(move || {
                    shell::com_init();
                    while discover_jobs.recv().is_ok() {
                        while discover_jobs.try_recv().is_ok() {}
                        if discover_done_tx.send(crate::discover::discover()).is_err() {
                            break;
                        }
                        ctx.request_repaint();
                    }
                })
                .expect("spawn discovery thread");
        }

        let (icon2_tx, icon2_jobs) = channel::<IconJob2>();
        let (event_tx, icon_events) = channel();
        {
            let ctx = ctx.clone();
            std::thread::Builder::new()
                .name("mirage-icon-styles".into())
                .spawn(move || {
                    shell::com_init();
                    let send = |e: IconEvent| {
                        let _ = event_tx.send(e);
                        ctx.request_repaint();
                    };
                    for job in icon2_jobs {
                        run_icon_job(job, &send);
                    }
                })
                .expect("spawn icon style thread");
        }

        let (sys_tx, sys_cmds) = channel::<SysCmd>();
        spawn_system_thread(shared.clone(), ctx.clone(), sys_cmds);

        let hotkey = Arc::new(Mutex::new(None));
        let hotkey_thread = {
            let shared = shared.clone();
            let ctx = ctx.clone();
            sys::spawn_hotkey_thread(hotkey.clone(), move || {
                shared.hotkey_fired.store(true, Ordering::SeqCst);
                ctx.request_repaint();
            })
        };

        Self {
            shared,
            icon_tx,
            icon_rx,
            catalog_tx,
            catalog_rx,
            backdrop_tx,
            backdrop_rx,
            hotkey,
            hotkey_thread,
            discover_tx,
            discover_rx,
            icon2_tx,
            icon_events,
            sys_tx,
        }
    }

    pub fn request_icon(&self, key: String, source: IconSource, size: i32) {
        let _ = self.icon_tx.send(IconJob { key, source, size });
    }

    pub fn sys(&self, cmd: SysCmd) {
        let _ = self.sys_tx.send(cmd);
    }

    pub fn icon_job(&self, job: IconJob2) {
        let _ = self.icon2_tx.send(job);
    }

    /// Looks for Steam/Epic games, desktop shortcuts and installed programs.
    pub fn discover_apps(&self) {
        let _ = self.discover_tx.send(());
    }

    pub fn refresh_catalog(&self) {
        let _ = self.catalog_tx.send(());
    }

    pub fn load_wallpaper(&self, path: String) {
        let _ = self.backdrop_tx.send(BackdropJob::Wallpaper(path));
    }

    /// Snapshots the screen (physical rect) now, and blurs it in the background for
    /// Launchpad's frosted backdrop. Called before Launchpad draws its first frame.
    pub fn capture_desktop(&self, r: [i32; 4]) {
        let out_w = (r[2] / 8).max(16);
        let out_h = (r[3] / 8).max(16);
        if let Some((px, w, h)) = sys::capture_screen(r[0], r[1], r[2], r[3], out_w, out_h) {
            let _ = self.backdrop_tx.send(BackdropJob::Desktop(px, w, h));
        }
    }

    pub fn set_hotkey(&self, spec: Option<HotkeySpec>) {
        *self.hotkey.lock().unwrap() = spec;
        sys::rebind_hotkey(self.hotkey_thread);
    }
}

fn spawn_watcher(shared: Arc<Shared>, ctx: egui::Context) {
    std::thread::Builder::new()
        .name("mirage-watch".into())
        .spawn(move || {
            shell::com_init();
            let me = sys::own_pid();
            let mut tick: u64 = 0;
            let mut last_cursor = (i32::MIN, i32::MIN);
            let mut was_hot = false;
            let mut hidden_for_fullscreen = false;
            loop {
                std::thread::sleep(Duration::from_millis(25));
                tick += 1;

                // Cursor: wake the UI only while the pointer is somewhere it matters.
                let c = sys::cursor_pos();
                let hot = shared
                    .hot_rects
                    .lock()
                    .unwrap()
                    .iter()
                    .any(|r| c.0 >= r[0] && c.1 >= r[1] && c.0 < r[2] && c.1 < r[3]);
                if c != last_cursor && (hot || was_hot) {
                    ctx.request_repaint();
                }
                was_hot = hot;
                last_cursor = c;

                if tick.is_multiple_of(12) {
                    let windows = sys::list_app_windows();
                    let fg = sys::foreground();
                    let fg_external = fg != 0 && sys::window_pid(fg) != me;
                    let dock_mon = *shared.dock_monitor.lock().unwrap();
                    // Only what happens on the dock's own screen matters.
                    let on_dock_screen = fg_external
                        && !sys::is_desktop_or_minimized(fg)
                        && sys::window_monitor(fg) == Some(dock_mon);
                    // Only real app windows (the kind Alt+Tab shows) count: invisible
                    // full-screen overlays from other apps (Claude, NVIDIA, Discord, Game
                    // Bar) would otherwise look like a fullscreen app.
                    let fullscreen = shared.hide_in_fullscreen.load(Ordering::Relaxed)
                        && on_dock_screen
                        && sys::is_real_app_window(fg)
                        && (sys::is_fullscreen(fg) || sys::fullscreen_app_running());
                    let mut live = shared.live.lock().unwrap();
                    let mut next = live.clone();
                    // While one of Mirage's own windows has focus (Launchpad, Settings),
                    // keep the last answer so the screen doesn't jump around.
                    if fg_external {
                        next.fg_maximized = on_dock_screen && !fullscreen && sys::is_maximized(fg);
                    }
                    next.windows = windows;
                    if fg_external {
                        next.last_external_fg = fg;
                    }
                    next.fullscreen = fullscreen;
                    if tick % 240 == 12 {
                        next.battery = sys::battery();
                    }
                    if *live != next {
                        *live = next;
                        drop(live);
                        ctx.request_repaint();
                    }

                    if fullscreen != hidden_for_fullscreen {
                        hidden_for_fullscreen = fullscreen;
                        // Record what hid the dock, to diagnose any wrong guesses.
                        if fullscreen {
                            crate::log::line(&format!(
                                "dock hidden for fullscreen window: {}",
                                sys::describe_window(fg)
                            ));
                        } else {
                            crate::log::line("dock shown again");
                        }
                        ctx.request_repaint();
                    }
                }

                // Explorer likes to bring taskbars back (auto-hide reveal on other monitors,
                // Start menu, Explorer restarts), so check often; it's a few cheap calls.
                if tick.is_multiple_of(3)
                    && shared.keep_taskbar_hidden.load(Ordering::Relaxed)
                    && sys::taskbar_visible()
                {
                    sys::set_taskbar_visible(false);
                }
            }
        })
        .expect("spawn watcher thread");
}

fn to_rgba(img: image::RgbaImage) -> Rgba {
    let (w, h) = img.dimensions();
    Rgba {
        width: w as usize,
        height: h as usize,
        pixels: img.into_raw(),
        premultiplied: false,
    }
}

fn load_image_file(path: &str, size: u32) -> Option<Rgba> {
    let img = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?;
    Some(to_rgba(
        img.resize_to_fill(size, size, image::imageops::FilterType::Lanczos3)
            .to_rgba8(),
    ))
}

/// Blurs a small screen capture; the GPU scales it up, keeping it soft.
fn blur_pixels(px: Vec<u8>, w: usize, h: usize) -> Option<Rgba> {
    let img = image::RgbaImage::from_raw(w as u32, h as u32, px)?;
    Some(to_rgba(image::imageops::blur(&img, 5.0)))
}

/// Small, heavily blurred copy of the wallpaper; the GPU scales it up, which keeps it soft.
fn blurred_wallpaper(path: &str) -> Option<Rgba> {
    let img = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?;
    let small = img.thumbnail(360, 360).to_rgba8();
    Some(to_rgba(image::imageops::blur(&small, 7.0)))
}

pub fn icon_cache_dir() -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(crate::config::config_dir);
    base.join("Mirage").join("icon-cache")
}

fn cache_file(path: &str, size: i32) -> std::path::PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    path.to_lowercase().hash(&mut h);
    size.hash(&mut h);
    icon_cache_dir().join(format!("{:016x}.png", h.finish()))
}

/// Shell icons are slow to extract (tens of ms each, sometimes much more), so each one
/// is saved as a PNG the first time and read back from disk on later runs.
fn cached_shell_icon(path: &str, size: i32) -> Option<Rgba> {
    let file = cache_file(path, size);
    if let Ok(img) = image::open(&file) {
        return Some(to_rgba(img.to_rgba8()));
    }
    let mut icon = shell::shell_icon(path, size)?;
    if icon.premultiplied {
        for p in icon.pixels.chunks_exact_mut(4) {
            let a = p[3] as u32;
            if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        icon.premultiplied = false;
    }
    let _ = std::fs::create_dir_all(icon_cache_dir());
    if let Some(buf) =
        image::RgbaImage::from_raw(icon.width as u32, icon.height as u32, icon.pixels.clone())
    {
        let tmp = file.with_extension("tmp");
        if buf.save_with_format(&tmp, image::ImageFormat::Png).is_ok() {
            let _ = std::fs::rename(&tmp, &file);
        }
    }
    Some(icon)
}

fn run_icon_job(job: IconJob2, send: &dyn Fn(IconEvent)) {
    use crate::{online, themes};
    match job {
        IconJob2::ApplyPreset {
            preset,
            apps,
            fill_gaps,
            tile,
        } => {
            send(IconEvent::PresetStarted(preset.clone()));
            if preset == "original" {
                send(IconEvent::Finished("Back to each app's own icon.".into()));
                return;
            }
            let total = apps.len();
            let mut matched = 0;
            let mut any_download = false;
            for (i, (id, name, exe)) in apps.into_iter().enumerate() {
                send(IconEvent::Progress { done: i, total });
                let mut path = None;
                if preset == "logos" {
                    if let Some(icon) = online::best_match(&name) {
                        any_download = true;
                        path = online::save_icon(&icon, tile);
                    }
                } else if let Some(real) = themes::find(&preset, &name, exe.as_deref()) {
                    path = themes::save(&preset, &real);
                }
                if path.is_none() && fill_gaps && preset != "logos" {
                    if let Some(icon) = online::best_match(&name) {
                        any_download = true;
                        path = online::save_icon(&icon, tile);
                    }
                }
                if let Some(p) = path {
                    matched += 1;
                    send(IconEvent::Applied {
                        app_id: id,
                        path: p.to_string_lossy().into(),
                        preset: true,
                    });
                }
            }
            let msg = if matched == 0 && !any_download && total > 0 {
                "Couldn't download icons — check your internet connection.".to_string()
            } else {
                format!(
                    "Updated {matched} of {total} apps. Apps without a match keep their own icon."
                )
            };
            send(IconEvent::Finished(msg));
        }
        IconJob2::SearchLogos(query) => {
            let icons = online::search(&query, 48);
            send(IconEvent::Logos { query, icons });
        }
        IconJob2::ApplyOne { app_id, choice } => {
            let path = match &choice {
                IconChoice::Theme { theme, name } => themes::save(theme, name),
                IconChoice::Logo { icon, tile } => online::save_icon(icon, *tile),
            };
            match path {
                Some(p) => send(IconEvent::Applied {
                    app_id,
                    path: p.to_string_lossy().into(),
                    preset: false,
                }),
                None => send(IconEvent::Finished("Couldn't download that icon.".into())),
            }
        }
        IconJob2::ImportPack { path, apps } => {
            let total = apps.len();
            match online::import_pack(std::path::Path::new(&path), &apps) {
                Some(found) => {
                    let n = found.len();
                    for (id, p) in found {
                        send(IconEvent::Applied {
                            app_id: id,
                            path: p.to_string_lossy().into(),
                            preset: false,
                        });
                    }
                    send(IconEvent::Finished(format!(
                        "Matched {n} of {total} apps from the pack. Unmatched apps keep their current icon."
                    )));
                }
                None => send(IconEvent::Finished(
                    "Couldn't read that pack (expected a .zip or a folder of images).".into(),
                )),
            }
        }
    }
}

fn spawn_system_thread(shared: Arc<Shared>, ctx: egui::Context, cmds: Receiver<SysCmd>) {
    use crate::platform::system;
    use std::sync::mpsc::RecvTimeoutError;
    std::thread::Builder::new()
        .name("mirage-system".into())
        .spawn(move || {
            system::com_init_mta();
            let mut tick: u64 = 0;
            loop {
                let mut want_radios = false;
                let mut want_brightness = false;
                // Apply commands, keeping only the latest slider values.
                let first = cmds.recv_timeout(Duration::from_secs(2));
                let mut batch = Vec::new();
                match first {
                    Ok(c) => batch.push(c),
                    // Idle tick: poll the slow radios every third one, never mid-drag.
                    Err(RecvTimeoutError::Timeout) => want_radios = tick.is_multiple_of(3),
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                batch.extend(cmds.try_iter());
                let mut volume = None;
                let mut brightness = None;
                for c in batch {
                    match c {
                        SysCmd::SetVolume(v) => volume = Some(v),
                        SysCmd::SetBrightness(b) => brightness = Some(b),
                        SysCmd::SetMute(m) => system::set_mute(m),
                        SysCmd::SetRadio(k, on) => {
                            system::set_radio(k, on);
                            want_radios = true;
                        }
                        SysCmd::RefreshAll => {
                            system::reset_brightness();
                            want_radios = true;
                            want_brightness = true;
                        }
                    }
                }
                if let Some(v) = volume {
                    system::set_volume(v);
                }
                if let Some(b) = brightness {
                    system::set_brightness(b);
                }

                let mut next = shared.sys.lock().unwrap().clone();
                next.volume = system::volume();
                next.network = system::network();
                if want_radios {
                    let (w, b) = system::radio_states();
                    next.wifi = w;
                    next.bluetooth = b;
                }
                if want_brightness {
                    next.brightness = system::brightness();
                    next.brightness_checked = true;
                } else if let Some(b) = brightness {
                    next.brightness = Some(b);
                }
                let mut cur = shared.sys.lock().unwrap();
                if *cur != next {
                    *cur = next;
                    drop(cur);
                    ctx.request_repaint();
                }
                tick += 1;
            }
        })
        .expect("spawn system thread");
}

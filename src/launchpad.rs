//! Launchpad: a full-screen, paged grid of every installed app, with search,
//! folders, drag-to-arrange and per-app customisation.

use std::time::{Duration, Instant};

use egui::epaint::Shadow;
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Key, Painter, Pos2, Rect, Sense, Stroke, StrokeKind,
    TextEdit, Ui, Vec2,
};

use crate::app::{Action, Mirage};
use crate::config::{self, parse_id, Folder, LaunchpadBackground, Pin, SortMode, Target};
use crate::discover::Source;
use crate::dock::{draw_texture_or_letter, radius};
use crate::theme::Palette;

#[derive(Default)]
pub struct LaunchpadState {
    pub search: String,
    pub page: usize,
    pub open_folder: Option<String>,
    pub backdrop_arrived: Option<Instant>,
    focus_search: bool,
    /// The "Add apps" panel is open.
    pub adding: bool,
    add_search: String,
    add_focus: bool,
    had_focus: bool,
    scroll_accum: f32,
    drag: Option<String>,
    edge_since: Option<Instant>,
    prompt: Option<Prompt>,
}

struct Prompt {
    title: String,
    text: String,
    kind: PromptKind,
}

enum PromptKind {
    RenameApp(String),
    RenameFolder(String),
    NewFolderWith(String),
}

impl LaunchpadState {
    pub fn on_open(&mut self) {
        self.search.clear();
        self.page = 0;
        self.open_folder = None;
        self.backdrop_arrived = None;
        self.focus_search = true;
        self.adding = false;
        self.had_focus = false;
        self.drag = None;
        self.prompt = None;
    }
}

#[derive(Clone)]
enum Tile {
    App {
        id: String,
        name: String,
    },
    Folder {
        id: String,
        name: String,
        apps: Vec<String>,
    },
}

impl Tile {
    fn id(&self) -> &str {
        match self {
            Tile::App { id, .. } | Tile::Folder { id, .. } => id,
        }
    }
    fn name(&self) -> &str {
        match self {
            Tile::App { name, .. } | Tile::Folder { name, .. } => name,
        }
    }
}

fn is_uninstaller(name: &str) -> bool {
    let n = name.to_lowercase();
    n.starts_with("uninstall") || n.contains(" uninstall") || n.ends_with("uninstaller")
}

/// System tools, documentation, developer prompts and other things most people never
/// open from a launcher.
pub fn is_clutter(name: &str, parsing: &str) -> bool {
    let n = name.to_lowercase();
    let p = parsing.to_lowercase();
    const EXT: &[&str] = &[
        ".url", ".chm", ".txt", ".pdf", ".htm", ".html", ".rtf", ".msc", ".md", ".hlp",
    ];
    if p.starts_with("http") || EXT.iter().any(|e| p.ends_with(e)) {
        return true;
    }
    const CONTAINS: &[&str] = &[
        "documentation",
        "readme",
        "read me",
        "release notes",
        "faq",
        "frequently asked",
        "website",
        "manual",
        "license",
        "debug",
        "verifier",
        "developer command prompt",
        "developer powershell",
        "native tools",
        "cross tools",
        "command prompt for vs",
        "component services",
        "computer management",
        "event viewer",
        "iscsi",
        "odbc",
        "registry editor",
        "resource monitor",
        "system configuration",
        "system information",
        "task scheduler",
        "memory diagnostic",
        "fax and scan",
        "character map",
        "display language",
        "defragment",
        "disk cleanup",
        "recovery drive",
        "quick assist",
        "steps recorder",
        "math input",
        "on-screen keyboard",
        "speech recognition",
        "print management",
        "security policy",
        "performance monitor",
        "powershell ise",
        "powershell (x86)",
        "module docs",
        "manuals",
        "media player legacy",
        "internet explorer",
        "windows tools",
        "administrative tools",
        "feedback hub",
        "live captions",
        "voice access",
        "get started",
        "get help",
        "tips",
        "windows media player legacy",
        "git cmd",
        "git gui",
        "package manager",
        "dfrgui",
        "msinfo",
        "remote desktop connection",
        "narrator",
        "magnifier",
        "xps viewer",
        "windows backup",
        "telemetry",
        "crash report",
        "error report",
    ];
    if CONTAINS.iter().any(|w| n.contains(w)) {
        return true;
    }
    const EXACT: &[&str] = &[
        "services", "help", "support", "updater", "update", "wordpad", "run",
    ];
    EXACT.contains(&n.as_str())
}

/// The everyday apps Launchpad shows in Essentials mode: chat, browsers, game
/// launchers, music, AI assistants and a few key utilities. Anything else can be added
/// with the + button.
pub fn is_essential(name: &str) -> bool {
    let n = name.to_lowercase();
    const EXCLUDE: &[&str] = &[
        "control panel",
        "uninstall",
        "setup",
        "language",
        "documentation",
        "help",
    ];
    if EXCLUDE.iter().any(|w| n.contains(w)) {
        return false;
    }
    const KEEP: &[&str] = &[
        // chat & social
        "discord",
        "whatsapp",
        "telegram",
        "signal",
        "messenger",
        "slack",
        "zoom",
        "skype",
        "vesktop",
        // browsers
        "chrome",
        "firefox",
        "brave",
        "opera",
        "vivaldi",
        "arc",
        "zen browser",
        "edge",
        // game launchers & gaming tools
        "steam",
        "epic games",
        "modrinth",
        "curseforge",
        "prism launcher",
        "minecraft launcher",
        "lunar client",
        "battle.net",
        "ea app",
        "ubisoft connect",
        "gog galaxy",
        "xbox",
        "riot client",
        "playnite",
        "heroic",
        "lossless scaling",
        "nvidia app",
        "geforce",
        "amd software",
        "msi afterburner",
        "signalrgb",
        // media & creativity
        "spotify",
        "apple music",
        "itunes",
        "tidal",
        "netflix",
        "youtube",
        "twitch",
        "vlc",
        "obs studio",
        "audacity",
        // AI
        "claude",
        "chatgpt",
        "copilot",
        "gemini",
        "perplexity",
        // a few everyday essentials
        "settings",
        "1password",
        "bitwarden",
        "proton vpn",
        "nordvpn",
    ];
    KEEP.iter().any(|k| {
        // whole-word-ish match so "arc" doesn't hit "search"
        n == *k
            || n.starts_with(&format!("{k} "))
            || n.ends_with(&format!(" {k}"))
            || n.contains(&format!(" {k} "))
            || (k.len() >= 5 && n.contains(k))
    })
}

fn app_tiles(app: &Mirage, include_foldered: bool) -> Vec<Tile> {
    let cfg = &app.cfg;
    let mut out: Vec<Tile> = app
        .catalog
        .iter()
        .filter_map(|a| {
            let id = config::app_id(&a.parsing);
            let forced = cfg.launchpad_shown.contains(&id);
            if !forced && cfg.launchpad.essentials_only && !is_essential(&a.name) {
                return None;
            }
            if cfg.hidden_apps.contains(&id)
                || (!forced && cfg.launchpad.hide_uninstallers && is_uninstaller(&a.name))
                || (!forced && cfg.launchpad.hide_clutter && is_clutter(&a.name, &a.parsing))
            {
                return None;
            }
            if !include_foldered && cfg.folder_of(&id).is_some() {
                return None;
            }
            let name = cfg.display_name(&id, &a.name);
            Some(Tile::App { id, name })
        })
        .collect();
    for e in &cfg.launchpad_extra {
        if cfg.hidden_apps.contains(&e.id) || (!include_foldered && cfg.folder_of(&e.id).is_some())
        {
            continue;
        }
        out.push(Tile::App {
            id: e.id.clone(),
            name: cfg.display_name(&e.id, &e.name),
        });
    }
    out
}

/// (id, name) of every app currently shown in Launchpad, folders included.
pub fn visible_apps(app: &Mirage) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = app_tiles(app, true)
        .into_iter()
        .filter_map(|t| match t {
            Tile::App { id, name } => Some((id, name)),
            Tile::Folder { .. } => None,
        })
        .collect();
    v.sort_by_key(|(_, n)| n.to_lowercase());
    v
}

fn tiles(app: &Mirage) -> Vec<Tile> {
    let cfg = &app.cfg;
    let query = app.launchpad.search.trim().to_lowercase();
    if !query.is_empty() {
        let mut found: Vec<Tile> = app_tiles(app, true)
            .into_iter()
            .filter(|t| t.name().to_lowercase().contains(&query))
            .collect();
        found.sort_by_key(|t| {
            let n = t.name().to_lowercase();
            let starts = !n.starts_with(&query);
            let uses = u32::MAX - cfg.launch_counts.get(t.id()).copied().unwrap_or(0);
            (starts, uses, n)
        });
        return found;
    }
    let mut all = app_tiles(app, false);
    for f in &cfg.folders {
        all.push(Tile::Folder {
            id: f.id.clone(),
            name: f.name.clone(),
            apps: f.apps.clone(),
        });
    }
    let uses = |t: &Tile| match t {
        Tile::App { id, .. } => cfg.launch_counts.get(id).copied().unwrap_or(0),
        Tile::Folder { apps, .. } => apps
            .iter()
            .map(|a| cfg.launch_counts.get(a).copied().unwrap_or(0))
            .sum(),
    };
    match cfg.launchpad.sort {
        SortMode::Alphabetical => all.sort_by_key(|t| t.name().to_lowercase()),
        SortMode::MostUsed => all.sort_by_key(|t| (u32::MAX - uses(t), t.name().to_lowercase())),
        SortMode::Custom => {
            all.sort_by_key(|t| t.name().to_lowercase());
            let order = &cfg.launchpad_order;
            all.sort_by_key(|t| order.iter().position(|o| o == t.id()).unwrap_or(usize::MAX));
        }
    }
    all
}

pub fn show(app: &mut Mirage, ui: &mut Ui, visible: f32) {
    let ctx = ui.ctx().clone();
    let full = ui.max_rect();
    let pal = app.palette;
    let lp = app.cfg.launchpad.clone();
    let painter = ui.painter().clone();
    let closing = !app.show_launchpad;
    if closing {
        // Fading out: draw, but don't react to anything.
        ui.disable();
    }

    // Close if another app takes focus (e.g. the Windows key).
    let focused = ctx.input(|i| i.viewport().focused).unwrap_or(true);
    if focused {
        app.launchpad.had_focus = true;
    } else if app.launchpad.had_focus && app.launchpad.drag.is_none() && !closing {
        app.actions.push(Action::CloseLaunchpad);
    }

    let t = if lp.animate {
        ease_out(visible)
    } else if closing {
        0.0
    } else {
        1.0
    };

    // --- Background: translucent layer over the desktop -------------------------
    // The window itself is transparent, so whatever isn't covered shows the real desktop.
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    match lp.background {
        LaunchpadBackground::BlurredDesktop => {
            if let Some(tex) = app.desktop_backdrop.as_ref() {
                // The snapshot fades in over the live desktop as soon as it's ready.
                let since = app
                    .launchpad
                    .backdrop_arrived
                    .map(|a| a.elapsed().as_secs_f32())
                    .unwrap_or(1.0);
                if since < 0.15 {
                    ctx.request_repaint();
                }
                let a = t * ease_out((since / 0.15).min(1.0));
                painter.image(
                    tex.id(),
                    full,
                    uv,
                    Color32::from_white_alpha((255.0 * a) as u8),
                );
            }
        }
        LaunchpadBackground::Wallpaper => {
            if let Some(tex) = app.wallpaper.as_ref() {
                let ts = tex.resolution_vec2();
                let scale = (full.width() / ts.x).max(full.height() / ts.y) * 1.08;
                let r = Rect::from_center_size(full.center(), ts * scale);
                painter.image(
                    tex.id(),
                    r,
                    uv,
                    Color32::from_white_alpha((255.0 * t) as u8),
                );
            }
        }
        LaunchpadBackground::TintedDesktop => {}
    }
    painter.rect_filled(
        full,
        CornerRadius::ZERO,
        Color32::from_black_alpha((lp.background_dim.clamp(0.0, 0.95) * 255.0 * t) as u8),
    );

    let bg = ui.interact(full, Id::unique("lp-bg"), Sense::click());

    // --- Search ---------------------------------------------------------------
    let search_w = 260.0;
    let search_rect = Rect::from_center_size(
        Pos2::new(full.center().x, full.top() + 48.0),
        Vec2::new(search_w, 32.0),
    );
    painter.rect(
        search_rect,
        CornerRadius::same(9),
        Color32::from_white_alpha((40.0 * t) as u8),
        Stroke::new(1.0, Color32::from_white_alpha((50.0 * t) as u8)),
        StrokeKind::Inside,
    );
    draw_magnifier(
        &painter,
        Pos2::new(search_rect.left() + 17.0, search_rect.center().y),
        Color32::from_white_alpha((200.0 * t) as u8),
    );
    let edit_rect = Rect::from_min_max(
        Pos2::new(search_rect.left() + 32.0, search_rect.top()),
        search_rect.max,
    );
    let edit = ui.put(
        edit_rect,
        TextEdit::singleline(&mut app.launchpad.search)
            .frame(egui::Frame::NONE)
            .hint_text(egui::RichText::new("Search").color(Color32::from_white_alpha(150)))
            .text_color(Color32::WHITE)
            .font(FontId::proportional(15.0))
            .align(Align2::LEFT_CENTER)
            .desired_width(search_w - 40.0),
    );
    if edit.changed() {
        app.launchpad.page = 0;
    }
    // "+" opens the Add apps panel.
    let plus = Rect::from_center_size(
        Pos2::new(search_rect.right() + 26.0, search_rect.center().y),
        Vec2::splat(32.0),
    );
    let plus_resp = ui
        .interact(plus, Id::unique("lp-add"), Sense::click())
        .on_hover_text("Add apps to Launchpad");
    let plus_fill = if plus_resp.hovered() { 70.0 } else { 40.0 };
    painter.rect(
        plus,
        CornerRadius::same(9),
        Color32::from_white_alpha((plus_fill * t) as u8),
        Stroke::new(1.0, Color32::from_white_alpha((50.0 * t) as u8)),
        StrokeKind::Inside,
    );
    let pc = plus.center();
    let ps = Stroke::new(2.0, Color32::from_white_alpha((230.0 * t) as u8));
    painter.line_segment([pc - Vec2::new(7.0, 0.0), pc + Vec2::new(7.0, 0.0)], ps);
    painter.line_segment([pc - Vec2::new(0.0, 7.0), pc + Vec2::new(0.0, 7.0)], ps);
    if plus_resp.clicked() {
        open_add_panel(app);
    }
    let nothing_focused = ctx.memory(|m| m.focused().is_none());
    if (app.launchpad.focus_search || nothing_focused)
        && app.launchpad.prompt.is_none()
        && !app.launchpad.adding
    {
        edit.request_focus();
        app.launchpad.focus_search = false;
    }

    // --- Grid geometry ------------------------------------------------------
    let items = tiles(app);
    let cols = lp.columns.max(2) as usize;
    let rows = lp.rows.max(1) as usize;
    let per_page = cols * rows;
    let pages = items.len().div_ceil(per_page).max(1);
    app.launchpad.page = app.launchpad.page.min(pages - 1);

    // The dock is hidden while Launchpad is open; leave room for the page dots.
    // A compact block in the middle of the screen (not stretched across wide monitors).
    let label_h = if lp.show_labels {
        lp.label_size * 1.6
    } else {
        0.0
    };
    let avail = Rect::from_min_max(
        Pos2::new(full.left() + 40.0, search_rect.bottom() + 30.0),
        Pos2::new(full.right() - 40.0, full.bottom() - 80.0),
    );
    let mut icon = lp.icon_size.max(24.0);
    let mut cell = if lp.cards {
        Vec2::new((icon * 2.05).max(icon + 64.0), icon + label_h + 46.0)
    } else {
        Vec2::new((icon * 1.9).max(icon + 50.0), icon + label_h + 34.0)
    };
    // Shrink if the configured grid wouldn't fit this screen.
    let fit = (avail.width() / (cell.x * cols as f32))
        .min(avail.height() / (cell.y * rows as f32))
        .min(1.0);
    icon *= fit;
    cell *= fit;
    let grid_size = Vec2::new(cell.x * cols as f32, cell.y * rows as f32);
    let grid = Rect::from_center_size(
        Pos2::new(full.center().x, avail.center().y - 10.0),
        grid_size,
    );
    let anim_page =
        ctx.animate_value_with_time(Id::unique("lp-page"), app.launchpad.page as f32, 0.3);
    let page_w = full.width();

    // --- Tiles ----------------------------------------------------------------
    let pointer = ctx.input(|i| i.pointer.interact_pos());
    let mut drop_target: Option<(usize, bool)> = None; // (index, onto centre)
    let mut tile_rects: Vec<(usize, Rect)> = Vec::new();
    for (i, tile) in items.iter().enumerate() {
        let p = i / per_page;
        let k = i % per_page;
        let (r, c) = (k / cols, k % cols);
        let origin = Pos2::new(
            grid.left() + (p as f32 - anim_page) * page_w + c as f32 * cell.x,
            grid.top() + r as f32 * cell.y,
        );
        let cell_rect = Rect::from_min_size(origin, cell);
        if !cell_rect.intersects(full) {
            continue;
        }
        tile_rects.push((i, cell_rect));
        let scale = 0.92 + 0.08 * t;
        let icon_rect = Rect::from_center_size(
            Pos2::new(
                cell_rect.center().x,
                cell_rect.top() + (cell.y - label_h) / 2.0,
            ),
            Vec2::splat(icon * scale),
        );
        let resp = ui.interact(
            cell_rect.shrink(4.0),
            Id::unique(("lp-tile", tile.id())),
            Sense::click_and_drag(),
        );
        let dragged = app.launchpad.drag.as_deref() == Some(tile.id());
        if let (Some(_), Some(p)) = (&app.launchpad.drag, pointer) {
            if !dragged && cell_rect.contains(p) {
                let onto = icon_rect.shrink(icon * 0.2).contains(p);
                drop_target = Some((i, onto));
            }
        }
        let alpha = if dragged { 0.25 } else { t };
        let hl = drop_target
            .map(|(di, onto)| di == i && onto)
            .unwrap_or(false);
        let pressed = resp.is_pointer_button_down_on() && !dragged;
        if lp.cards {
            // Translucent card behind each app, brighter on hover.
            let card = cell_rect.shrink2(Vec2::new(7.0, 6.0));
            let hover = resp.hovered() && app.launchpad.drag.is_none();
            let fill = if hover {
                crate::design::CARD_HOVER
            } else {
                crate::design::CARD
            };
            let fill = fill.gamma_multiply(alpha);
            painter.rect(
                card,
                egui::CornerRadius::same(16),
                fill,
                egui::Stroke::new(1.0, crate::design::CARD_BORDER.gamma_multiply(alpha)),
                egui::StrokeKind::Inside,
            );
        }
        draw_tile(app, &painter, tile, icon_rect, alpha, pressed, hl, &pal);
        if lp.show_labels {
            draw_label(
                &painter,
                tile.name(),
                Pos2::new(cell_rect.center().x, icon_rect.bottom() + 6.0),
                cell.x - 10.0,
                lp.label_size,
                alpha,
            );
        }

        if resp.clicked() {
            match tile {
                Tile::App { id, .. } => {
                    app.actions.push(Action::Launch(id.clone()));
                    if lp.close_after_launch {
                        app.actions.push(Action::CloseLaunchpad);
                    }
                }
                Tile::Folder { id, .. } => app.launchpad.open_folder = Some(id.clone()),
            }
        }
        if resp.drag_started()
            && matches!(tile, Tile::App { .. })
            && app.launchpad.search.is_empty()
        {
            app.launchpad.drag = Some(tile.id().to_string());
        }
        let tile_clone = tile.clone();
        resp.context_menu(|ui| tile_menu(app, ui, &tile_clone));
    }

    // --- Page dots ----------------------------------------------------------
    if pages > 1 {
        let dot_y = grid.bottom() + 28.0;
        let total_w = pages as f32 * 16.0;
        for p in 0..pages {
            let c = Pos2::new(
                full.center().x - total_w / 2.0 + 8.0 + p as f32 * 16.0,
                dot_y,
            );
            let active = p == app.launchpad.page;
            let col = Color32::from_white_alpha(((if active { 230.0 } else { 90.0 }) * t) as u8);
            painter.circle_filled(c, 3.6, col);
            let r = ui.interact(
                Rect::from_center_size(c, Vec2::splat(14.0)),
                Id::unique(("lp-dot", p)),
                Sense::click(),
            );
            if r.clicked() {
                app.launchpad.page = p;
            }
        }
    }

    // --- Dragging -----------------------------------------------------------
    if let Some(drag_id) = app.launchpad.drag.clone() {
        let released = ctx.input(|i| !i.pointer.primary_down());
        if let Some(p) = pointer {
            if let Some(tile) = items.iter().find(|t| t.id() == drag_id) {
                let r = Rect::from_center_size(p, Vec2::splat(icon * 1.08));
                draw_tile(app, &painter, tile, r, 0.95, false, false, &pal);
            }
            // Hold near the screen edge to flip pages.
            let near_edge = p.x < full.left() + 50.0 || p.x > full.right() - 50.0;
            if near_edge {
                let since = *app.launchpad.edge_since.get_or_insert_with(Instant::now);
                if since.elapsed() > Duration::from_millis(600) {
                    if p.x < full.center().x {
                        app.launchpad.page = app.launchpad.page.saturating_sub(1);
                    } else if app.launchpad.page + 1 < pages {
                        app.launchpad.page += 1;
                    }
                    app.launchpad.edge_since = None;
                }
            } else {
                app.launchpad.edge_since = None;
            }
        }
        if released {
            app.launchpad.drag = None;
            app.launchpad.edge_since = None;
            if let Some((ti, onto)) = drop_target {
                drop_app(app, &items, &drag_id, ti, onto);
            }
        }
        ctx.request_repaint();
    }

    // --- Folder overlay -----------------------------------------------------
    if let Some(fid) = app.launchpad.open_folder.clone() {
        folder_overlay(app, ui, &fid, full, icon, &lp, t);
    }

    // --- Add apps panel ---------------------------------------------------------
    if app.launchpad.adding {
        add_panel(app, ui, full);
    }

    // --- Files dropped onto Launchpad are added to it ------------------------------
    let dropped: Vec<std::path::PathBuf> = ctx.input(|i| {
        i.raw
            .dropped_files
            .iter()
            .map(|f| f.path().to_path_buf())
            .collect()
    });
    for path in dropped {
        let p = path.to_string_lossy().to_string();
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        add_extra(app, config::path_id(&p), name, Some(p));
    }

    // --- Prompt (rename / new folder) -----------------------------------------
    prompt_ui(app, &ctx);

    // --- Input ----------------------------------------------------------------
    let (esc, left, right, enter, scroll) = ctx.input(|i| {
        (
            i.key_pressed(Key::Escape),
            i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::PageUp),
            i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::PageDown),
            i.key_pressed(Key::Enter),
            i.smooth_scroll_delta,
        )
    });
    let typing = !app.launchpad.search.is_empty();
    if esc {
        if app.launchpad.prompt.is_some() {
            app.launchpad.prompt = None;
        } else if app.launchpad.adding {
            app.launchpad.adding = false;
            app.launchpad.focus_search = true;
        } else if app.launchpad.open_folder.is_some() {
            close_folder(app);
        } else if typing {
            app.launchpad.search.clear();
        } else {
            app.actions.push(Action::CloseLaunchpad);
        }
    }
    if app.launchpad.prompt.is_none()
        && app.launchpad.open_folder.is_none()
        && !app.launchpad.adding
    {
        if (left && !typing) && app.launchpad.page > 0 {
            app.launchpad.page -= 1;
        }
        if (right && !typing) && app.launchpad.page + 1 < pages {
            app.launchpad.page += 1;
        }
        if enter && typing {
            if let Some(Tile::App { id, .. }) = items.first() {
                app.actions.push(Action::Launch(id.clone()));
                app.actions.push(Action::CloseLaunchpad);
            }
        }
        // Mouse wheel / trackpad swipe flips pages.
        let delta = if scroll.x.abs() > scroll.y.abs() {
            -scroll.x
        } else {
            -scroll.y
        };
        app.launchpad.scroll_accum += delta;
        if app.launchpad.scroll_accum.abs() > 90.0 {
            if app.launchpad.scroll_accum > 0.0 && app.launchpad.page + 1 < pages {
                app.launchpad.page += 1;
            } else if app.launchpad.scroll_accum < 0.0 && app.launchpad.page > 0 {
                app.launchpad.page -= 1;
            }
            app.launchpad.scroll_accum = 0.0;
        }
        if delta == 0.0 {
            app.launchpad.scroll_accum *= 0.8;
        }
    }

    if bg.clicked()
        && app.launchpad.prompt.is_none()
        && app.launchpad.open_folder.is_none()
        && !app.launchpad.adding
    {
        app.actions.push(Action::CloseLaunchpad);
    }
    let _ = tile_rects;
}

fn draw_magnifier(p: &Painter, c: Pos2, color: Color32) {
    let center = c + Vec2::new(-1.5, -1.5);
    p.circle_stroke(center, 5.0, Stroke::new(1.6, color));
    p.line_segment(
        [center + Vec2::new(3.6, 3.6), center + Vec2::new(7.5, 7.5)],
        Stroke::new(1.8, color),
    );
}

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

#[allow(clippy::too_many_arguments)]
fn draw_tile(
    app: &mut Mirage,
    painter: &Painter,
    tile: &Tile,
    rect: Rect,
    alpha: f32,
    pressed: bool,
    highlight: bool,
    pal: &Palette,
) {
    let a = (alpha * 255.0) as u8;
    let tint = if pressed {
        Color32::from_rgba_unmultiplied(160, 160, 160, a)
    } else {
        Color32::from_white_alpha(a)
    };
    if highlight {
        painter.rect_filled(
            rect.expand(rect.width() * 0.08),
            radius(rect.width() * 0.28),
            Color32::from_white_alpha(60),
        );
    }
    match tile {
        Tile::App { id, name } => {
            let tex = app.icon(id);
            draw_texture_or_letter(painter, tex, rect, tint, true, name, pal);
        }
        Tile::Folder { apps, .. } => {
            let w = rect.width();
            let r = rect.shrink(w * 0.06);
            painter.rect_filled(
                r,
                radius(w * 0.24),
                Color32::from_white_alpha((70.0 * alpha) as u8),
            );
            let inner = r.shrink(w * 0.12);
            let mini = inner.width() / 3.0;
            for (k, aid) in apps.iter().take(9).enumerate() {
                let (cx, cy) = ((k % 3) as f32, (k / 3) as f32);
                let mr = Rect::from_min_size(
                    Pos2::new(inner.left() + cx * mini, inner.top() + cy * mini),
                    Vec2::splat(mini),
                )
                .shrink(mini * 0.08);
                let tex = app.icon(aid);
                draw_texture_or_letter(
                    painter,
                    tex,
                    mr,
                    tint,
                    false,
                    aid.trim_start_matches("app:"),
                    pal,
                );
            }
        }
    }
}

fn draw_label(painter: &Painter, text: &str, top_center: Pos2, max_w: f32, size: f32, alpha: f32) {
    let font = FontId::proportional(size);
    let col = Color32::from_white_alpha((245.0 * alpha) as u8);
    let mut s = text.to_string();
    let mut g = painter.layout_no_wrap(s.clone(), font.clone(), col);
    while g.size().x > max_w && s.chars().count() > 3 {
        s = s.chars().take(s.chars().count() - 2).collect();
        g = painter.layout_no_wrap(format!("{}…", s.trim_end()), font.clone(), col);
    }
    let pos = Pos2::new(top_center.x - g.size().x / 2.0, top_center.y);
    // Soft shadow keeps labels readable on bright wallpapers.
    let shadow_g = painter.layout_no_wrap(
        g.text().to_string(),
        font,
        Color32::from_black_alpha((120.0 * alpha) as u8),
    );
    painter.galley(pos + Vec2::new(0.0, 1.0), shadow_g, Color32::BLACK);
    painter.galley(pos, g, col);
}

fn tile_menu(app: &mut Mirage, ui: &mut Ui, tile: &Tile) {
    match tile {
        Tile::App { id, name } => {
            if ui.button("Open").clicked() {
                app.actions.push(Action::Launch(id.clone()));
                if app.cfg.launchpad.close_after_launch {
                    app.actions.push(Action::CloseLaunchpad);
                }
                ui.close();
            }
            if app.cfg.is_pinned(id) {
                if ui.button("Remove from Dock").clicked() {
                    app.actions.push(Action::Unpin(id.clone()));
                    ui.close();
                }
            } else if ui.button("Keep in Dock").clicked() {
                app.actions.push(Action::Pin {
                    id: id.clone(),
                    name: name.clone(),
                });
                ui.close();
            }
            ui.separator();
            if ui.button("Rename…").clicked() {
                app.launchpad.prompt = Some(Prompt {
                    title: "Rename app".into(),
                    text: name.clone(),
                    kind: PromptKind::RenameApp(id.clone()),
                });
                ui.close();
            }
            if app.cfg.renames.contains_key(id) && ui.button("Restore Original Name").clicked() {
                app.cfg.renames.remove(id);
                ui.close();
            }
            if ui.button("Change Icon…").clicked() {
                app.open_icon_picker(id);
                ui.close();
            }
            if app.cfg.custom_icons.contains_key(id) && ui.button("Reset Icon").clicked() {
                app.cfg.custom_icons.remove(id);
                ui.close();
            }
            ui.separator();
            ui.menu_button("Move to Folder", |ui| {
                let folders: Vec<(String, String)> = app
                    .cfg
                    .folders
                    .iter()
                    .map(|f| (f.id.clone(), f.name.clone()))
                    .collect();
                for (fid, fname) in folders {
                    if ui.button(fname).clicked() {
                        move_to_folder(app, id, Some(&fid));
                        ui.close();
                    }
                }
                if ui.button("New Folder…").clicked() {
                    app.launchpad.prompt = Some(Prompt {
                        title: "New folder".into(),
                        text: "New Folder".into(),
                        kind: PromptKind::NewFolderWith(id.clone()),
                    });
                    ui.close();
                }
            });
            if app.cfg.folder_of(id).is_some() && ui.button("Remove from Folder").clicked() {
                move_to_folder(app, id, None);
                ui.close();
            }
            ui.separator();
            if ui.button("Remove from Launchpad").clicked() {
                if app.cfg.launchpad_extra.iter().any(|e| &e.id == id) {
                    app.cfg.launchpad_extra.retain(|e| &e.id != id);
                } else {
                    app.cfg.launchpad_shown.retain(|s| s != id);
                    app.cfg.hidden_apps.push(id.clone());
                }
                move_to_folder(app, id, None);
                ui.close();
            }
            if let Target::App(p) = parse_id(id) {
                if let Some(exe) = app.catalog_entry(p).and_then(|a| a.exe.clone()) {
                    if ui.button("Show in File Explorer").clicked() {
                        crate::platform::sys::reveal_in_explorer(&exe);
                        ui.close();
                    }
                }
            }
        }
        Tile::Folder { id, name, .. } => {
            if ui.button("Open").clicked() {
                app.launchpad.open_folder = Some(id.clone());
                ui.close();
            }
            if ui.button("Rename…").clicked() {
                app.launchpad.prompt = Some(Prompt {
                    title: "Rename folder".into(),
                    text: name.clone(),
                    kind: PromptKind::RenameFolder(id.clone()),
                });
                ui.close();
            }
            if ui.button("Delete Folder (keeps apps)").clicked() {
                app.cfg.folders.retain(|f| &f.id != id);
                ui.close();
            }
        }
    }
}

fn move_to_folder(app: &mut Mirage, app_id: &str, folder: Option<&str>) {
    for f in app.cfg.folders.iter_mut() {
        f.apps.retain(|a| a != app_id);
    }
    if let Some(fid) = folder {
        if let Some(f) = app.cfg.folders.iter_mut().find(|f| f.id == fid) {
            f.apps.push(app_id.to_string());
        }
    }
}

fn new_folder_id() -> String {
    format!("folder:{}", chrono::Local::now().timestamp_millis())
}

/// Drop `drag_id` on tile `target`: into a folder, a new folder (onto an app's centre), or reorder.
fn drop_app(app: &mut Mirage, items: &[Tile], drag_id: &str, target: usize, onto: bool) {
    let Some(t) = items.get(target) else { return };
    match (t, onto) {
        (Tile::Folder { id, .. }, _) => move_to_folder(app, drag_id, Some(id)),
        (Tile::App { id: other, .. }, true) => {
            let fid = new_folder_id();
            app.cfg.folders.push(Folder {
                id: fid.clone(),
                name: "Folder".into(),
                apps: vec![],
            });
            move_to_folder(app, other, Some(&fid));
            move_to_folder(app, drag_id, Some(&fid));
            app.launchpad.prompt = Some(Prompt {
                title: "Name this folder".into(),
                text: "Folder".into(),
                kind: PromptKind::RenameFolder(fid),
            });
        }
        (Tile::App { id: other, .. }, false) => {
            // Switch to a custom order that starts from what's on screen now.
            let mut order: Vec<String> = items.iter().map(|t| t.id().to_string()).collect();
            order.retain(|o| o != drag_id);
            let pos = order.iter().position(|o| o == other).unwrap_or(order.len());
            order.insert(pos, drag_id.to_string());
            app.cfg.launchpad_order = order;
            app.cfg.launchpad.sort = SortMode::Custom;
        }
    }
}

fn close_folder(app: &mut Mirage) {
    app.launchpad.open_folder = None;
    // Folders with fewer than one app dissolve.
    app.cfg.folders.retain(|f| !f.apps.is_empty());
}

/// An open folder: a panel above everything; clicking outside it closes the folder.
fn folder_overlay(
    app: &mut Mirage,
    ui: &mut Ui,
    fid: &str,
    full: Rect,
    icon: f32,
    lp: &config::LaunchpadCfg,
    t: f32,
) {
    let Some(folder) = app.cfg.folders.iter().find(|f| f.id == fid).cloned() else {
        app.launchpad.open_folder = None;
        return;
    };
    let pal = app.palette;
    let painter = ui.painter().clone();
    painter.rect_filled(
        full,
        CornerRadius::ZERO,
        Color32::from_black_alpha((90.0 * t) as u8),
    );
    // Sits above the app grid so tiles behind the folder can't be clicked.
    let blocker = ui.interact(full, Id::unique("lp-folder-blocker"), Sense::click());

    let n = folder.apps.len().max(1);
    let cols = n.clamp(1, 5);
    let rows = n.div_ceil(cols).min(4);
    let cell = Vec2::new(icon * 1.55, icon * 1.2 + lp.label_size * 1.8);
    let size = Vec2::new(cols as f32 * cell.x + 60.0, rows as f32 * cell.y + 110.0);
    let panel = Rect::from_center_size(full.center(), size);
    let sh = Shadow {
        offset: [0, 10],
        blur: 40,
        spread: 0,
        color: Color32::from_black_alpha(90),
    };
    painter.add(sh.as_shape(panel, CornerRadius::same(30)));
    painter.rect(
        panel,
        CornerRadius::same(30),
        Color32::from_white_alpha(46),
        Stroke::new(1.0, Color32::from_white_alpha(40)),
        StrokeKind::Inside,
    );
    let panel_resp = ui.interact(panel, Id::unique("lp-folder-panel"), Sense::click());
    if blocker.clicked() && app.launchpad.prompt.is_none() {
        close_folder(app);
        return;
    }
    let _ = panel_resp;

    // Editable title.
    if let Some(f) = app.cfg.folders.iter_mut().find(|f| f.id == fid) {
        let title_rect = Rect::from_center_size(
            Pos2::new(panel.center().x, panel.top() + 42.0),
            Vec2::new(size.x - 80.0, 34.0),
        );
        ui.put(
            title_rect,
            TextEdit::singleline(&mut f.name)
                .frame(egui::Frame::NONE)
                .align(Align2::CENTER_CENTER)
                .font(FontId::new(24.0, crate::theme::bold()))
                .text_color(Color32::WHITE),
        );
    }

    let grid_left = panel.left() + 30.0;
    let grid_top = panel.top() + 80.0;
    for (k, aid) in folder.apps.iter().enumerate().take(cols * 4) {
        let (r, c) = (k / cols, k % cols);
        let cr = Rect::from_min_size(
            Pos2::new(grid_left + c as f32 * cell.x, grid_top + r as f32 * cell.y),
            cell,
        );
        let ir = Rect::from_center_size(
            Pos2::new(cr.center().x, cr.top() + icon / 2.0 + 4.0),
            Vec2::splat(icon),
        );
        let name = app.any_name(aid);
        let resp = ui.interact(cr, Id::unique(("lp-folder-item", aid)), Sense::click());
        let tile = Tile::App {
            id: aid.clone(),
            name: name.clone(),
        };
        draw_tile(
            app,
            &painter,
            &tile,
            ir,
            t,
            resp.is_pointer_button_down_on(),
            false,
            &pal,
        );
        if lp.show_labels {
            draw_label(
                &painter,
                &name,
                Pos2::new(cr.center().x, ir.bottom() + 6.0),
                cell.x - 8.0,
                lp.label_size,
                t,
            );
        }
        if resp.clicked() {
            app.actions.push(Action::Launch(aid.clone()));
            if lp.close_after_launch {
                app.actions.push(Action::CloseLaunchpad);
            }
        }
        resp.context_menu(|ui| tile_menu(app, ui, &tile));
    }
}

fn prompt_ui(app: &mut Mirage, ctx: &egui::Context) {
    let Some(prompt) = app.launchpad.prompt.as_mut() else {
        return;
    };
    let mut done: Option<bool> = None;
    egui::Modal::new(Id::unique("lp-prompt")).show(ctx, |ui| {
        ui.set_width(300.0);
        ui.heading(&prompt.title);
        ui.add_space(6.0);
        let r = ui.add(TextEdit::singleline(&mut prompt.text).desired_width(f32::INFINITY));
        r.request_focus();
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            done = Some(true);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("OK").clicked() {
                done = Some(true);
            }
            if ui.button("Cancel").clicked() {
                done = Some(false);
            }
        });
    });
    let Some(ok) = done else { return };
    let prompt = app.launchpad.prompt.take().unwrap();
    if !ok {
        return;
    }
    let text = prompt.text.trim().to_string();
    match prompt.kind {
        PromptKind::RenameApp(id) => {
            if text.is_empty() {
                app.cfg.renames.remove(&id);
            } else {
                app.cfg.renames.insert(id.clone(), text.clone());
                if let Some(p) = app.cfg.pinned.iter_mut().find(|p: &&mut Pin| p.id == id) {
                    p.name = text;
                }
            }
        }
        PromptKind::RenameFolder(fid) => {
            if let Some(f) = app.cfg.folders.iter_mut().find(|f| f.id == fid) {
                f.name = if text.is_empty() {
                    "Folder".into()
                } else {
                    text
                };
            }
        }
        PromptKind::NewFolderWith(aid) => {
            let fid = new_folder_id();
            app.cfg.folders.push(Folder {
                id: fid.clone(),
                name: if text.is_empty() {
                    "Folder".into()
                } else {
                    text
                },
                apps: vec![],
            });
            move_to_folder(app, &aid, Some(&fid));
        }
    }
}

// ---------------------------------------------------------------------------
// "Add apps" panel
// ---------------------------------------------------------------------------

pub fn open_add_panel(app: &mut Mirage) {
    app.launchpad.adding = true;
    app.launchpad.add_search.clear();
    app.launchpad.add_focus = true;
    if app.discovered.is_none() {
        app.services.discover_apps();
    }
}

pub fn add_extra(app: &mut Mirage, id: String, name: String, icon: Option<String>) {
    app.cfg.hidden_apps.retain(|h| h != &id);
    if !app.cfg.launchpad_extra.iter().any(|e| e.id == id) {
        app.cfg
            .launchpad_extra
            .push(config::ExtraApp { id, name, icon });
    }
}

/// One row in the panel: something that could be added.
struct Candidate {
    id: String,
    name: String,
    source: Source,
    icon: Option<String>,
}

fn candidates(app: &Mirage) -> Vec<Candidate> {
    let shown: std::collections::HashSet<String> =
        visible_apps(app).into_iter().map(|(id, _)| id).collect();
    let mut out: Vec<Candidate> = app
        .discovered
        .clone()
        .unwrap_or_default()
        .into_iter()
        .map(|f| Candidate {
            id: f.id,
            name: f.name,
            source: f.source,
            icon: f.icon,
        })
        .collect();
    // Start-menu apps that are hidden (by you or by the clutter filter).
    for a in &app.catalog {
        let id = config::app_id(&a.parsing);
        if !shown.contains(&id) {
            out.push(Candidate {
                id,
                name: a.name.clone(),
                source: Source::StartMenu,
                icon: None,
            });
        }
    }
    // Don't offer the same app twice (e.g. a desktop shortcut to something in Start).
    let names: std::collections::HashSet<String> = visible_apps(app)
        .into_iter()
        .map(|(_, n)| n.to_lowercase())
        .collect();
    let mut seen = std::collections::HashSet::new();
    out.retain(|c| {
        let key = c.name.to_lowercase();
        let already_extra = app.cfg.launchpad_extra.iter().any(|e| e.id == c.id);
        (already_extra || !names.contains(&key) || c.source == Source::StartMenu)
            && seen.insert(key)
    });
    out
}

fn is_added(app: &Mirage, c: &Candidate, shown: &std::collections::HashSet<String>) -> bool {
    shown.contains(&c.id) || app.cfg.launchpad_extra.iter().any(|e| e.id == c.id)
}

fn add_panel(app: &mut Mirage, ui: &mut Ui, full: Rect) {
    let painter = ui.painter().clone();
    painter.rect_filled(full, CornerRadius::ZERO, Color32::from_black_alpha(110));
    let blocker = ui.interact(full, Id::unique("lp-add-blocker"), Sense::click());

    let size = Vec2::new(
        760.0_f32.min(full.width() - 80.0),
        (full.height() - 180.0).clamp(320.0, 680.0),
    );
    let panel = Rect::from_center_size(full.center(), size);
    let sh = Shadow {
        offset: [0, 12],
        blur: 40,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    painter.add(sh.as_shape(panel, CornerRadius::same(22)));
    painter.rect(
        panel,
        CornerRadius::same(22),
        Color32::from_rgba_unmultiplied(30, 30, 38, 235),
        Stroke::new(1.0, Color32::from_white_alpha(40)),
        StrokeKind::Inside,
    );
    let panel_resp = ui.interact(panel, Id::unique("lp-add-panel"), Sense::click());
    if blocker.clicked() && !panel_resp.hovered() {
        app.launchpad.adding = false;
        app.launchpad.focus_search = true;
        return;
    }

    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(panel.shrink(22.0)));
    let ui = &mut child;
    ui.visuals_mut().override_text_color = Some(Color32::from_gray(235));
    ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::from_white_alpha(28);
    ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::from_white_alpha(50);
    ui.visuals_mut().extreme_bg_color = Color32::from_white_alpha(20);

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Add apps to Launchpad")
                .size(22.0)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(egui::RichText::new("Done").size(15.0)).clicked() {
                app.launchpad.adding = false;
                app.launchpad.focus_search = true;
            }
            if ui
                .button("Rescan")
                .on_hover_text("Look for newly installed games and programs")
                .clicked()
            {
                app.discovered = None;
                app.services.discover_apps();
            }
        });
    });
    ui.label(
        egui::RichText::new("Your games, desktop shortcuts and installed programs. Click Add — no folder digging needed.")
            .color(Color32::from_gray(170)),
    );
    ui.add_space(8.0);
    let search = ui.add(
        TextEdit::singleline(&mut app.launchpad.add_search)
            .hint_text("Search for an app or game")
            .desired_width(f32::INFINITY)
            .font(FontId::proportional(15.0)),
    );
    if app.launchpad.add_focus {
        search.request_focus();
        app.launchpad.add_focus = false;
    }
    ui.add_space(8.0);

    let q = app.launchpad.add_search.trim().to_lowercase();
    let list: Vec<Candidate> = candidates(app)
        .into_iter()
        .filter(|c| q.is_empty() || c.name.to_lowercase().contains(&q))
        .collect();
    let shown: std::collections::HashSet<String> =
        visible_apps(app).into_iter().map(|(id, _)| id).collect();
    let footer_h = 44.0;
    egui::ScrollArea::vertical()
        .max_height(ui.available_height() - footer_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if app.discovered.is_none() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Looking for games and programs…");
                });
            }
            if list.is_empty() && app.discovered.is_some() {
                ui.label(
                    egui::RichText::new("Nothing found. Try Browse below.")
                        .color(Color32::from_gray(170)),
                );
            }
            let mut last: Option<Source> = None;
            for c in &list {
                if last != Some(c.source) {
                    ui.add_space(6.0);
                    let title = match c.source {
                        Source::Steam => "Steam games",
                        Source::Epic => "Epic Games",
                        Source::Desktop => "On your desktop",
                        Source::Installed => "Installed programs",
                        Source::StartMenu => "Hidden Start menu apps",
                    };
                    ui.label(
                        egui::RichText::new(title)
                            .size(13.0)
                            .color(Color32::from_gray(150))
                            .strong(),
                    );
                    last = Some(c.source);
                }
                let added = is_added(app, c, &shown);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    let tex = candidate_icon(app, c);
                    draw_texture_or_letter(
                        ui.painter(),
                        tex,
                        r,
                        Color32::WHITE,
                        false,
                        &c.name,
                        &app.palette,
                    );
                    ui.label(egui::RichText::new(&c.name).size(14.5));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if added {
                            if ui
                                .button("✓ Added")
                                .on_hover_text("Click to remove")
                                .clicked()
                            {
                                remove_candidate(app, c);
                            }
                        } else if ui.button(egui::RichText::new("Add").strong()).clicked() {
                            add_candidate(app, c);
                        }
                    });
                });
            }
        });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui.button("Browse for a program or shortcut…").clicked() {
            app.actions.push(Action::AddToLaunchpadFromFile);
        }
        ui.label(
            egui::RichText::new("Tip: you can also drag any app, shortcut or game onto Launchpad.")
                .color(Color32::from_gray(150)),
        );
    });
}

fn candidate_icon(app: &mut Mirage, c: &Candidate) -> Option<egui::TextureId> {
    if c.source == Source::StartMenu || app.cfg.launchpad_extra.iter().any(|e| e.id == c.id) {
        return app.icon(&c.id);
    }
    match &c.icon {
        Some(p) => app.found_icon(p),
        None => app.icon(&c.id),
    }
}

fn add_candidate(app: &mut Mirage, c: &Candidate) {
    if c.source == Source::StartMenu {
        app.cfg.hidden_apps.retain(|h| h != &c.id);
        if !app.cfg.launchpad_shown.contains(&c.id) {
            app.cfg.launchpad_shown.push(c.id.clone());
        }
    } else {
        add_extra(app, c.id.clone(), c.name.clone(), c.icon.clone());
    }
}

fn remove_candidate(app: &mut Mirage, c: &Candidate) {
    if app.cfg.launchpad_extra.iter().any(|e| e.id == c.id) {
        app.cfg.launchpad_extra.retain(|e| e.id != c.id);
    } else {
        app.cfg.launchpad_shown.retain(|s| s != &c.id);
        app.cfg.hidden_apps.push(c.id.clone());
    }
}

//! First-run setup: a short, friendly walkthrough (look, dock, icons, desktop) shown
//! the first time Mirage starts. Everything applies live, so the real dock and menu
//! bar change behind it as you choose. Re-run any time from Settings → About.

use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2,
};

use crate::app::Mirage;
use crate::config::{Edge, ThemeMode};
use crate::design;
use crate::theme::{self, glyph};

#[derive(Default)]
pub struct SetupState {
    pub step: usize,
}

const STEPS: usize = 7;
pub const SIZE: Vec2 = Vec2::new(920.0, 650.0);

fn titles(step: usize) -> (&'static str, &'static str) {
    match step {
        0 => (
            "Welcome to Mirage",
            "Let's set up your new desktop. It only takes a minute.",
        ),
        1 => (
            "Choose your look",
            "Light, dark, or matching Windows, plus an accent colour and glass style.",
        ),
        2 => (
            "Set up your dock",
            "Where it sits, how big it is, and how it behaves.",
        ),
        3 => (
            "Pick an icon style",
            "Give every app a matching look. You can change this any time.",
        ),
        4 => (
            "Add a desktop clock",
            "A big, modern clock on your wallpaper. You can fine-tune it later in Settings.",
        ),
        5 => (
            "Start with Windows?",
            "Open Mirage automatically when you sign in, so your dock is always there.",
        ),
        _ => ("You're all set", "Here are a few things worth knowing."),
    }
}

/// Draws the setup over the whole screen. Returns true while it's showing.
pub fn show(app: &mut Mirage, ui: &mut Ui) {
    let full = ui.max_rect();
    let accent = design::accent(app.cfg.appearance.accent);
    let painter = ui.painter().clone();
    // Setup has its own window, exactly this size.
    let body = full;
    painter.rect_filled(body, CornerRadius::ZERO, design::BG_BOTTOM);
    design::gradient(&painter, body, design::BG_TOP, design::BG_BOTTOM);

    // Hero band.
    let hero = Rect::from_min_max(
        body.min + Vec2::splat(1.0),
        Pos2::new(body.right() - 1.0, body.top() + 150.0),
    );
    {
        let p = painter.with_clip_rect(hero);
        p.rect_filled(hero, CornerRadius::ZERO, design::HERO);
        design::gradient(
            &p,
            hero.shrink2(Vec2::new(0.0, 22.0))
                .translate(Vec2::new(0.0, 22.0)),
            design::HERO,
            Color32::from_rgb(228, 232, 246),
        );
    }
    let (title, subtitle) = titles(app.setup.step);
    painter.text(
        hero.left_center() + Vec2::new(44.0, -16.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(34.0),
        design::HERO_TEXT,
    );
    painter.text(
        hero.left_center() + Vec2::new(45.0, 22.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(14.5),
        design::HERO_DIM,
    );
    if let Some(logo) = app.logo_texture() {
        let r = Rect::from_center_size(
            Pos2::new(hero.right() - 110.0, hero.center().y),
            Vec2::splat(108.0),
        );
        painter.image(
            logo,
            r,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    // Skip link.
    let skip = Rect::from_min_size(
        Pos2::new(hero.right() - 90.0, hero.top() + 12.0),
        Vec2::new(78.0, 22.0),
    );
    let skip_resp = ui.interact(skip, Id::unique("setup-skip"), Sense::click());
    painter.text(
        skip.center(),
        Align2::CENTER_CENTER,
        if app.setup.step + 1 < STEPS {
            "Skip setup"
        } else {
            ""
        },
        FontId::proportional(12.5),
        if skip_resp.hovered() {
            design::HERO_TEXT
        } else {
            design::HERO_DIM
        },
    );
    if skip_resp.clicked() {
        finish(app);
        return;
    }

    // Content.
    let content = Rect::from_min_max(
        Pos2::new(body.left() + 40.0, hero.bottom() + 28.0),
        Pos2::new(body.right() - 40.0, body.bottom() - 80.0),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(content));
    design::apply_widget_style(&mut child, accent);
    match app.setup.step {
        0 => welcome(app, &mut child, content),
        1 => look(app, &mut child, content, accent),
        2 => dock(app, &mut child, content, accent),
        3 => icons(app, &mut child, content, accent),
        4 => clock(app, &mut child, content, accent),
        5 => startup(app, &mut child, content, accent),
        _ => done(app, &mut child, content),
    }

    // Footer: dots + Back / Next.
    let fy = body.bottom() - 44.0;
    for i in 0..STEPS {
        let c = Pos2::new(
            body.center().x - (STEPS as f32 - 1.0) * 9.0 + i as f32 * 18.0,
            fy,
        );
        let on = i == app.setup.step;
        painter.circle_filled(
            c,
            if on { 4.5 } else { 3.5 },
            if on {
                accent
            } else {
                Color32::from_white_alpha(70)
            },
        );
    }
    if app.setup.step > 0 {
        let back = Rect::from_min_size(
            Pos2::new(body.left() + 40.0, fy - 20.0),
            Vec2::new(110.0, 40.0),
        );
        if design::secondary_button(ui, back, "Back") {
            app.setup.step -= 1;
        }
    }
    let last = app.setup.step + 1 >= STEPS;
    let next = Rect::from_min_size(
        Pos2::new(body.right() - 40.0 - 190.0, fy - 20.0),
        Vec2::new(190.0, 40.0),
    );
    let label = match app.setup.step {
        0 => "Get started",
        _ if last => "Start using Mirage",
        _ => "Continue",
    };
    if design::primary_button(ui, next, label, if last { design::GREEN } else { accent }) {
        if last {
            finish(app);
        } else {
            app.setup.step += 1;
        }
    }
}

pub fn finish(app: &mut Mirage) {
    app.cfg.setup_done = true;
    app.cfg.setup_version = env!("CARGO_PKG_VERSION").to_string();
    app.setup.step = 0;
}

fn option_card(
    ui: &mut Ui,
    r: Rect,
    id: &str,
    selected: bool,
    accent: Color32,
    title: &str,
    sub: &str,
) -> bool {
    let resp = design::card(
        ui,
        r,
        Some(Id::unique(("setup-card", id))),
        selected,
        accent,
    );
    let p = ui.painter();
    p.text(
        Pos2::new(r.left() + 16.0, r.bottom() - 40.0),
        Align2::LEFT_CENTER,
        title,
        FontId::new(15.0, theme::bold()),
        design::TEXT,
    );
    if !sub.is_empty() {
        p.text(
            Pos2::new(r.left() + 16.0, r.bottom() - 20.0),
            Align2::LEFT_CENTER,
            sub,
            FontId::proportional(12.0),
            design::TEXT_DIM,
        );
    }
    if selected {
        let c = Pos2::new(r.right() - 18.0, r.top() + 18.0);
        p.circle_filled(c, 10.0, accent);
        p.text(
            c,
            Align2::CENTER_CENTER,
            "\u{E73E}",
            FontId::new(10.0, theme::icons()),
            Color32::WHITE,
        );
    }
    resp.map(|r| r.clicked()).unwrap_or(false)
}

fn label(ui: &Ui, pos: Pos2, text: &str) {
    ui.painter().text(
        pos,
        Align2::LEFT_TOP,
        text.to_uppercase(),
        FontId::new(11.5, theme::bold()),
        design::TEXT_DIM,
    );
}

fn switch_row(ui: &mut Ui, r: Rect, title: &str, sub: &str, value: &mut bool, accent: Color32) {
    design::card(ui, r, None, false, accent);
    let p = ui.painter();
    p.text(
        Pos2::new(r.left() + 16.0, r.center().y - 8.0),
        Align2::LEFT_CENTER,
        title,
        FontId::new(14.0, theme::bold()),
        design::TEXT,
    );
    p.text(
        Pos2::new(r.left() + 16.0, r.center().y + 10.0),
        Align2::LEFT_CENTER,
        sub,
        FontId::proportional(12.0),
        design::TEXT_DIM,
    );
    let s = Rect::from_center_size(
        Pos2::new(r.right() - 36.0, r.center().y),
        Vec2::new(44.0, 24.0),
    );
    design::switch(ui, s, value, accent, Id::unique(("setup-switch", title)));
}

fn welcome(app: &mut Mirage, ui: &mut Ui, area: Rect) {
    let items = [
        (
            glyph::APPS,
            "Dock",
            "Your apps along the bottom, with magnification",
            Color32::from_rgb(59, 89, 152),
        ),
        (
            glyph::SETTINGS,
            "Launchpad",
            "Every app you use, one click away",
            Color32::from_rgb(232, 72, 99),
        ),
        (
            "\u{E823}",
            "Modern Clock",
            "A big clock and date right on your wallpaper",
            Color32::from_rgb(0, 126, 229),
        ),
        (
            glyph::VOLUME,
            "Control Center",
            "Wi-Fi, Bluetooth, sound and power",
            Color32::from_rgb(103, 80, 214),
        ),
    ];
    let w = (area.width() - 3.0 * 16.0) / 4.0;
    for (i, (icon, title, sub, col)) in items.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(area.left() + i as f32 * (w + 16.0), area.top() + 20.0),
            Vec2::new(w, 200.0),
        );
        design::card(ui, r, None, false, *col);
        let p = ui.painter();
        let c = Pos2::new(r.center().x, r.top() + 56.0);
        p.circle_filled(c, 28.0, *col);
        p.text(
            c,
            Align2::CENTER_CENTER,
            *icon,
            FontId::new(22.0, theme::icons()),
            Color32::WHITE,
        );
        p.text(
            Pos2::new(r.center().x, r.top() + 112.0),
            Align2::CENTER_CENTER,
            *title,
            FontId::new(16.0, theme::bold()),
            design::TEXT,
        );
        let g = p.layout(
            sub.to_string(),
            FontId::proportional(12.5),
            design::TEXT_DIM,
            w - 28.0,
        );
        let gw = g.size().x;
        p.galley(
            Pos2::new(r.center().x - gw / 2.0, r.top() + 132.0),
            g,
            design::TEXT_DIM,
        );
    }
    let _ = app;
}

/// Tiny desktop preview in a given light/dark look.
fn mini_desktop(p: &egui::Painter, r: Rect, dark: bool, accent: Color32) {
    design::gradient(
        p,
        r,
        Color32::from_rgb(88, 110, 190),
        Color32::from_rgb(190, 120, 190),
    );
    let bar = Rect::from_min_size(r.min, Vec2::new(r.width(), 10.0));
    p.rect_filled(
        bar,
        CornerRadius::ZERO,
        if dark {
            Color32::from_rgba_unmultiplied(28, 28, 32, 200)
        } else {
            Color32::from_rgba_unmultiplied(245, 245, 250, 200)
        },
    );
    let dock = Rect::from_center_size(
        Pos2::new(r.center().x, r.bottom() - 14.0),
        Vec2::new(r.width() * 0.62, 16.0),
    );
    p.rect_filled(
        dock,
        CornerRadius::same(6),
        if dark {
            Color32::from_rgba_unmultiplied(28, 28, 32, 210)
        } else {
            Color32::from_rgba_unmultiplied(245, 245, 250, 210)
        },
    );
    let cols = [
        accent,
        Color32::from_rgb(255, 95, 87),
        Color32::from_rgb(40, 200, 64),
        Color32::from_rgb(255, 189, 46),
        Color32::from_rgb(191, 90, 242),
    ];
    for (i, c) in cols.iter().enumerate() {
        let x = dock.left() + 10.0 + i as f32 * ((dock.width() - 20.0) / 4.0);
        p.rect_filled(
            Rect::from_center_size(Pos2::new(x, dock.center().y), Vec2::splat(9.0)),
            CornerRadius::same(2),
            *c,
        );
    }
}

fn look(app: &mut Mirage, ui: &mut Ui, area: Rect, accent: Color32) {
    label(ui, area.min, "Appearance");
    let modes = [
        (ThemeMode::Auto, "Match Windows", "Follows your system"),
        (ThemeMode::Light, "Light", "Bright and airy"),
        (ThemeMode::Dark, "Dark", "Easy on the eyes"),
    ];
    let w = (area.width() - 2.0 * 16.0) / 3.0;
    for (i, (mode, title, sub)) in modes.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(area.left() + i as f32 * (w + 16.0), area.top() + 24.0),
            Vec2::new(w, 150.0),
        );
        let dark = match mode {
            ThemeMode::Auto => crate::platform::sys::system_dark_mode(),
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        };
        let selected = app.cfg.appearance.theme == *mode;
        if option_card(ui, r, title, selected, accent, title, sub) {
            app.cfg.appearance.theme = *mode;
        }
        let prev = Rect::from_min_size(
            r.min + Vec2::new(14.0, 14.0),
            Vec2::new(r.width() - 28.0, 70.0),
        );
        let p = ui.painter().with_clip_rect(prev);
        mini_desktop(&p, prev, dark, accent);
    }

    let y = area.top() + 196.0;
    label(ui, Pos2::new(area.left(), y), "Accent colour");
    let swatches: [[u8; 3]; 9] = [
        [10, 132, 255],
        [94, 92, 230],
        [191, 90, 242],
        [255, 55, 95],
        [255, 69, 58],
        [255, 159, 10],
        [255, 214, 10],
        [48, 209, 88],
        [100, 210, 255],
    ];
    for (i, c) in swatches.iter().enumerate() {
        let center = Pos2::new(area.left() + 16.0 + i as f32 * 42.0, y + 40.0);
        let r = Rect::from_center_size(center, Vec2::splat(30.0));
        let resp = ui.interact(r, Id::unique(("swatch", i)), Sense::click());
        let col = Color32::from_rgb(c[0], c[1], c[2]);
        if app.cfg.appearance.accent == *c {
            ui.painter()
                .circle_stroke(center, 17.0, Stroke::new(2.0, Color32::WHITE));
        }
        ui.painter()
            .circle_filled(center, if resp.hovered() { 14.5 } else { 13.0 }, col);
        if resp.clicked() {
            app.cfg.appearance.accent = *c;
        }
    }

    let y = y + 80.0;
    label(ui, Pos2::new(area.left(), y), "Glass style");
    let mut x = area.left();
    for preset in crate::settings::PRESETS {
        let g = ui.painter().layout_no_wrap(
            preset.name.to_string(),
            FontId::proportional(13.0),
            design::TEXT,
        );
        let r = Rect::from_min_size(Pos2::new(x, y + 24.0), Vec2::new(g.size().x + 28.0, 32.0));
        let resp = ui.interact(r, Id::unique(("glass", preset.name)), Sense::click());
        let fill = if resp.hovered() {
            design::CARD_HOVER
        } else {
            design::CARD
        };
        ui.painter().rect(
            r,
            CornerRadius::same(16),
            fill,
            Stroke::new(1.0, design::CARD_BORDER),
            StrokeKind::Inside,
        );
        ui.painter().galley(
            r.min + Vec2::new(14.0, (32.0 - g.size().y) / 2.0),
            g,
            design::TEXT,
        );
        if resp.clicked() {
            (preset.apply)(&mut app.cfg.appearance);
        }
        x = r.right() + 10.0;
    }
}

fn dock(app: &mut Mirage, ui: &mut Ui, area: Rect, accent: Color32) {
    label(ui, area.min, "Position");
    let w = (area.width() - 2.0 * 16.0) / 3.0;
    for (i, (edge, title)) in [
        (Edge::Left, "Left"),
        (Edge::Bottom, "Bottom"),
        (Edge::Right, "Right"),
    ]
    .iter()
    .enumerate()
    {
        let r = Rect::from_min_size(
            Pos2::new(area.left() + i as f32 * (w + 16.0), area.top() + 24.0),
            Vec2::new(w, 120.0),
        );
        if option_card(
            ui,
            r,
            title,
            app.cfg.dock.position == *edge,
            accent,
            title,
            "",
        ) {
            app.cfg.dock.position = *edge;
        }
        let screen = Rect::from_min_size(
            r.min + Vec2::new(16.0, 14.0),
            Vec2::new(r.width() - 32.0, 52.0),
        );
        let p = ui.painter();
        p.rect(
            screen,
            CornerRadius::same(6),
            Color32::from_white_alpha(14),
            Stroke::new(1.0, Color32::from_white_alpha(40)),
            StrokeKind::Inside,
        );
        let d = match edge {
            Edge::Bottom => Rect::from_center_size(
                Pos2::new(screen.center().x, screen.bottom() - 7.0),
                Vec2::new(screen.width() * 0.5, 7.0),
            ),
            Edge::Left => Rect::from_center_size(
                Pos2::new(screen.left() + 7.0, screen.center().y),
                Vec2::new(7.0, screen.height() * 0.6),
            ),
            Edge::Right => Rect::from_center_size(
                Pos2::new(screen.right() - 7.0, screen.center().y),
                Vec2::new(7.0, screen.height() * 0.6),
            ),
        };
        p.rect_filled(d, CornerRadius::same(3), accent);
    }

    let y = area.top() + 166.0;
    label(ui, Pos2::new(area.left(), y), "Icon size");
    let track = Rect::from_min_size(
        Pos2::new(area.left(), y + 32.0),
        Vec2::new(area.width() * 0.55, 12.0),
    );
    let frac = (app.cfg.dock.icon_size - 32.0) / (80.0 - 32.0);
    if let Some(v) = design::slider(ui, track, frac, accent, Id::unique("setup-dock-size")) {
        app.cfg.dock.icon_size = (32.0 + v * 48.0).round();
    }
    ui.painter().text(
        Pos2::new(track.right() + 16.0, track.center().y),
        Align2::LEFT_CENTER,
        format!("{:.0} pt", app.cfg.dock.icon_size),
        FontId::proportional(13.0),
        design::TEXT_DIM,
    );

    let y = y + 70.0;
    let half = (area.width() - 16.0) / 2.0;
    let d = &mut app.cfg.dock;
    switch_row(
        ui,
        Rect::from_min_size(Pos2::new(area.left(), y), Vec2::new(half, 64.0)),
        "Magnification",
        "Icons grow under the pointer",
        &mut d.magnification,
        accent,
    );
    switch_row(
        ui,
        Rect::from_min_size(
            Pos2::new(area.left() + half + 16.0, y),
            Vec2::new(half, 64.0),
        ),
        "Auto-hide",
        "Slides away until you need it",
        &mut d.autohide,
        accent,
    );
    switch_row(
        ui,
        Rect::from_min_size(Pos2::new(area.left(), y + 76.0), Vec2::new(half, 64.0)),
        "Show open apps",
        "Running apps appear in the dock",
        &mut d.show_running_apps,
        accent,
    );
    switch_row(
        ui,
        Rect::from_min_size(
            Pos2::new(area.left() + half + 16.0, y + 76.0),
            Vec2::new(half, 64.0),
        ),
        "Bounce on launch",
        "Icons hop while apps open",
        &mut d.bounce_on_launch,
        accent,
    );
}

fn icons(app: &mut Mirage, ui: &mut Ui, area: Rect, accent: Color32) {
    let mut presets: Vec<(String, String)> = vec![("original".into(), "Original".into())];
    presets.extend(
        crate::themes::THEMES
            .iter()
            .map(|t| (t.id.to_string(), t.name.to_string())),
    );
    presets.push(("logos".into(), "Brand logos".into()));
    let current = app
        .cfg
        .icon_preset
        .clone()
        .unwrap_or_else(|| "original".into());
    let cols = 4;
    let w = (area.width() - (cols as f32 - 1.0) * 14.0) / cols as f32;
    for (i, (id, name)) in presets.iter().enumerate() {
        let (r_i, c_i) = (i / cols, i % cols);
        let r = Rect::from_min_size(
            Pos2::new(
                area.left() + c_i as f32 * (w + 14.0),
                area.top() + r_i as f32 * 132.0,
            ),
            Vec2::new(w, 118.0),
        );
        if option_card(ui, r, id, *id == current, accent, name, "") && !app.settings.icon_busy {
            crate::settings::start_preset(app, id);
        }
        let previews = crate::settings::preset_previews(app, id);
        let no_previews = previews.is_empty();
        for (k, tex) in previews.into_iter().enumerate() {
            let ir = Rect::from_min_size(
                r.min + Vec2::new(16.0 + k as f32 * 46.0, 16.0),
                Vec2::splat(40.0),
            );
            if let Some(t) = tex {
                ui.painter().image(
                    t,
                    ir,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                ui.painter().rect_filled(
                    ir.shrink(3.0),
                    CornerRadius::same(9),
                    Color32::from_white_alpha(16),
                );
            }
        }
        if no_previews {
            ui.painter().text(
                r.min + Vec2::new(20.0, 36.0),
                Align2::LEFT_CENTER,
                "Aa",
                FontId::proportional(28.0),
                design::TEXT_DIM,
            );
        }
    }
    let status = if app.settings.icon_busy {
        app.settings.icon_status.clone()
    } else if app.settings.icon_status.is_empty() {
        "Icons are downloaded from open-source icon themes the first time (internet needed)."
            .to_string()
    } else {
        app.settings.icon_status.clone()
    };
    ui.painter().text(
        Pos2::new(area.left(), area.bottom() - 6.0),
        Align2::LEFT_BOTTOM,
        status,
        FontId::proportional(12.5),
        design::TEXT_DIM,
    );
}

fn clock(app: &mut Mirage, ui: &mut Ui, area: Rect, accent: Color32) {
    // Big live preview.
    let preview = Rect::from_min_size(area.min, Vec2::new(area.width(), 190.0));
    let mut pv = ui.new_child(egui::UiBuilder::new().max_rect(preview));
    if app.cfg.clock.enabled {
        crate::settings::clock_preview(&mut pv, &app.cfg.clock, accent, 190.0);
    } else {
        let p = ui.painter();
        p.rect_filled(
            preview,
            CornerRadius::same(12),
            Color32::from_white_alpha(10),
        );
        p.text(
            preview.center(),
            Align2::CENTER_CENTER,
            "No desktop clock",
            FontId::proportional(16.0),
            design::TEXT_DIM,
        );
    }

    let y = preview.bottom() + 18.0;
    let third = (area.width() - 2.0 * 16.0) / 3.0;
    let c = &mut app.cfg.clock;
    // On / off.
    for (i, (on, title)) in [(true, "Modern clock"), (false, "No clock")]
        .iter()
        .enumerate()
    {
        let r = Rect::from_min_size(
            Pos2::new(area.left() + i as f32 * (third + 16.0), y),
            Vec2::new(third, 44.0),
        );
        if chip(ui, r, title, c.enabled == *on, accent) {
            c.enabled = *on;
        }
    }
    let r = Rect::from_min_size(
        Pos2::new(area.left() + 2.0 * (third + 16.0), y),
        Vec2::new(third, 44.0),
    );
    let time_label = if c.time_24h {
        "24-hour time"
    } else {
        "12-hour time (AM/PM)"
    };
    if chip(ui, r, time_label, false, accent) {
        c.time_24h = !c.time_24h;
    }
    // Position.
    let y = y + 60.0;
    label(ui, Pos2::new(area.left(), y), "Where on the screen");
    let spots = [
        ("Centre", 0.5, 0.5),
        ("Upper centre", 0.5, 0.3),
        ("Top left", 0.0, 0.12),
        ("Top right", 1.0, 0.12),
    ];
    let w = (area.width() - 3.0 * 12.0) / 4.0;
    for (i, (name, x, yy)) in spots.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(area.left() + i as f32 * (w + 12.0), y + 24.0),
            Vec2::new(w, 38.0),
        );
        let on = (c.x - x).abs() < 0.01 && (c.y - yy).abs() < 0.01;
        if chip(ui, r, name, on, accent) {
            c.x = *x;
            c.y = *yy;
            c.enabled = true;
        }
    }
}

fn chip(ui: &mut Ui, r: Rect, text: &str, selected: bool, accent: Color32) -> bool {
    let resp = ui.interact(r, Id::unique(("setup-chip", text)), Sense::click());
    let fill = if selected {
        accent
    } else if resp.hovered() {
        design::CARD_HOVER
    } else {
        design::CARD
    };
    ui.painter().rect(
        r,
        CornerRadius::same(10),
        fill,
        Stroke::new(1.0, design::CARD_BORDER),
        StrokeKind::Inside,
    );
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(13.5),
        if selected {
            Color32::WHITE
        } else {
            design::TEXT
        },
    );
    resp.clicked()
}

fn startup(app: &mut Mirage, ui: &mut Ui, area: Rect, accent: Color32) {
    let half = (area.width() - 20.0) / 2.0;
    let options = [
        (
            true,
            "Yes, start with Windows",
            "Recommended. Your dock and clock are ready as soon as you sign in.",
            glyph::POWER,
        ),
        (
            false,
            "No, I'll open it myself",
            "Start Mirage from its shortcut or mirage.exe when you want it.",
            "\u{E8BB}",
        ),
    ];
    for (i, (value, title, sub, icon)) in options.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(area.left() + i as f32 * (half + 20.0), area.top() + 20.0),
            Vec2::new(half, 220.0),
        );
        let selected = app.cfg.general.start_with_windows == *value;
        if option_card(ui, r, title, selected, accent, "", "") {
            app.cfg.general.start_with_windows = *value;
        }
        let p = ui.painter();
        let c = Pos2::new(r.center().x, r.top() + 64.0);
        p.circle_filled(
            c,
            32.0,
            if selected {
                accent
            } else {
                Color32::from_white_alpha(24)
            },
        );
        p.text(
            c,
            Align2::CENTER_CENTER,
            *icon,
            FontId::new(24.0, theme::icons()),
            Color32::WHITE,
        );
        p.text(
            Pos2::new(r.center().x, r.top() + 126.0),
            Align2::CENTER_CENTER,
            *title,
            FontId::new(17.0, theme::bold()),
            design::TEXT,
        );
        let g = p.layout(
            sub.to_string(),
            FontId::proportional(13.0),
            design::TEXT_DIM,
            half - 60.0,
        );
        let gw = g.size().x;
        p.galley(
            Pos2::new(r.center().x - gw / 2.0, r.top() + 150.0),
            g,
            design::TEXT_DIM,
        );
    }
    ui.painter().text(
        Pos2::new(area.left(), area.bottom() - 6.0),
        Align2::LEFT_BOTTOM,
        "You can change this any time in Settings.",
        FontId::proportional(12.5),
        design::TEXT_DIM,
    );
}

fn done(app: &mut Mirage, ui: &mut Ui, area: Rect) {
    let tips = [
        (
            glyph::APPS,
            format!(
                "Open Launchpad with {}",
                app.cfg.general.launchpad_hotkey.label()
            ),
        ),
        (
            glyph::VOLUME,
            "Click the switches icon in the dock for Control Center".to_string(),
        ),
        (
            glyph::SETTINGS,
            "Right-click the dock or any icon for options".to_string(),
        ),
        (
            glyph::LOCK,
            "Mirage Settings is in Control Center".to_string(),
        ),
    ];
    let half = (area.width() - 16.0) / 2.0;
    for (i, (icon, text)) in tips.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(
                area.left() + (i % 2) as f32 * (half + 16.0),
                area.top() + 20.0 + (i / 2) as f32 * 90.0,
            ),
            Vec2::new(half, 74.0),
        );
        design::card(ui, r, None, false, Color32::WHITE);
        let p = ui.painter();
        let c = Pos2::new(r.left() + 38.0, r.center().y);
        p.circle_filled(c, 20.0, Color32::from_white_alpha(26));
        p.text(
            c,
            Align2::CENTER_CENTER,
            *icon,
            FontId::new(16.0, theme::icons()),
            design::TEXT,
        );
        p.text(
            Pos2::new(r.left() + 72.0, r.center().y),
            Align2::LEFT_CENTER,
            text,
            FontId::proportional(14.0),
            design::TEXT,
        );
    }
}

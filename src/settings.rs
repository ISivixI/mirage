//! The Settings window: every customisation in one place, applied live.

use egui::{Color32, ComboBox, RichText, ScrollArea, Slider, Ui};

use crate::app::{Action, Mirage};
use crate::config::{
    self, Appearance, Config, Corner, DockCfg, Edge, IndicatorStyle, LaunchpadBackground,
    LaunchpadCfg, SortMode, TaskbarMode, ThemeMode,
};
use crate::platform::sys;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    General,
    Dock,
    Clock,
    Launchpad,
    Appearance,
    Icons,
    Apps,
    About,
}

#[derive(Default)]
pub struct SettingsState {
    /// Simple page (default) or the full tabbed settings.
    pub advanced: bool,
    pub tab: Tab,
    app_filter: String,
    /// App whose icon is being changed in the Icons tab.
    pub icon_target: Option<String>,
    icon_filter: String,
    pub icon_status: String,
    pub icon_busy: bool,
    /// Text in the per-app search box, and the query last sent for brand logos.
    logo_query: String,
    pub logo_sent: String,
    /// None = not searched; Some(None) = search failed; Some(Some(list)) = results.
    pub logo_results: Option<Option<Vec<String>>>,
    theme_hits: Vec<(String, String)>,
    query_for: Option<String>,
}

struct TabInfo {
    tab: Tab,
    label: &'static str,
    glyph: &'static str,
    color: Color32,
    subtitle: &'static str,
}

const TABS: &[TabInfo] = &[
    TabInfo {
        tab: Tab::General,
        label: "General",
        glyph: "\u{E713}",
        color: Color32::from_rgb(59, 130, 246),
        subtitle: "Startup, the Windows taskbar and shortcuts",
    },
    TabInfo {
        tab: Tab::Dock,
        label: "Dock",
        glyph: "\u{E7F4}",
        color: Color32::from_rgb(232, 72, 99),
        subtitle: "Position, size, magnification and behaviour",
    },
    TabInfo {
        tab: Tab::Clock,
        label: "Clock",
        glyph: "\u{E823}",
        color: Color32::from_rgb(0, 168, 150),
        subtitle: "A big modern clock on your desktop",
    },
    TabInfo {
        tab: Tab::Launchpad,
        label: "Launchpad",
        glyph: "\u{E71D}",
        color: Color32::from_rgb(103, 80, 214),
        subtitle: "Grid, background and which apps appear",
    },
    TabInfo {
        tab: Tab::Appearance,
        label: "Appearance",
        glyph: "\u{E790}",
        color: Color32::from_rgb(245, 158, 11),
        subtitle: "Light or dark, accent colour and glass",
    },
    TabInfo {
        tab: Tab::Icons,
        label: "Icons",
        glyph: "\u{E91B}",
        color: Color32::from_rgb(236, 72, 153),
        subtitle: "Icon themes, brand logos and custom packs",
    },
    TabInfo {
        tab: Tab::Apps,
        label: "Apps & Folders",
        glyph: "\u{E8B7}",
        color: Color32::from_rgb(16, 185, 129),
        subtitle: "Pinned apps, folders, names and hidden apps",
    },
    TabInfo {
        tab: Tab::About,
        label: "About",
        glyph: "\u{E946}",
        color: Color32::from_rgb(100, 116, 139),
        subtitle: "Version, maintenance and recovery",
    },
];

pub fn show(app: &mut Mirage, ui: &mut Ui) {
    use crate::design;
    let accent = design::accent(app.cfg.appearance.accent);
    if !app.settings.advanced {
        simple(app, ui, accent);
        return;
    }

    // --- Slim icon sidebar ----------------------------------------------------
    egui::Panel::left("settings-nav")
        .resizable(false)
        .exact_size(76.0)
        .frame(egui::Frame::new().fill(design::SIDEBAR))
        .show(ui, |ui| {
            let r = ui.max_rect();
            let mut y = r.top() + 34.0;
            if let Some(logo) = app.logo_texture() {
                let lr = egui::Rect::from_center_size(
                    egui::pos2(r.center().x, y),
                    egui::Vec2::splat(40.0),
                );
                ui.painter().image(
                    logo,
                    lr,
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            y += 62.0;
            for info in TABS {
                let selected = app.settings.tab == info.tab;
                if design::sidebar_button(
                    ui,
                    egui::pos2(r.center().x, y),
                    info.glyph,
                    info.color,
                    selected,
                    info.label,
                ) {
                    app.settings.tab = info.tab;
                }
                y += 54.0;
            }
            // Back to the simple page.
            let back = egui::pos2(r.center().x, r.bottom() - 40.0);
            if design::sidebar_button(
                ui,
                back,
                "\u{E72B}",
                Color32::from_rgb(70, 78, 130),
                false,
                "Back to simple settings",
            ) {
                app.settings.advanced = false;
            }
            ui.allocate_rect(r, egui::Sense::hover());
        });

    // --- Hero band + content ----------------------------------------------------
    egui::CentralPanel::default()
        .frame(egui::Frame::new())
        .show(ui, |ui| {
            let full = ui.max_rect();
            design::background(ui.painter(), full);
            let info = TABS
                .iter()
                .find(|t| t.tab == app.settings.tab)
                .unwrap_or(&TABS[0]);
            let hero = egui::Rect::from_min_size(full.min, egui::vec2(full.width(), 132.0));
            design::hero(ui, hero, info.label, info.subtitle);
            // Green call-to-action, like the reference's header button.
            let cta = match info.tab {
                Tab::Launchpad => Some("Add apps"),
                Tab::General | Tab::About => Some("Run setup"),
                Tab::Icons | Tab::Apps => Some("Open Launchpad"),
                _ => None,
            };
            if let Some(label) = cta {
                let br = egui::Rect::from_min_size(
                    egui::pos2(hero.right() - 186.0, hero.center().y - 20.0),
                    egui::vec2(154.0, 40.0),
                );
                if design::primary_button(ui, br, label, design::GREEN) {
                    match info.tab {
                        Tab::Launchpad => {
                            app.open_launchpad();
                            crate::launchpad::open_add_panel(app);
                        }
                        Tab::General | Tab::About => {
                            app.setup.step = 0;
                            app.cfg.setup_done = false;
                            app.show_settings = false;
                        }
                        _ => app.open_launchpad(),
                    }
                }
            }

            let body = egui::Rect::from_min_max(
                egui::pos2(full.left() + 24.0, hero.bottom() + 20.0),
                egui::pos2(full.right() - 24.0, full.bottom() - 16.0),
            );
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
            design::apply_widget_style(&mut child, accent);
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(&mut child, |ui| {
                    egui::Frame::new()
                        .fill(design::CARD)
                        .stroke(egui::Stroke::new(1.0, design::CARD_BORDER))
                        .corner_radius(16)
                        .inner_margin(22)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            match app.settings.tab {
                                Tab::General => general(app, ui),
                                Tab::Dock => dock(&mut app.cfg.dock, ui),
                                Tab::Clock => clock(app, ui),
                                Tab::Launchpad => launchpad(&mut app.cfg.launchpad, ui),
                                Tab::Appearance => appearance(&mut app.cfg.appearance, ui),
                                Tab::Icons => icons(app, ui),
                                Tab::Apps => apps(app, ui),
                                Tab::About => about(app, ui),
                            }
                        });
                    ui.add_space(12.0);
                });
        });
}

// ---------------------------------------------------------------------------
// Simple settings: one page with just the essentials
// ---------------------------------------------------------------------------

fn simple(app: &mut Mirage, ui: &mut Ui, accent: Color32) {
    use crate::config::Edge;
    use crate::design;
    egui::CentralPanel::default()
        .frame(egui::Frame::new())
        .show(ui, |ui| {
            let full = ui.max_rect();
            design::background(ui.painter(), full);

            let body = egui::Rect::from_min_max(
                egui::pos2(full.left() + 24.0, full.top() + 20.0),
                egui::pos2(full.right() - 24.0, full.bottom() - 16.0),
            );
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
            design::apply_widget_style(&mut child, accent);
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(&mut child, |ui| {
                    // Keep lines short on wide windows.
                    let w = ui.available_width().min(760.0);
                    ui.vertical_centered(|ui| {
                        ui.set_max_width(w);
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            simple_card(ui, "Look", |ui| {
                                segmented(
                                    ui,
                                    "Theme",
                                    &mut app.cfg.appearance.theme,
                                    &[
                                        (ThemeMode::Auto, "Auto"),
                                        (ThemeMode::Light, "Light"),
                                        (ThemeMode::Dark, "Dark"),
                                    ],
                                    accent,
                                );
                                swatches(ui, &mut app.cfg.appearance.accent);
                            });
                            simple_card(ui, "Dock", |ui| {
                                let d = &mut app.cfg.dock;
                                segmented(
                                    ui,
                                    "Position",
                                    &mut d.position,
                                    &[
                                        (Edge::Left, "Left"),
                                        (Edge::Bottom, "Bottom"),
                                        (Edge::Right, "Right"),
                                    ],
                                    accent,
                                );
                                let frac = (d.icon_size - 32.0) / 48.0;
                                if let Some(v) = slider_row(ui, "Size", frac, accent) {
                                    d.icon_size = (32.0 + v * 48.0).round();
                                }
                                toggle_row(
                                    ui,
                                    "Magnification",
                                    "Icons grow under the pointer",
                                    &mut d.magnification,
                                    accent,
                                );
                                toggle_row(
                                    ui,
                                    "Auto-hide",
                                    "Slides away until you point at it",
                                    &mut d.autohide,
                                    accent,
                                );
                                toggle_row(
                                    ui,
                                    "Hide for maximized apps",
                                    "Maximized and fullscreen apps get the whole screen",
                                    &mut d.hide_when_maximized,
                                    accent,
                                );
                            });
                            simple_card(ui, "Icon style", |ui| {
                                preset_grid(app, ui);
                                if app.settings.icon_busy || !app.settings.icon_status.is_empty() {
                                    ui.horizontal(|ui| {
                                        if app.settings.icon_busy {
                                            ui.spinner();
                                        }
                                        ui.label(RichText::new(&app.settings.icon_status).weak());
                                    });
                                }
                            });
                            simple_card(ui, "Desktop clock", |ui| {
                                let c = &mut app.cfg.clock;
                                toggle_row(
                                    ui,
                                    "Show the clock",
                                    "A big modern clock on your wallpaper",
                                    &mut c.enabled,
                                    accent,
                                );
                                if c.enabled {
                                    segmented(
                                        ui,
                                        "Time",
                                        &mut c.time_24h,
                                        &[(false, "12-hour"), (true, "24-hour")],
                                        accent,
                                    );
                                    let mut spot = clock_spot(c.x, c.y);
                                    let before = spot;
                                    segmented(
                                        ui,
                                        "Where",
                                        &mut spot,
                                        &[
                                            (0, "Centre"),
                                            (1, "Upper"),
                                            (2, "Top left"),
                                            (3, "Top right"),
                                        ],
                                        accent,
                                    );
                                    if spot != before {
                                        (c.x, c.y) =
                                            [(0.5, 0.5), (0.5, 0.3), (0.0, 0.12), (1.0, 0.12)]
                                                [spot as usize];
                                    }
                                }
                            });
                            simple_card(ui, "Launchpad", |ui| {
                                toggle_row(
                                    ui,
                                    "Essentials only",
                                    "Hide tools, Office apps and other clutter",
                                    &mut app.cfg.launchpad.essentials_only,
                                    accent,
                                );
                                ui.add_space(4.0);
                                if ui.button("Add apps or games to Launchpad…").clicked() {
                                    app.open_launchpad();
                                    crate::launchpad::open_add_panel(app);
                                }
                            });
                            simple_card(ui, "Startup", |ui| {
                                toggle_row(
                                    ui,
                                    "Start with Windows",
                                    "Open Mirage when you sign in",
                                    &mut app.cfg.general.start_with_windows,
                                    accent,
                                );
                            });
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if ui.button("Run setup again").clicked() {
                                    app.setup.step = 0;
                                    app.cfg.setup_done = false;
                                    app.show_settings = false;
                                }
                                if ui.button("Advanced settings").clicked() {
                                    app.settings.advanced = true;
                                }
                                if ui
                                    .button(
                                        RichText::new("Quit Mirage")
                                            .color(Color32::from_rgb(255, 110, 100)),
                                    )
                                    .clicked()
                                {
                                    app.actions.push(Action::Quit);
                                }
                                if ui
                                    .button(
                                        RichText::new("Uninstall Mirage…")
                                            .color(Color32::from_rgb(255, 110, 100)),
                                    )
                                    .clicked()
                                {
                                    app.actions.push(Action::Uninstall);
                                }
                            });
                            ui.add_space(16.0);
                        });
                    });
                });
        });
}

/// Which preset spot the clock is at (4 = custom).
fn clock_spot(x: f32, y: f32) -> u8 {
    let spots = [(0.5, 0.5), (0.5, 0.3), (0.0, 0.12), (1.0, 0.12)];
    spots
        .iter()
        .position(|(sx, sy)| (sx - x).abs() < 0.01 && (sy - y).abs() < 0.01)
        .map(|i| i as u8)
        .unwrap_or(4)
}

fn simple_card(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(crate::design::CARD)
        .stroke(egui::Stroke::new(1.0, crate::design::CARD_BORDER))
        .corner_radius(16)
        .inner_margin(egui::Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title.to_uppercase())
                    .size(11.5)
                    .strong()
                    .color(crate::design::TEXT_DIM),
            );
            ui.add_space(6.0);
            add(ui);
        });
    ui.add_space(12.0);
}

/// Label on the left, a switch on the right.
fn toggle_row(ui: &mut Ui, title: &str, sub: &str, value: &mut bool, accent: Color32) {
    let (r, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 46.0), egui::Sense::hover());
    let p = ui.painter();
    p.text(
        egui::pos2(r.left(), r.center().y - 8.0),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(14.5),
        crate::design::TEXT,
    );
    p.text(
        egui::pos2(r.left(), r.center().y + 10.0),
        egui::Align2::LEFT_CENTER,
        sub,
        egui::FontId::proportional(12.0),
        crate::design::TEXT_DIM,
    );
    let sw = egui::Rect::from_center_size(
        egui::pos2(r.right() - 24.0, r.center().y),
        egui::vec2(44.0, 24.0),
    );
    crate::design::switch(
        ui,
        sw,
        value,
        accent,
        egui::Id::unique(("simple-switch", title)),
    );
}

/// Label on the left, a segmented pill control on the right.
fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    title: &str,
    value: &mut T,
    options: &[(T, &str)],
    accent: Color32,
) {
    let (r, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::hover());
    ui.painter().text(
        egui::pos2(r.left(), r.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(14.5),
        crate::design::TEXT,
    );
    let font = egui::FontId::proportional(13.0);
    let widths: Vec<f32> = options
        .iter()
        .map(|(_, l)| {
            ui.painter()
                .layout_no_wrap(l.to_string(), font.clone(), Color32::WHITE)
                .size()
                .x
                + 26.0
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0;
    let bar = egui::Rect::from_min_size(
        egui::pos2(r.right() - total, r.center().y - 16.0),
        egui::vec2(total, 32.0),
    );
    ui.painter()
        .rect_filled(bar, 16, Color32::from_white_alpha(14));
    let mut x = bar.left() + 3.0;
    for ((v, label), w) in options.iter().zip(widths) {
        let seg = egui::Rect::from_min_size(egui::pos2(x, bar.top() + 3.0), egui::vec2(w, 26.0));
        let resp = ui.interact(
            seg,
            egui::Id::unique(("seg", title, label)),
            egui::Sense::click(),
        );
        let on = *value == *v;
        if on {
            ui.painter().rect_filled(seg, 13, accent);
        } else if resp.hovered() {
            ui.painter()
                .rect_filled(seg, 13, Color32::from_white_alpha(18));
        }
        ui.painter().text(
            seg.center(),
            egui::Align2::CENTER_CENTER,
            *label,
            font.clone(),
            if on {
                Color32::WHITE
            } else {
                crate::design::TEXT
            },
        );
        if resp.clicked() {
            *value = *v;
        }
        x += w;
    }
}

fn slider_row(ui: &mut Ui, title: &str, value: f32, accent: Color32) -> Option<f32> {
    let (r, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::hover());
    ui.painter().text(
        egui::pos2(r.left(), r.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(14.5),
        crate::design::TEXT,
    );
    let track = egui::Rect::from_min_size(
        egui::pos2(r.right() - 240.0, r.center().y - 5.0),
        egui::vec2(232.0, 10.0),
    );
    crate::design::slider(
        ui,
        track,
        value,
        accent,
        egui::Id::unique(("simple-slider", title)),
    )
}

fn swatches(ui: &mut Ui, accent: &mut [u8; 3]) {
    const COLORS: [[u8; 3]; 9] = [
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
    let (r, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::hover());
    ui.painter().text(
        egui::pos2(r.left(), r.center().y),
        egui::Align2::LEFT_CENTER,
        "Accent colour",
        egui::FontId::proportional(14.5),
        crate::design::TEXT,
    );
    for (i, c) in COLORS.iter().enumerate() {
        let center = egui::pos2(
            r.right() - 14.0 - (COLORS.len() - 1 - i) as f32 * 32.0,
            r.center().y,
        );
        let hit = egui::Rect::from_center_size(center, egui::Vec2::splat(28.0));
        let resp = ui.interact(
            hit,
            egui::Id::unique(("swatch-simple", i)),
            egui::Sense::click(),
        );
        if *accent == *c {
            ui.painter()
                .circle_stroke(center, 13.0, egui::Stroke::new(2.0, Color32::WHITE));
        }
        ui.painter().circle_filled(
            center,
            if resp.hovered() { 10.5 } else { 9.5 },
            Color32::from_rgb(c[0], c[1], c[2]),
        );
        if resp.clicked() {
            *accent = *c;
        }
    }
}

/// Uppercase section title with a short accent rule, as in the reference's tab strip.
fn section(ui: &mut Ui, title: &str) {
    ui.add_space(16.0);
    let accent = ui.visuals().selection.bg_fill;
    let resp = ui.label(
        RichText::new(title.to_uppercase())
            .size(11.5)
            .strong()
            .color(crate::design::TEXT_DIM),
    );
    let r = resp.rect;
    ui.painter().rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(r.left(), r.bottom() + 3.0),
            egui::vec2(r.width().min(28.0), 2.0),
        ),
        1,
        accent,
    );
    ui.add_space(9.0);
}

fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.add_sized([190.0, 22.0], egui::Label::new(label));
        add(ui);
    });
}

/// The hero band shows each page's title, so pages don't repeat it.
fn heading(_ui: &mut Ui, _title: &str) {}

fn general(app: &mut Mirage, ui: &mut Ui) {
    heading(ui, "General");
    let g = &mut app.cfg.general;

    section(ui, "Windows taskbar");
    ui.radio_value(
        &mut g.taskbar_mode,
        TaskbarMode::Hide,
        "Hide it completely (dock replaces it)",
    );
    ui.radio_value(
        &mut g.taskbar_mode,
        TaskbarMode::AutoHide,
        "Auto-hide it (slides up from the bottom)",
    );
    ui.radio_value(&mut g.taskbar_mode, TaskbarMode::Keep, "Leave it alone");
    ui.label(
        RichText::new("Tray icons live in the Windows taskbar. With it hidden, use the ^ button in the menu bar to peek at it.")
            .weak()
            .small(),
    );

    section(ui, "Behaviour");
    ui.checkbox(&mut g.start_with_windows, "Start Mirage when I sign in");
    ui.checkbox(
        &mut g.reserve_space,
        "Keep maximized windows clear of the dock and menu bar",
    );
    ui.checkbox(
        &mut g.hide_in_fullscreen,
        "Hide dock and menu bar while a fullscreen app or game is focused",
    );

    section(ui, "Launchpad shortcut");
    let hk = &mut g.launchpad_hotkey;
    ui.checkbox(&mut hk.enabled, "Global shortcut opens Launchpad");
    ui.add_enabled_ui(hk.enabled, |ui| {
        ui.horizontal(|ui| {
            ui.toggle_value(&mut hk.ctrl, "Ctrl");
            ui.toggle_value(&mut hk.alt, "Alt");
            ui.toggle_value(&mut hk.shift, "Shift");
            ui.toggle_value(&mut hk.win, "Win");
            ComboBox::from_id_salt("hk-key")
                .selected_text(hk.key.clone())
                .width(90.0)
                .show_ui(ui, |ui| {
                    let mut keys: Vec<String> = vec!["Space".into(), "Tab".into(), "`".into()];
                    keys.extend((1..=12).map(|f| format!("F{f}")));
                    keys.extend(('A'..='Z').map(|c| c.to_string()));
                    keys.extend(('0'..='9').map(|c| c.to_string()));
                    for k in keys {
                        ui.selectable_value(&mut hk.key, k.clone(), k);
                    }
                });
        });
        ui.label(
            RichText::new(format!("Current: {}", hk.label()))
                .weak()
                .small(),
        );
    });

    section(ui, "Hot corner");
    row(ui, "Move the pointer into", |ui| {
        ComboBox::from_id_salt("corner")
            .selected_text(corner_label(g.hot_corner))
            .show_ui(ui, |ui| {
                for c in [
                    Corner::None,
                    Corner::TopLeft,
                    Corner::TopRight,
                    Corner::BottomLeft,
                    Corner::BottomRight,
                ] {
                    ui.selectable_value(&mut g.hot_corner, c, corner_label(c));
                }
            });
        ui.label("to open Launchpad");
    });
}

fn corner_label(c: Corner) -> &'static str {
    match c {
        Corner::None => "No corner",
        Corner::TopLeft => "Top-left corner",
        Corner::TopRight => "Top-right corner",
        Corner::BottomLeft => "Bottom-left corner",
        Corner::BottomRight => "Bottom-right corner",
    }
}

fn dock(d: &mut DockCfg, ui: &mut Ui) {
    heading(ui, "Dock");

    section(ui, "Size & position");
    row(ui, "Position on screen", |ui| {
        ui.selectable_value(&mut d.position, Edge::Left, "Left");
        ui.selectable_value(&mut d.position, Edge::Bottom, "Bottom");
        ui.selectable_value(&mut d.position, Edge::Right, "Right");
    });
    row(ui, "Icon size", |ui| {
        ui.add(Slider::new(&mut d.icon_size, 28.0..=96.0).suffix(" pt"));
    });
    row(ui, "Distance from edge", |ui| {
        ui.add(Slider::new(&mut d.margin, 0.0..=30.0).suffix(" pt"));
    });
    row(ui, "Inner padding", |ui| {
        ui.add(Slider::new(&mut d.padding, 2.0..=20.0).suffix(" pt"));
    });
    row(ui, "Icon spacing", |ui| {
        ui.add(Slider::new(&mut d.spacing, 0.0..=20.0).suffix(" pt"));
    });
    ui.checkbox(
        &mut d.full_width,
        "Stretch the dock across the whole screen",
    );

    section(ui, "Magnification");
    ui.checkbox(&mut d.magnification, "Magnify icons under the pointer");
    ui.add_enabled_ui(d.magnification, |ui| {
        row(ui, "Magnified size", |ui| {
            ui.add(
                Slider::new(&mut d.magnification_scale, 1.1..=2.5)
                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
            );
        });
        row(ui, "Wave width", |ui| {
            ui.add(Slider::new(&mut d.magnification_range, 1.0..=5.0).suffix(" icons"));
        });
    });

    section(ui, "Behaviour");
    ui.checkbox(&mut d.autohide, "Automatically hide and show the dock");
    ui.checkbox(
        &mut d.hide_when_maximized,
        "Hide the dock while a maximized window is in use (the app gets the whole screen)",
    );
    ui.add_enabled_ui(d.autohide, |ui| {
        row(ui, "Hide delay", |ui| {
            ui.add(Slider::new(&mut d.autohide_delay_ms, 0..=2000).suffix(" ms"));
        });
    });
    ui.checkbox(
        &mut d.minimize_on_click,
        "Clicking the focused app's icon minimizes it",
    );
    ui.checkbox(&mut d.bounce_on_launch, "Bounce icons while apps open");
    ui.checkbox(&mut d.show_labels, "Show app names on hover");
    ui.checkbox(&mut d.icon_shadow, "Soft shadow under icons");

    section(ui, "Contents");
    ui.checkbox(&mut d.show_launchpad, "Show Launchpad");
    ui.checkbox(
        &mut d.show_control_center,
        "Show Control Center (Wi-Fi, sound, power)",
    );
    ui.checkbox(
        &mut d.show_running_apps,
        "Show running apps that aren't kept in the dock",
    );
    ui.checkbox(&mut d.show_trash, "Show Recycle Bin");
    row(ui, "Running indicator", |ui| {
        ui.selectable_value(&mut d.indicator, IndicatorStyle::Dot, "Dot");
        ui.selectable_value(&mut d.indicator, IndicatorStyle::Bar, "Bar");
        ui.selectable_value(&mut d.indicator, IndicatorStyle::None, "None");
    });
    ui.add_space(6.0);
    ui.label(
        RichText::new("Tip: drag icons to reorder, drag one up and away to remove it, drop any file or shortcut onto the dock to keep it there, and middle-click to open a new window.")
            .weak()
            .small(),
    );
}

fn clock(app: &mut Mirage, ui: &mut Ui) {
    use crate::config::{ClockCfg, ClockLine, DateStyle};
    let accent = crate::design::accent(app.cfg.appearance.accent);
    let c = &mut app.cfg.clock;
    ui.checkbox(&mut c.enabled, "Show the clock on my desktop");
    ui.label(
        RichText::new("It sits on your wallpaper, under every window, like the Modern Clock widget for GNOME/KDE.")
            .weak(),
    );
    ui.add_space(10.0);
    clock_preview(ui, c, accent, 190.0);

    ui.add_enabled_ui(c.enabled, |ui| {
        section(ui, "Position");
        ui.horizontal_wrapped(|ui| {
            for (label, x, y) in [
                ("Centre", 0.5, 0.5),
                ("Upper centre", 0.5, 0.3),
                ("Top left", 0.0, 0.12),
                ("Top right", 1.0, 0.12),
                ("Bottom left", 0.0, 0.8),
                ("Bottom right", 1.0, 0.8),
            ] {
                let on = (c.x - x).abs() < 0.01 && (c.y - y).abs() < 0.01;
                if ui.selectable_label(on, label).clicked() {
                    c.x = x;
                    c.y = y;
                }
            }
        });
        row(ui, "Across", |ui| {
            ui.add(Slider::new(&mut c.x, 0.0..=1.0).show_value(false));
        });
        row(ui, "Down", |ui| {
            ui.add(Slider::new(&mut c.y, 0.0..=1.0).show_value(false));
        });

        section(ui, "Formats");
        row(ui, "Weekday", |ui| {
            ui.selectable_value(&mut c.weekday_long, true, "SATURDAY");
            ui.selectable_value(&mut c.weekday_long, false, "SAT");
        });
        row(ui, "Date", |ui| {
            ui.selectable_value(&mut c.date_style, DateStyle::Text, "10 OCT 2026");
            ui.selectable_value(&mut c.date_style, DateStyle::Long, "10 OCTOBER 2026");
            ui.selectable_value(&mut c.date_style, DateStyle::Numeric, "10.10.2026");
            ui.selectable_value(&mut c.date_style, DateStyle::NumericUs, "10/10/2026");
        });
        row(ui, "Time", |ui| {
            ui.selectable_value(&mut c.time_24h, false, "10:00 AM");
            ui.selectable_value(&mut c.time_24h, true, "10:00");
        });

        section(ui, "Colour");
        ui.checkbox(&mut c.use_accent, "Use my accent colour for every line");
        ui.checkbox(
            &mut c.shadow,
            "Soft shadow (easier to read on light wallpapers)",
        );

        let line_ui = |ui: &mut Ui, name: &str, l: &mut ClockLine, use_accent: bool| {
            section(ui, name);
            ui.checkbox(&mut l.enabled, format!("Show the {}", name.to_lowercase()));
            ui.add_enabled_ui(l.enabled, |ui| {
                row(ui, "Font", |ui| {
                    // Each name is shown in its own font.
                    let current = crate::theme::CLOCK_FONTS
                        .iter()
                        .find(|f| f.font == l.font)
                        .map(|f| f.label)
                        .unwrap_or("Poppins");
                    ComboBox::from_id_salt(("clock-font", name))
                        .selected_text(
                            RichText::new(current)
                                .family(crate::theme::clock_family(l.font))
                                .size(15.0),
                        )
                        .width(220.0)
                        .height(420.0)
                        .show_ui(ui, |ui| {
                            for f in crate::theme::CLOCK_FONTS {
                                let text = RichText::new(f.label)
                                    .family(crate::theme::clock_family(f.font))
                                    .size(17.0);
                                ui.selectable_value(&mut l.font, f.font, text);
                            }
                        });
                });
                row(ui, "Size", |ui| {
                    ui.add(Slider::new(&mut l.size, 0.0..=1.0).show_value(false));
                });
                row(ui, "Letter spacing", |ui| {
                    ui.add(Slider::new(&mut l.spacing, 0.0..=1.0).show_value(false));
                });
                if !use_accent {
                    row(ui, "Colour", |ui| {
                        let mut col = Color32::from_rgba_unmultiplied(
                            l.color[0], l.color[1], l.color[2], l.color[3],
                        );
                        if egui::color_picker::color_edit_button_srgba(
                            ui,
                            &mut col,
                            egui::color_picker::Alpha::OnlyBlend,
                        )
                        .changed()
                        {
                            l.color = col.to_srgba_unmultiplied();
                        }
                    });
                }
                row(ui, "Before / after", |ui| {
                    ui.add(egui::TextEdit::singleline(&mut l.prefix).desired_width(60.0));
                    ui.add(egui::TextEdit::singleline(&mut l.suffix).desired_width(60.0));
                });
            });
        };
        let ua = c.use_accent;
        line_ui(ui, "Weekday", &mut c.weekday, ua);
        line_ui(ui, "Date", &mut c.date, ua);
        line_ui(ui, "Time", &mut c.time, ua);

        ui.add_space(12.0);
        if ui.button("Reset clock to the original look").clicked() {
            let enabled = c.enabled;
            *c = ClockCfg {
                enabled,
                ..Default::default()
            };
        }
    });
}

/// The clock drawn over a small wallpaper-like gradient, as it will look on the desktop.
pub fn clock_preview(ui: &mut Ui, c: &crate::config::ClockCfg, accent: Color32, height: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, height), egui::Sense::hover());
    let painter = ui.painter().with_clip_rect(rect);
    crate::design::gradient(
        &painter,
        rect,
        Color32::from_rgb(92, 78, 176),
        Color32::from_rgb(52, 40, 110),
    );
    crate::design::glow(
        &painter,
        rect.center() + egui::vec2(rect.width() * 0.25, 0.0),
        rect.height(),
        Color32::from_rgb(200, 120, 220),
    );
    ui.painter().rect_stroke(
        rect,
        12,
        egui::Stroke::new(1.0, crate::design::CARD_BORDER),
        egui::StrokeKind::Inside,
    );
    // Scale as if this card were a screen of the same height.
    let ppp = ui.ctx().pixels_per_point();
    let screen_px = rect.height() * ppp * 2.2;
    let _ = crate::clock::paint(
        &painter,
        rect,
        c,
        accent,
        screen_px,
        ppp,
        c.x,
        &chrono::Local::now(),
    );
}

fn launchpad(l: &mut LaunchpadCfg, ui: &mut Ui) {
    heading(ui, "Launchpad");
    section(ui, "Grid");
    ui.checkbox(&mut l.cards, "Show each app on a card");
    row(ui, "Columns", |ui| {
        ui.add(Slider::new(&mut l.columns, 3..=12));
    });
    row(ui, "Rows", |ui| {
        ui.add(Slider::new(&mut l.rows, 2..=8));
    });
    row(ui, "Icon size", |ui| {
        ui.add(Slider::new(&mut l.icon_size, 40.0..=128.0).suffix(" pt"));
    });
    ui.checkbox(&mut l.show_labels, "Show app names");
    ui.add_enabled_ui(l.show_labels, |ui| {
        row(ui, "Label size", |ui| {
            ui.add(Slider::new(&mut l.label_size, 10.0..=18.0).suffix(" pt"));
        });
    });

    section(ui, "Order");
    row(ui, "Sort apps", |ui| {
        ui.selectable_value(&mut l.sort, SortMode::Alphabetical, "A–Z");
        ui.selectable_value(&mut l.sort, SortMode::MostUsed, "Most used");
        ui.selectable_value(&mut l.sort, SortMode::Custom, "My order");
    });
    ui.label(RichText::new("Drag an app onto another app's position to arrange it (switches to My order). Drop it onto the middle of another app to make a folder.").weak().small());

    section(ui, "Background");
    row(ui, "Behind the apps", |ui| {
        ui.selectable_value(
            &mut l.background,
            LaunchpadBackground::BlurredDesktop,
            "Frosted desktop",
        );
        ui.selectable_value(
            &mut l.background,
            LaunchpadBackground::TintedDesktop,
            "Tinted desktop",
        );
        ui.selectable_value(
            &mut l.background,
            LaunchpadBackground::Wallpaper,
            "Blurred wallpaper",
        );
    });
    row(ui, "Dim background", |ui| {
        ui.add(
            Slider::new(&mut l.background_dim, 0.0..=0.9)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
        );
    });

    section(ui, "Behaviour");
    ui.checkbox(
        &mut l.close_after_launch,
        "Close Launchpad after opening an app",
    );
    ui.checkbox(
        &mut l.essentials_only,
        "Essentials only: everyday apps like Steam, Discord and browsers, plus anything you add with +",
    );
    ui.add_enabled(
        !l.essentials_only,
        egui::Checkbox::new(
            &mut l.hide_clutter,
            "Hide system tools, docs and developer prompts",
        ),
    );
    ui.checkbox(&mut l.hide_uninstallers, "Hide uninstallers");
    ui.checkbox(&mut l.animate, "Animate opening");
}

pub struct Preset {
    pub name: &'static str,
    pub apply: fn(&mut Appearance),
}

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "Glass (follow Windows)",
        apply: |a| {
            a.theme = ThemeMode::Auto;
            a.tint = None;
            a.dock_opacity = 0.62;
            a.menubar_opacity = 0.55;
            a.corner_radius = 20.0;
            a.border = true;
        },
    },
    Preset {
        name: "Frosted light",
        apply: |a| {
            a.theme = ThemeMode::Light;
            a.tint = None;
            a.dock_opacity = 0.5;
            a.menubar_opacity = 0.45;
            a.corner_radius = 22.0;
            a.border = true;
        },
    },
    Preset {
        name: "Midnight",
        apply: |a| {
            a.theme = ThemeMode::Dark;
            a.tint = Some([14, 14, 20]);
            a.dock_opacity = 0.82;
            a.menubar_opacity = 0.75;
            a.corner_radius = 18.0;
            a.border = true;
        },
    },
    Preset {
        name: "Solid graphite",
        apply: |a| {
            a.theme = ThemeMode::Dark;
            a.tint = Some([44, 44, 48]);
            a.dock_opacity = 1.0;
            a.menubar_opacity = 1.0;
            a.corner_radius = 14.0;
            a.border = false;
        },
    },
    Preset {
        name: "Rose",
        apply: |a| {
            a.theme = ThemeMode::Light;
            a.tint = Some([255, 214, 226]);
            a.dock_opacity = 0.6;
            a.menubar_opacity = 0.5;
            a.corner_radius = 24.0;
            a.border = true;
            a.accent = [255, 55, 120];
        },
    },
    Preset {
        name: "Ocean",
        apply: |a| {
            a.theme = ThemeMode::Dark;
            a.tint = Some([10, 40, 70]);
            a.dock_opacity = 0.65;
            a.menubar_opacity = 0.55;
            a.corner_radius = 20.0;
            a.border = true;
            a.accent = [100, 210, 255];
        },
    },
];

fn appearance(a: &mut Appearance, ui: &mut Ui) {
    heading(ui, "Appearance");
    section(ui, "Presets");
    ui.horizontal_wrapped(|ui| {
        for p in PRESETS {
            if ui.button(p.name).clicked() {
                (p.apply)(a);
            }
        }
    });

    section(ui, "Theme");
    row(ui, "Mode", |ui| {
        ui.selectable_value(&mut a.theme, ThemeMode::Auto, "Match Windows");
        ui.selectable_value(&mut a.theme, ThemeMode::Light, "Light");
        ui.selectable_value(&mut a.theme, ThemeMode::Dark, "Dark");
    });
    row(ui, "Accent colour", |ui| {
        ui.color_edit_button_srgb(&mut a.accent);
    });
    row(ui, "Glass tint", |ui| {
        let mut custom = a.tint.is_some();
        if ui.checkbox(&mut custom, "Custom").changed() {
            a.tint = if custom { Some([60, 60, 70]) } else { None };
        }
        if let Some(t) = a.tint.as_mut() {
            ui.color_edit_button_srgb(t);
        }
    });

    section(ui, "Glass");
    row(ui, "Dock opacity", |ui| {
        ui.add(
            Slider::new(&mut a.dock_opacity, 0.1..=1.0)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
        );
    });
    row(ui, "Corner roundness", |ui| {
        ui.add(Slider::new(&mut a.corner_radius, 0.0..=40.0).suffix(" pt"));
    });
    ui.checkbox(&mut a.border, "Hairline border around the dock");

    section(ui, "Scale");
    row(ui, "Interface scale", |ui| {
        ui.add(
            Slider::new(&mut a.ui_scale, 0.75..=1.5)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
        );
    });
}

fn apps(app: &mut Mirage, ui: &mut Ui) {
    heading(ui, "Apps & Folders");

    section(ui, "Kept in the dock");
    let mut remove: Option<usize> = None;
    let mut swap: Option<(usize, usize)> = None;
    let n = app.cfg.pinned.len();
    for i in 0..n {
        let (id, name) = (app.cfg.pinned[i].id.clone(), app.cfg.pinned[i].name.clone());
        let name = app.name_for(&id, &name);
        ui.horizontal(|ui| {
            ui.add_sized([260.0, 20.0], egui::Label::new(name).truncate());
            if ui.add_enabled(i > 0, egui::Button::new("↑")).clicked() {
                swap = Some((i, i - 1));
            }
            if ui.add_enabled(i + 1 < n, egui::Button::new("↓")).clicked() {
                swap = Some((i, i + 1));
            }
            if ui.button("Change icon…").clicked() {
                app.actions.push(Action::PickIcon(id.clone()));
            }
            if app.cfg.custom_icons.contains_key(&id) && ui.button("Reset icon").clicked() {
                app.cfg.custom_icons.remove(&id);
            }
            if ui.button("Remove").clicked() {
                remove = Some(i);
            }
        });
    }
    if let Some((a, b)) = swap {
        app.cfg.pinned.swap(a, b);
    }
    if let Some(i) = remove {
        app.cfg.pinned.remove(i);
    }
    if ui.button("Add a program or file…").clicked() {
        if let Some(path) = crate::platform::shell::pick_file(
            None,
            "Add to dock",
            ("Programs and shortcuts", "*.exe;*.lnk;*.url;*.bat;*.cmd"),
        ) {
            let name = std::path::Path::new(&path)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            app.actions.push(Action::Pin {
                id: config::path_id(&path),
                name,
            });
        }
    }

    section(ui, "Hidden from Launchpad");
    if app.cfg.hidden_apps.is_empty() {
        ui.label(
            RichText::new("Nothing hidden. Right-click an app in Launchpad to hide it.").weak(),
        );
    }
    let mut unhide: Option<usize> = None;
    for (i, id) in app.cfg.hidden_apps.clone().iter().enumerate() {
        let name = app.name_for(id, id.trim_start_matches("app:"));
        ui.horizontal(|ui| {
            ui.add_sized([260.0, 20.0], egui::Label::new(name).truncate());
            if ui.button("Show again").clicked() {
                unhide = Some(i);
            }
        });
    }
    if let Some(i) = unhide {
        app.cfg.hidden_apps.remove(i);
    }

    section(ui, "Folders");
    if app.cfg.folders.is_empty() {
        ui.label(
            RichText::new("No folders yet. In Launchpad, drop one app onto another to make one.")
                .weak(),
        );
    }
    let mut delete: Option<usize> = None;
    for (i, f) in app.cfg.folders.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut f.name).desired_width(200.0));
            ui.label(RichText::new(format!("{} apps", f.apps.len())).weak());
            if ui.button("Delete").clicked() {
                delete = Some(i);
            }
        });
    }
    if let Some(i) = delete {
        app.cfg.folders.remove(i);
    }

    section(ui, "Renamed apps");
    if app.cfg.renames.is_empty() {
        ui.label(RichText::new("Right-click an app in Launchpad and choose Rename.").weak());
    }
    let mut restore: Option<String> = None;
    for (id, name) in app.cfg.renames.iter() {
        ui.horizontal(|ui| {
            ui.add_sized([260.0, 20.0], egui::Label::new(name).truncate());
            if ui.button("Restore name").clicked() {
                restore = Some(id.clone());
            }
        });
    }
    if let Some(id) = restore {
        app.cfg.renames.remove(&id);
    }

    section(ui, "Search all apps");
    ui.text_edit_singleline(&mut app.settings.app_filter);
    let q = app.settings.app_filter.to_lowercase();
    if !q.is_empty() {
        let matches: Vec<(String, String)> = app
            .catalog
            .iter()
            .filter(|a| a.name.to_lowercase().contains(&q))
            .take(30)
            .map(|a| (config::app_id(&a.parsing), a.name.clone()))
            .collect();
        for (id, name) in matches {
            ui.horizontal(|ui| {
                ui.add_sized([260.0, 20.0], egui::Label::new(&name).truncate());
                if app.cfg.is_pinned(&id) {
                    ui.label(RichText::new("In dock").weak());
                } else if ui.button("Keep in Dock").clicked() {
                    app.actions.push(Action::Pin {
                        id: id.clone(),
                        name: name.clone(),
                    });
                }
            });
        }
    }
}

fn about(app: &mut Mirage, ui: &mut Ui) {
    heading(ui, "About Mirage");
    ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
    ui.label("A macOS-style dock, menu bar and Launchpad for Windows 11, written in Rust.");
    ui.add_space(10.0);
    ui.label(format!(
        "Settings file: {}",
        config::config_dir().join("config.json").display()
    ));
    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button("Run setup again").clicked() {
            app.setup.step = 0;
            app.cfg.setup_done = false;
            app.show_settings = false;
        }
        if ui.button("Open settings folder").clicked() {
            let _ = std::fs::create_dir_all(config::config_dir());
            sys::shell_open(&config::config_dir().to_string_lossy(), None);
        }
        if ui
            .button("Clear icon cache")
            .on_hover_text("Re-extracts every app icon next time Mirage starts")
            .clicked()
        {
            let _ = std::fs::remove_dir_all(crate::services::icon_cache_dir());
        }
        if ui.button("Restore all defaults").clicked() {
            let keep_pins = app.cfg.pinned.clone();
            let original = app.cfg.original_taskbar_autohide;
            app.cfg = Config {
                pinned: keep_pins,
                first_run_done: true,
                setup_done: true,
                setup_version: env!("CARGO_PKG_VERSION").to_string(),
                original_taskbar_autohide: original,
                ..Default::default()
            };
        }
        if ui
            .button("Restart Explorer")
            .on_hover_text("Fixes a stuck taskbar or tray")
            .clicked()
        {
            sys::shell_open(
                "cmd.exe",
                Some("/c taskkill /f /im explorer.exe & start explorer.exe"),
            );
        }
        if ui
            .button(RichText::new("Quit Mirage").color(Color32::from_rgb(255, 90, 80)))
            .clicked()
        {
            app.actions.push(Action::Quit);
        }
        if ui
            .button(RichText::new("Uninstall Mirage…").color(Color32::from_rgb(255, 90, 80)))
            .clicked()
        {
            app.actions.push(Action::Uninstall);
        }
    });
    ui.add_space(14.0);
    ui.label(RichText::new("If Mirage is ever force-closed and your taskbar stays hidden, run:  mirage.exe --restore-taskbar").weak());
}

// ---------------------------------------------------------------------------
// Icons
// ---------------------------------------------------------------------------

fn icon_button(
    ui: &mut Ui,
    tex: Option<egui::TextureId>,
    size: f32,
    selected: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    if selected || resp.hovered() {
        let col = if selected {
            ui.visuals().selection.bg_fill
        } else {
            ui.visuals().widgets.hovered.bg_fill
        };
        ui.painter()
            .rect_filled(rect.expand(3.0), egui::CornerRadius::same(10), col);
    }
    match tex {
        Some(t) => {
            ui.painter().image(
                t,
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => {
            ui.painter().rect_filled(
                rect.shrink(size * 0.1),
                egui::CornerRadius::same((size * 0.22) as u8),
                ui.visuals().faint_bg_color,
            );
        }
    }
    resp
}

/// Three sample icons for a preset card.
/// Preview icons for a style. Themes show generic system icons (files, settings,
/// calendar, calculator), where icon themes differ the most, so each style looks distinct.
pub fn preset_previews(app: &mut Mirage, preset: &str) -> Vec<Option<egui::TextureId>> {
    const GENERIC: [&str; 4] = [
        "system-file-manager",
        "preferences-system",
        "org.gnome.Calendar",
        "accessories-calculator",
    ];
    const LOGOS: [&str; 4] = [
        "logos:discord-icon",
        "logos:chrome",
        "logos:spotify-icon",
        "logos:steam-icon",
    ];
    match preset {
        "logos" => LOGOS.iter().map(|l| app.logo_icon(l)).collect(),
        "original" => {
            let ids: Vec<String> = app
                .cfg
                .pinned
                .iter()
                .filter(|p| !p.id.starts_with("url:"))
                .take(4)
                .map(|p| p.id.clone())
                .collect();
            ids.iter().map(|id| app.original_icon(id)).collect()
        }
        _ => GENERIC
            .iter()
            .map(|name| {
                crate::themes::resolve(preset, name).and_then(|real| app.theme_icon(preset, &real))
            })
            .collect(),
    }
}

/// Icon-style cards in a responsive grid (used by the simple page and the Icons tab).
fn preset_grid(app: &mut Mirage, ui: &mut Ui) {
    let mut presets: Vec<(String, String, String)> = vec![(
        "original".into(),
        "Original".into(),
        "Each app's own icon".into(),
    )];
    presets.extend(
        crate::themes::THEMES
            .iter()
            .map(|t| (t.id.to_string(), t.name.to_string(), t.blurb.to_string())),
    );
    presets.push((
        "logos".into(),
        "Brand logos".into(),
        "Official full-colour logos (Iconify)".into(),
    ));
    let current = app
        .cfg
        .icon_preset
        .clone()
        .unwrap_or_else(|| "original".into());
    // Responsive grid: as many columns as fit, so nothing runs off the window.
    let gap = 12.0;
    let avail = ui.available_width();
    let cols = (((avail + gap) / (220.0 + gap)).floor() as usize).max(1);
    let card_w = (avail - gap * (cols as f32 - 1.0)) / cols as f32;
    let card_h = 132.0;
    let accent = ui.visuals().selection.bg_fill;
    for chunk in presets.chunks(cols) {
        let (row_rect, _) = ui.allocate_exact_size(egui::vec2(avail, card_h), egui::Sense::hover());
        for (k, (id, name, blurb)) in chunk.iter().enumerate() {
            let r = egui::Rect::from_min_size(
                egui::pos2(row_rect.left() + k as f32 * (card_w + gap), row_rect.top()),
                egui::vec2(card_w, card_h),
            );
            let selected = *id == current;
            let resp = crate::design::card(
                ui,
                r,
                Some(egui::Id::unique(("preset", id.as_str()))),
                selected,
                accent,
            );
            let previews = preset_previews(app, id);
            let p = ui.painter();
            let icon = ((card_w - 32.0 - 3.0 * 8.0) / 4.0).min(44.0);
            for (i, tex) in previews.iter().enumerate() {
                let ir = egui::Rect::from_min_size(
                    r.min + egui::vec2(16.0 + i as f32 * (icon + 8.0), 16.0),
                    egui::Vec2::splat(icon),
                );
                match tex {
                    Some(t) => {
                        p.image(
                            *t,
                            ir,
                            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    None => {
                        p.rect_filled(ir.shrink(2.0), 10, Color32::from_white_alpha(14));
                    }
                }
            }
            if previews.is_empty() {
                p.text(
                    r.min + egui::vec2(18.0, 16.0 + icon / 2.0),
                    egui::Align2::LEFT_CENTER,
                    "Aa",
                    egui::FontId::proportional(30.0),
                    crate::design::TEXT_DIM,
                );
            }
            p.text(
                egui::pos2(r.left() + 16.0, r.top() + 84.0),
                egui::Align2::LEFT_CENTER,
                name,
                egui::FontId::new(15.0, crate::theme::bold()),
                crate::design::TEXT,
            );
            let mut job = egui::text::LayoutJob::simple(
                blurb.clone(),
                egui::FontId::proportional(12.0),
                crate::design::TEXT_DIM,
                card_w - 32.0,
            );
            job.wrap.max_rows = 2;
            job.wrap.overflow_character = Some('…');
            let g = p.layout_job(job);
            p.galley(
                egui::pos2(r.left() + 16.0, r.top() + 96.0),
                g,
                crate::design::TEXT_DIM,
            );
            if selected {
                let c = egui::pos2(r.right() - 18.0, r.top() + 18.0);
                p.circle_filled(c, 10.0, accent);
                p.text(
                    c,
                    egui::Align2::CENTER_CENTER,
                    "\u{E73E}",
                    egui::FontId::new(10.0, crate::theme::icons()),
                    Color32::WHITE,
                );
            }
            if resp.map(|r| r.clicked()).unwrap_or(false) && !app.settings.icon_busy {
                start_preset(app, id);
            }
        }
        ui.add_space(gap);
    }
}

pub fn start_preset(app: &mut Mirage, preset: &str) {
    let apps = app.icon_targets();
    app.settings.icon_busy = true;
    app.settings.icon_status = "Starting…".into();
    app.services
        .icon_job(crate::services::IconJob2::ApplyPreset {
            preset: preset.to_string(),
            apps,
            fill_gaps: app.cfg.icon_fill_gaps,
            tile: app.cfg.logo_tile,
        });
}

fn icons(app: &mut Mirage, ui: &mut Ui) {
    use crate::online::Tile;
    use crate::services::{IconChoice, IconJob2};
    use crate::themes::THEMES;
    heading(ui, "Icons");

    // --- Style presets ------------------------------------------------------------
    section(ui, "Icon style");
    ui.label(
        RichText::new("Pick a look for all your apps. Icons come from popular open-source icon themes and are downloaded the first time (internet needed).")
            .weak(),
    );
    ui.add_space(6.0);
    preset_grid(app, ui);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if app.settings.icon_busy {
            ui.spinner();
        }
        ui.label(&app.settings.icon_status);
    });
    if let Some(p) = app.cfg.icon_preset.clone() {
        if ui
            .add_enabled(
                !app.settings.icon_busy,
                egui::Button::new("Re-apply (picks up newly added apps)"),
            )
            .clicked()
        {
            start_preset(app, &p);
        }
    }
    ui.checkbox(
        &mut app.cfg.icon_fill_gaps,
        "When a style has no icon for an app, use the app's brand logo instead",
    );
    row(ui, "Behind brand logos", |ui| {
        ui.selectable_value(&mut app.cfg.logo_tile, Tile::Light, "Light tile");
        ui.selectable_value(&mut app.cfg.logo_tile, Tile::Dark, "Dark tile");
        ui.selectable_value(&mut app.cfg.logo_tile, Tile::None, "Nothing");
    });

    // --- Icon packs ------------------------------------------------------------
    section(ui, "Import an icon pack");
    ui.label(
        RichText::new("Downloaded a pack (from IconScout, gnome-look.org, anywhere)? Mirage matches its files to your apps by name.")
            .weak(),
    );
    ui.horizontal(|ui| {
        let import = |app: &mut Mirage, path: Option<String>| {
            if let Some(path) = path {
                let apps = app
                    .icon_targets()
                    .into_iter()
                    .map(|(i, n, _)| (i, n))
                    .collect();
                app.settings.icon_busy = true;
                app.settings.icon_status = "Reading the pack…".into();
                app.services.icon_job(IconJob2::ImportPack { path, apps });
            }
        };
        if ui.button("Import a .zip…").clicked() {
            let p = crate::platform::shell::pick_file(
                None,
                "Choose an icon pack",
                ("Zip archives", "*.zip"),
            );
            import(app, p);
        }
        if ui.button("Import a folder…").clicked() {
            let p = crate::platform::shell::pick_folder(None, "Choose a folder of icons");
            import(app, p);
        }
    });

    // --- One app ---------------------------------------------------------------
    section(ui, "Change one app's icon");
    if let Some(target) = app.settings.icon_target.clone() {
        let name = app.any_name(&target);
        let exe = app
            .icon_targets()
            .into_iter()
            .find(|(i, _, _)| *i == target)
            .and_then(|(_, _, e)| e);
        if app.settings.query_for.as_deref() != Some(target.as_str()) {
            app.settings.query_for = Some(target.clone());
            app.settings.logo_query = name.clone();
            app.settings.logo_results = None;
            app.settings.theme_hits.clear();
        }
        egui::Frame::group(ui.style())
            .corner_radius(12)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let tex = app.icon(&target);
                    icon_button(ui, tex, 64.0, false);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&name).size(18.0).strong());
                        ui.horizontal(|ui| {
                            if ui.button("Use the app's own icon").clicked() {
                                app.cfg.custom_icons.remove(&target);
                                app.cfg.preset_icons.remove(&target);
                                app.cfg.library_icons.insert(
                                    target.clone(),
                                    crate::config::LibIcon {
                                        glyph: "original".into(),
                                        style: String::new(),
                                    },
                                );
                            }
                            if ui.button("Use an image file…").clicked() {
                                app.actions
                                    .push(crate::app::Action::PickIcon(target.clone()));
                            }
                            if ui.button("Done").clicked() {
                                app.settings.icon_target = None;
                            }
                        });
                    });
                });

                ui.add_space(8.0);
                ui.label(RichText::new("From the icon styles").strong());
                ui.horizontal_wrapped(|ui| {
                    for t in THEMES {
                        if let Some(real) = crate::themes::find(t.id, &name, exe.as_deref()) {
                            let tex = app.theme_icon(t.id, &real);
                            if icon_button(ui, tex, 52.0, false)
                                .on_hover_text(t.name)
                                .clicked()
                            {
                                app.services.icon_job(IconJob2::ApplyOne {
                                    app_id: target.clone(),
                                    choice: IconChoice::Theme {
                                        theme: t.id.into(),
                                        name: real,
                                    },
                                });
                            }
                        }
                    }
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let edit = ui.add(
                        egui::TextEdit::singleline(&mut app.settings.logo_query)
                            .desired_width(260.0)
                            .hint_text("Search icons"),
                    );
                    let go = ui.button("Search").clicked()
                        || (edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    if go && !app.settings.logo_query.trim().is_empty() {
                        let q = app.settings.logo_query.trim().to_string();
                        app.settings.logo_sent = q.clone();
                        app.settings.theme_hits = THEMES
                            .iter()
                            .flat_map(|t| {
                                crate::themes::search(t.id, &q, 6)
                                    .into_iter()
                                    .map(move |n| (t.id.to_string(), n))
                            })
                            .collect();
                        app.settings.logo_results = None;
                        app.services.icon_job(IconJob2::SearchLogos(q));
                    }
                });
                if !app.settings.theme_hits.is_empty() {
                    ui.label(RichText::new("Icon styles").small().weak());
                    ui.horizontal_wrapped(|ui| {
                        for (theme, real) in app.settings.theme_hits.clone() {
                            let tex = app.theme_icon(&theme, &real);
                            let label = format!(
                                "{real} ({})",
                                crate::themes::theme(&theme).map(|t| t.name).unwrap_or("")
                            );
                            if icon_button(ui, tex, 48.0, false)
                                .on_hover_text(label)
                                .clicked()
                            {
                                app.services.icon_job(IconJob2::ApplyOne {
                                    app_id: target.clone(),
                                    choice: IconChoice::Theme { theme, name: real },
                                });
                            }
                        }
                    });
                }
                match app.settings.logo_results.clone() {
                    Some(Some(list)) if !list.is_empty() => {
                        ui.label(RichText::new("Brand logos").small().weak());
                        ui.horizontal_wrapped(|ui| {
                            for icon in list {
                                let tex = app.logo_icon(&icon);
                                if icon_button(ui, tex, 48.0, false)
                                    .on_hover_text(&icon)
                                    .clicked()
                                {
                                    let tile = app.cfg.logo_tile;
                                    app.services.icon_job(IconJob2::ApplyOne {
                                        app_id: target.clone(),
                                        choice: IconChoice::Logo { icon, tile },
                                    });
                                }
                            }
                        });
                    }
                    Some(Some(_)) => {
                        ui.label(RichText::new("No brand logos found for that search.").weak());
                    }
                    Some(None) => {
                        ui.label(
                            RichText::new(
                                "Couldn't reach the icon search — check your internet connection.",
                            )
                            .weak(),
                        );
                    }
                    None if !app.settings.logo_sent.is_empty() => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Searching…");
                        });
                    }
                    None => {}
                }
            });
        ui.add_space(10.0);
    }

    ui.horizontal(|ui| {
        ui.label("Find an app:");
        ui.add(egui::TextEdit::singleline(&mut app.settings.icon_filter).desired_width(240.0));
    });
    ui.add_space(4.0);
    let q = app.settings.icon_filter.to_lowercase();
    let list: Vec<(String, String)> = app
        .icon_targets()
        .into_iter()
        .map(|(i, n, _)| (i, n))
        .filter(|(_, n)| q.is_empty() || n.to_lowercase().contains(&q))
        .collect();
    for (id, name) in list {
        ui.horizontal(|ui| {
            let tex = app.icon(&id);
            icon_button(
                ui,
                tex,
                30.0,
                app.settings.icon_target.as_deref() == Some(id.as_str()),
            );
            ui.add_sized([280.0, 22.0], egui::Label::new(&name).truncate());
            if ui.button("Change").clicked() {
                app.settings.icon_target = Some(id.clone());
            }
        });
    }

    ui.add_space(14.0);
    ui.label(
        RichText::new(
            "Icon themes: WhiteSur, MacTahoe, Fluent, Colloid and Tela Circle by vinceliuice; Papirus by the Papirus Development Team (all GPL-3.0). Brand logos from Iconify's open-source collections. App logos belong to their owners.",
        )
        .small()
        .weak(),
    );
}

//! Control Center: the dropdown under the menu bar's status icons, with Wi-Fi and
//! Bluetooth toggles, volume and brightness sliders, network/sound shortcuts, and
//! Settings / Lock / Power. Drawn inside the dock's always-present window.

use std::time::Instant;

use egui::{Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Sense, Ui, Vec2};

use crate::app::Mirage;
use crate::design;
use crate::platform::sys;
use crate::platform::system::{Network, RadioKindSimple};
use crate::services::SysCmd;
use crate::theme::{self, glyph};

#[derive(Default)]
pub struct ControlState {
    pub open: bool,
    /// Foreground window when it opened; focus moving elsewhere closes it.
    pub fg_at_open: isize,
    pub closed_at: Option<Instant>,
    power_open: bool,
    mouse_was_down: bool,
    /// Where the dock's Control Center button is (updated every frame)…
    pub anchor_live: Option<Rect>,
    /// …and where it was when the panel opened, so the panel doesn't follow magnification.
    anchor: Option<Rect>,
    volume_drag: Option<f32>,
    brightness_drag: Option<f32>,
}

pub fn toggle(app: &mut Mirage) {
    if app.control.open {
        close(app);
    } else {
        // Ignore the click that just closed it (focus left → closed → same click toggles).
        if app
            .control
            .closed_at
            .map(|t| t.elapsed().as_millis() < 250)
            .unwrap_or(false)
        {
            return;
        }
        app.control.open = true;
        app.control.anchor = app.control.anchor_live;
        app.control.fg_at_open = app.live.last_external_fg;
        app.control.power_open = false;
        app.services.sys(SysCmd::RefreshAll);
    }
}

pub fn close(app: &mut Mirage) {
    app.control.open = false;
    app.control.closed_at = Some(Instant::now());
}

const W: f32 = 360.0;
const PAD: f32 = 18.0;
const TILE_H: f32 = 64.0;
const SLIDER_H: f32 = 44.0;
const ROW_H: f32 = 40.0;
const SUB_H: f32 = 34.0;

/// Draws the panel; returns its rect (with shadow margin) in points, or None when closed.
pub fn show(app: &mut Mirage, ui: &mut Ui) -> Option<Rect> {
    let ctx = ui.ctx().clone();
    let t = ctx.animate_bool_with_time(Id::unique("control-center"), app.control.open, 0.14);
    if t <= 0.001 {
        return None;
    }
    // Focus went to another app (or the desktop): close, like a real menu.
    if app.control.open && app.live.last_external_fg != app.control.fg_at_open {
        close(app);
    }
    let st = app.services.shared.sys.lock().unwrap().clone();
    let down = sys::mouse_down();
    let pressed_now = down && !app.control.mouse_was_down;
    app.control.mouse_was_down = down;
    if app.control.open {
        // Poll for clicks elsewhere (they go to other windows, so we never see them).
        ctx.request_repaint_after(std::time::Duration::from_millis(40));
    }
    let accent = design::accent(app.cfg.appearance.accent);
    let battery = app.live.battery;

    let has_brightness = st.brightness.is_some();
    let peek = app.cfg.general.taskbar_mode == crate::config::TaskbarMode::Hide;
    let rows = 5.0
        + if peek { 1.0 } else { 0.0 }
        + if app.control.power_open {
            4.0 * SUB_H / ROW_H
        } else {
            0.0
        };
    let h = PAD * 2.0
        + TILE_H * 2.0
        + 10.0
        + 14.0
        + SLIDER_H * if has_brightness { 2.0 } else { 1.0 }
        + 14.0
        + rows * ROW_H;
    let full = ui.max_rect();
    // Pop up from the dock button, on the side away from the screen edge.
    let anchor = app.control.anchor.unwrap_or_else(|| {
        Rect::from_center_size(
            Pos2::new(full.right() - 60.0, full.bottom() - 40.0),
            Vec2::splat(48.0),
        )
    });
    let gap = 14.0;
    let slide = (1.0 - t) * 12.0;
    let size = Vec2::new(W, h);
    let rect = match app.cfg.dock.position {
        crate::config::Edge::Bottom => Rect::from_min_size(
            Pos2::new(anchor.center().x - W / 2.0, anchor.top() - gap - h + slide),
            size,
        ),
        crate::config::Edge::Left => Rect::from_min_size(
            Pos2::new(anchor.right() + gap - slide, anchor.center().y - h / 2.0),
            size,
        ),
        crate::config::Edge::Right => Rect::from_min_size(
            Pos2::new(anchor.left() - gap - W + slide, anchor.center().y - h / 2.0),
            size,
        ),
    };
    // Keep it on screen.
    let bounds = full.shrink(10.0);
    let dx = (bounds.left() - rect.left()).max(0.0) + (bounds.right() - rect.right()).min(0.0);
    let dy = (bounds.top() - rect.top()).max(0.0) + (bounds.bottom() - rect.bottom()).min(0.0);
    let rect = rect.translate(Vec2::new(dx, dy));
    if app.control.open && pressed_now {
        let ppp = ctx.pixels_per_point();
        let (cx, cy) = sys::cursor_pos();
        let m = app.monitor;
        let p = Pos2::new((cx - m.x) as f32 / ppp, (cy - m.y - 1) as f32 / ppp);
        // The dock button toggles it itself.
        let on_button = anchor.expand(6.0).contains(p);
        if !rect.expand(4.0).contains(p) && !on_button {
            close(app);
        }
    }
    let mut painter = ui.painter().clone();
    painter.set_opacity(t);
    design::window_body(&painter, rect, 18);
    // Clicks on the panel background shouldn't fall through to the dock.
    ui.interact(rect, Id::unique("cc-bg"), Sense::click());

    let inner = rect.shrink(PAD);
    let mut y = inner.top();
    let half = (inner.width() - 10.0) / 2.0;

    // --- Toggle tiles -------------------------------------------------------
    let tile =
        |ui: &mut Ui, r: Rect, icon: &str, title: &str, sub: &str, on: bool, id: &str| -> bool {
            let resp = ui.interact(r, Id::unique(("cc-tile", id)), Sense::click());
            let fill = if on {
                accent
            } else if resp.hovered() {
                design::CARD_HOVER
            } else {
                design::CARD
            };
            painter.rect_filled(r, CornerRadius::same(14), fill);
            let c = Pos2::new(r.left() + 28.0, r.center().y);
            painter.circle_filled(
                c,
                16.0,
                if on {
                    Color32::from_white_alpha(60)
                } else {
                    Color32::from_white_alpha(22)
                },
            );
            painter.text(
                c,
                Align2::CENTER_CENTER,
                icon,
                FontId::new(15.0, theme::icons()),
                Color32::WHITE,
            );
            painter.text(
                Pos2::new(r.left() + 52.0, r.center().y - 9.0),
                Align2::LEFT_CENTER,
                title,
                FontId::new(13.5, theme::bold()),
                Color32::WHITE,
            );
            let sub_col = if on {
                Color32::from_white_alpha(220)
            } else {
                design::TEXT_DIM
            };
            painter.text(
                Pos2::new(r.left() + 52.0, r.center().y + 9.0),
                Align2::LEFT_CENTER,
                sub,
                FontId::proportional(12.0),
                sub_col,
            );
            resp.clicked()
        };
    let left = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(half, TILE_H));
    let right = Rect::from_min_size(
        Pos2::new(inner.left() + half + 10.0, y),
        Vec2::new(half, TILE_H),
    );
    let wifi_sub = match st.wifi {
        None => "Not available",
        Some(true) => "On",
        Some(false) => "Off",
    };
    if tile(
        ui,
        left,
        glyph::WIFI,
        "Wi-Fi",
        wifi_sub,
        st.wifi == Some(true),
        "wifi",
    ) {
        match st.wifi {
            Some(on) => app
                .services
                .sys(SysCmd::SetRadio(RadioKindSimple::WiFi, !on)),
            None => open_settings(app, "ms-settings:network-wifi"),
        }
    }
    let bt_sub = match st.bluetooth {
        None => "Not available",
        Some(true) => "On",
        Some(false) => "Off",
    };
    if tile(
        ui,
        right,
        glyph::BLUETOOTH,
        "Bluetooth",
        bt_sub,
        st.bluetooth == Some(true),
        "bt",
    ) {
        match st.bluetooth {
            Some(on) => app
                .services
                .sys(SysCmd::SetRadio(RadioKindSimple::Bluetooth, !on)),
            None => open_settings(app, "ms-settings:bluetooth"),
        }
    }
    y += TILE_H + 10.0;

    let left = Rect::from_min_size(Pos2::new(inner.left(), y), Vec2::new(half, TILE_H));
    let right = Rect::from_min_size(
        Pos2::new(inner.left() + half + 10.0, y),
        Vec2::new(half, TILE_H),
    );
    let (net_icon, net_title, net_sub) = match &st.network {
        Network::Wired(_) => (glyph::ETHERNET, "Ethernet", "Connected"),
        Network::WiFi(_) => (glyph::WIFI, "Wi-Fi", "Connected"),
        Network::Disconnected => (glyph::NO_NETWORK, "Network", "Not connected"),
    };
    if tile(ui, left, net_icon, net_title, net_sub, false, "net") {
        open_settings(app, "ms-settings:network-status");
    }
    let (b_icon, b_title, b_sub) = match battery {
        Some((pct, charging)) => (
            if charging {
                glyph::CHARGING
            } else {
                glyph::BATTERY
            },
            format!("{pct}%"),
            if charging {
                "Charging".to_string()
            } else {
                "On battery".to_string()
            },
        ),
        None => (
            glyph::SPEAKERS,
            "Sound".to_string(),
            "Output & devices".to_string(),
        ),
    };
    if tile(ui, right, b_icon, &b_title, &b_sub, false, "sound") {
        open_settings(
            app,
            if battery.is_some() {
                "ms-settings:batterysaver"
            } else {
                "ms-settings:sound"
            },
        );
    }
    y += TILE_H + 14.0;

    // --- Sliders ------------------------------------------------------------
    let slider_row =
        |ui: &mut Ui, y: f32, icon: &str, value: f32, id: &str| -> (bool, Option<f32>) {
            let icon_rect = Rect::from_center_size(
                Pos2::new(inner.left() + 16.0, y + SLIDER_H / 2.0),
                Vec2::splat(32.0),
            );
            let icon_resp = ui.interact(icon_rect, Id::unique(("cc-icon", id)), Sense::click());
            if icon_resp.hovered() {
                painter.circle_filled(icon_rect.center(), 16.0, Color32::from_white_alpha(24));
            }
            painter.text(
                icon_rect.center(),
                Align2::CENTER_CENTER,
                icon,
                FontId::new(16.0, theme::icons()),
                design::TEXT,
            );
            let track = Rect::from_min_size(
                Pos2::new(inner.left() + 42.0, y + SLIDER_H / 2.0 - 6.0),
                Vec2::new(inner.width() - 42.0, 12.0),
            );
            let v = design::slider(ui, track, value, accent, Id::unique(("cc-slider", id)));
            (icon_resp.clicked(), v)
        };
    if let Some((level, muted)) = st.volume {
        let shown = app
            .control
            .volume_drag
            .unwrap_or(if muted { 0.0 } else { level });
        let icon = if muted || shown <= 0.001 {
            glyph::MUTE
        } else if shown < 0.34 {
            glyph::VOLUME_1
        } else if shown < 0.67 {
            glyph::VOLUME_2
        } else {
            glyph::VOLUME
        };
        let (icon_clicked, v) = slider_row(ui, y, icon, shown, "vol");
        if icon_clicked {
            app.services.sys(SysCmd::SetMute(!muted));
        }
        if let Some(v) = v {
            app.control.volume_drag = Some(v);
            app.services.sys(SysCmd::SetVolume(v));
        } else if !ctx.input(|i| i.pointer.primary_down()) {
            app.control.volume_drag = None;
        }
    } else {
        painter.text(
            Pos2::new(inner.left(), y + SLIDER_H / 2.0),
            Align2::LEFT_CENTER,
            "No sound output",
            FontId::proportional(13.0),
            design::TEXT_DIM,
        );
    }
    y += SLIDER_H;
    if let Some(b) = st.brightness {
        let shown = app.control.brightness_drag.unwrap_or(b);
        let (_, v) = slider_row(ui, y, glyph::BRIGHTNESS, shown, "bright");
        if let Some(v) = v {
            app.control.brightness_drag = Some(v);
            app.services.sys(SysCmd::SetBrightness(v));
        } else if !ctx.input(|i| i.pointer.primary_down()) {
            app.control.brightness_drag = None;
        }
        y += SLIDER_H;
    }
    y += 6.0;
    painter.line_segment(
        [Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)],
        egui::Stroke::new(1.0, Color32::from_white_alpha(22)),
    );
    y += 8.0;

    // --- Rows -----------------------------------------------------------------
    let row = |ui: &mut Ui,
               y: f32,
               height: f32,
               icon: &str,
               label: &str,
               chevron: Option<&str>,
               indent: f32|
     -> bool {
        let r = Rect::from_min_size(
            Pos2::new(inner.left() - 6.0 + indent, y),
            Vec2::new(inner.width() + 12.0 - indent, height - 4.0),
        );
        let resp = ui.interact(r, Id::unique(("cc-row", label)), Sense::click());
        if resp.hovered() {
            painter.rect_filled(r, CornerRadius::same(10), Color32::from_white_alpha(20));
        }
        painter.text(
            Pos2::new(r.left() + 18.0, r.center().y),
            Align2::CENTER_CENTER,
            icon,
            FontId::new(14.0, theme::icons()),
            design::TEXT,
        );
        painter.text(
            Pos2::new(r.left() + 38.0, r.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(14.0),
            design::TEXT,
        );
        if let Some(c) = chevron {
            painter.text(
                Pos2::new(r.right() - 14.0, r.center().y),
                Align2::CENTER_CENTER,
                c,
                FontId::new(11.0, theme::icons()),
                design::TEXT_DIM,
            );
        }
        resp.clicked()
    };
    if row(
        ui,
        y,
        ROW_H,
        glyph::SETTINGS,
        "Windows Settings",
        Some(glyph::CHEVRON_RIGHT),
        0.0,
    ) {
        open_settings(app, "ms-settings:");
    }
    y += ROW_H;
    if row(
        ui,
        y,
        ROW_H,
        glyph::APPS,
        "Mirage Settings",
        Some(glyph::CHEVRON_RIGHT),
        0.0,
    ) {
        app.show_settings = true;
        close(app);
    }
    y += ROW_H;
    if row(
        ui,
        y,
        ROW_H,
        glyph::NOTIFICATIONS,
        "Notifications",
        None,
        0.0,
    ) {
        close(app);
        sys::open_notification_center();
    }
    y += ROW_H;
    if peek {
        let label = if app.taskbar_peek {
            "Hide Windows taskbar"
        } else {
            "Show Windows taskbar (tray icons)"
        };
        if row(ui, y, ROW_H, "\u{E75B}", label, None, 0.0) {
            close(app);
            app.actions.push(crate::app::Action::ToggleTaskbarPeek);
        }
        y += ROW_H;
    }
    if row(ui, y, ROW_H, glyph::LOCK, "Lock", None, 0.0) {
        close(app);
        sys::lock();
    }
    y += ROW_H;
    let chevron = if app.control.power_open {
        glyph::CHEVRON_DOWN
    } else {
        glyph::CHEVRON_RIGHT
    };
    if row(ui, y, ROW_H, glyph::POWER, "Power", Some(chevron), 0.0) {
        app.control.power_open = !app.control.power_open;
    }
    y += ROW_H;
    if app.control.power_open {
        if row(ui, y, SUB_H, glyph::MOON, "Sleep", None, 24.0) {
            close(app);
            sys::sleep();
        }
        y += SUB_H;
        if row(ui, y, SUB_H, glyph::RESTART, "Restart…", None, 24.0)
            && sys::confirm("Restart", "Restart your computer now?")
        {
            sys::restart();
        }
        y += SUB_H;
        if row(ui, y, SUB_H, glyph::POWER, "Shut Down…", None, 24.0)
            && sys::confirm("Shut Down", "Shut down your computer now?")
        {
            sys::shut_down();
        }
        y += SUB_H;
        if row(ui, y, SUB_H, glyph::SIGN_OUT, "Sign Out…", None, 24.0)
            && sys::confirm(
                "Sign Out",
                "Sign out of Windows now? Unsaved work in open apps may be lost.",
            )
        {
            sys::sign_out();
        }
    }
    if t < 1.0 {
        ctx.request_repaint();
    }
    Some(rect.expand(24.0))
}

fn open_settings(app: &mut Mirage, uri: &str) {
    close(app);
    sys::shell_open(uri, None);
}

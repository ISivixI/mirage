//! Modern Clock: a big desktop clock that sits on the wallpaper, under every window.
//! A port of "Modern Clock" for GNOME (Tony-Rain) / KDE (Prayag2), with the same
//! fonts (Anurati for the weekday, Poppins for date and time), sizes and spacing.

use chrono::{DateTime, Local, Timelike};
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Pos2, Ui, Vec2};

use crate::config::{ClockCfg, ClockLine, DateStyle};
use crate::platform::sys::Monitor;
use crate::theme;

pub const TITLE: &str = "Mirage Clock";

/// The original's sizes are given for a 1080-pixel-tall screen and scale with it.
const BASE_HEIGHT: f32 = 1080.0;
/// (font size, letter spacing, top padding) in px at 1080p, sliders centred.
/// The spacing is what GNOME actually draws (measured from the original's
/// screenshots, with kerning on), which is tighter than its CSS numbers suggest.
const WEEKDAY: (f32, f32, f32) = (96.0, 8.0, 0.0);
const DATE: (f32, f32, f32) = (24.0, 1.6, 1.0);
const TIME: (f32, f32, f32) = (24.0, 1.6, 0.5);

/// Slider 0..1 → 0.25x..4x, with 0.5 giving exactly 1x (as in the original).
fn user_scale(slider: f32) -> f32 {
    0.25 * 16f32.powf(slider.clamp(0.0, 1.0))
}

pub struct Line {
    pub text: String,
    pub font: FontId,
    pub spacing: f32,
    pub pad_top: f32,
    pub color: Color32,
}

pub fn weekday_text(now: &DateTime<Local>, long: bool) -> String {
    now.format(if long { "%A" } else { "%a" })
        .to_string()
        .to_uppercase()
}

pub fn date_text(now: &DateTime<Local>, style: DateStyle) -> String {
    match style {
        DateStyle::Text => now.format("%d %b %Y").to_string().to_uppercase(),
        DateStyle::Long => now.format("%d %B %Y").to_string().to_uppercase(),
        DateStyle::Numeric => now.format("%d.%m.%Y").to_string(),
        DateStyle::NumericUs => now.format("%m/%d/%Y").to_string(),
    }
}

pub fn time_text(now: &DateTime<Local>, h24: bool) -> String {
    if h24 {
        now.format("%H:%M").to_string()
    } else {
        let h = now.hour();
        let h12 = if h.is_multiple_of(12) { 12 } else { h % 12 };
        format!(
            "{:02}:{:02} {}",
            h12,
            now.minute(),
            if h < 12 { "AM" } else { "PM" }
        )
    }
}

fn decorate(text: String, l: &ClockLine) -> String {
    [l.prefix.trim(), text.as_str(), l.suffix.trim()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The clock's lines at their real size, in points for a screen `screen_px` tall
/// (the smaller side) drawn at `ppp` pixels per point.
pub fn lines(
    cfg: &ClockCfg,
    accent: Color32,
    now: &DateTime<Local>,
    screen_px: f32,
    ppp: f32,
) -> Vec<Line> {
    let monitor_scale = screen_px / BASE_HEIGHT / ppp;
    let make = |l: &ClockLine, base: (f32, f32, f32), text: String| -> Option<Line> {
        if !l.enabled {
            return None;
        }
        let size = (base.0 * monitor_scale * user_scale(l.size))
            .round()
            .max(4.0);
        let spacing = (base.1 * monitor_scale * user_scale(l.spacing)).round();
        let pad_top = base.2 * monitor_scale * user_scale(l.size);
        let color = if cfg.use_accent {
            accent
        } else {
            Color32::from_rgba_unmultiplied(l.color[0], l.color[1], l.color[2], l.color[3])
        };
        Some(Line {
            text: decorate(text, l),
            font: FontId::new(size, theme::clock_family(l.font)),
            spacing,
            pad_top,
            color,
        })
    };
    [
        make(&cfg.weekday, WEEKDAY, weekday_text(now, cfg.weekday_long)),
        make(&cfg.date, DATE, date_text(now, cfg.date_style)),
        make(&cfg.time, TIME, time_text(now, cfg.time_24h)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Window for the clock in physical pixels: the full width of the screen (so the
/// clock can sit anywhere along it) and tall enough for its lines.
pub fn window_rect(cfg: &ClockCfg, m: &Monitor) -> [i32; 4] {
    let screen = m.w.min(m.h) as f32;
    let k = screen / BASE_HEIGHT;
    let mut h = 0.0;
    for (l, base) in [
        (&cfg.weekday, WEEKDAY),
        (&cfg.date, DATE),
        (&cfg.time, TIME),
    ] {
        if l.enabled {
            h += base.0 * k * user_scale(l.size) * 1.6 + base.2 * k;
        }
    }
    let h = (h + 40.0 * k).min(m.h as f32).max(8.0) as i32;
    let cy = m.y as f32 + cfg.y.clamp(0.0, 1.0) * m.h as f32;
    let top = (cy as i32 - h / 2).clamp(m.y, m.y + m.h - h);
    [m.x, top, m.w, h]
}

/// Draws the clock in its window. `monitor_px` is the screen's smaller side in pixels.
/// Returns the window region to keep, in window pixels as [left, top, right, bottom]:
/// just the text (plus its shadow), which also clips away the thin strip and leftover
/// caption button Windows leaves along the top of borderless windows.
pub fn show(ui: &mut Ui, cfg: &ClockCfg, accent: Color32, monitor_px: f32) -> [i32; 4] {
    let ctx = ui.ctx().clone();
    let now = Local::now();
    let ppp = ctx.pixels_per_point();
    let full = ui.max_rect();
    let block = paint(
        ui.painter(),
        full,
        cfg,
        accent,
        monitor_px,
        ppp,
        cfg.x,
        &now,
    );
    // Repaint when the minute (or day) changes.
    let wait = (60 - now.second() as u64) * 1000 - now.timestamp_subsec_millis() as u64;
    ctx.request_repaint_after(std::time::Duration::from_millis(wait.max(50) + 20));

    // The client area starts 1px below the window's origin (winit's top strip).
    let b = block.expand(10.0);
    let px = |v: f32| (v * ppp).round() as i32;
    let w = px(full.width());
    let h = px(full.height());
    [
        px(b.left()).max(0),
        (px(b.top()) + 1).max(3),
        px(b.right()).min(w - 40),
        (px(b.bottom()) + 1).min(h),
    ]
}

/// Paints the clock centred vertically in `area`, at `x_frac` across it. Also used
/// for the previews in Settings and setup (with a smaller `screen_px`).
#[allow(clippy::too_many_arguments)]
pub fn paint(
    painter: &egui::Painter,
    area: egui::Rect,
    cfg: &ClockCfg,
    accent: Color32,
    screen_px: f32,
    ppp: f32,
    x_frac: f32,
    now: &DateTime<Local>,
) -> egui::Rect {
    let galleys: Vec<_> = lines(cfg, accent, now, screen_px, ppp)
        .into_iter()
        .map(|l| {
            let mut job = LayoutJob::default();
            job.append(
                &l.text,
                0.0,
                TextFormat {
                    font_id: l.font,
                    color: l.color,
                    extra_letter_spacing: l.spacing,
                    ..Default::default()
                },
            );
            (painter.layout_job(job), l.pad_top, l.color, l.spacing)
        })
        .collect();
    let block_w = galleys.iter().map(|(g, ..)| g.size().x).fold(0.0, f32::max);
    let block_h: f32 = galleys.iter().map(|(g, pad, ..)| g.size().y + pad).sum();
    // Keep clear of the screen edges (and the window's corners).
    let margin = 48.0;
    let lo = area.left() + block_w / 2.0 + margin;
    let hi = (area.right() - block_w / 2.0 - margin).max(lo);
    let cx = (area.left() + x_frac.clamp(0.0, 1.0) * area.width()).clamp(lo, hi);
    let top = area.center().y - block_h / 2.0;
    let mut y = top;
    for (g, pad, color, spacing) in galleys {
        y += pad;
        // Letter spacing is also added after the last letter; leave it out when centring.
        let w = g.size().x - spacing;
        let pos = Pos2::new(cx - w / 2.0, y);
        if cfg.shadow {
            let shadow = Color32::from_black_alpha(((color.a() as f32) * 0.28) as u8);
            for off in [
                Vec2::new(0.0, 2.0),
                Vec2::new(1.0, 3.0),
                Vec2::new(-1.0, 3.0),
                Vec2::new(0.0, 4.0),
            ] {
                painter.galley_with_override_text_color(pos + off, g.clone(), shadow);
            }
        }
        let h = g.size().y;
        painter.galley(pos, g, color);
        y += h;
    }
    egui::Rect::from_min_size(
        Pos2::new(cx - block_w / 2.0, top),
        Vec2::new(block_w, block_h + 4.0),
    )
}

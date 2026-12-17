//! The dock: a magnifying, auto-hiding row of apps along a screen edge.
//!
//! The dock window spans the whole edge and is transparent; everything outside
//! the dock body is click-through, toggled from the global cursor position.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::time::{Duration, Instant};

use egui::epaint::Shadow;
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui,
};

use crate::app::{Action, DockItem, ItemKind, Mirage};
use crate::config::{path_id, Edge, IndicatorStyle};
use crate::platform::sys;
use crate::theme::Palette;

const SEPARATOR: f32 = 14.0;

#[derive(Default)]
pub struct DockState {
    hovering: bool,
    pointer_main: f32,
    hidden: bool,
    leave_since: Option<Instant>,
    pub bounce: HashMap<String, Instant>,
    drag: Option<Drag>,
}

struct Drag {
    id: String,
    from: usize,
}

/// Maps "along the dock" / "away from the screen edge" coordinates to window points.
#[derive(Clone, Copy)]
pub struct Axis {
    pub edge: Edge,
    pub rect: Rect,
}

impl Axis {
    pub fn main_start(&self) -> f32 {
        match self.edge {
            Edge::Bottom => self.rect.left(),
            _ => self.rect.top(),
        }
    }
    pub fn main_len(&self) -> f32 {
        match self.edge {
            Edge::Bottom => self.rect.width(),
            _ => self.rect.height(),
        }
    }
    pub fn point(&self, main: f32, cross: f32) -> Pos2 {
        match self.edge {
            Edge::Bottom => Pos2::new(main, self.rect.bottom() - cross),
            Edge::Left => Pos2::new(self.rect.left() + cross, main),
            Edge::Right => Pos2::new(self.rect.right() - cross, main),
        }
    }
    pub fn rect(&self, m0: f32, m1: f32, c0: f32, c1: f32) -> Rect {
        Rect::from_two_pos(self.point(m0, c0), self.point(m1, c1))
    }
    pub fn main_of(&self, p: Pos2) -> f32 {
        match self.edge {
            Edge::Bottom => p.x,
            _ => p.y,
        }
    }
    pub fn cross_of(&self, p: Pos2) -> f32 {
        match self.edge {
            Edge::Bottom => self.rect.bottom() - p.y,
            Edge::Left => p.x - self.rect.left(),
            Edge::Right => self.rect.right() - p.x,
        }
    }
}

pub fn radius(r: f32) -> CornerRadius {
    CornerRadius::same(r.clamp(0.0, 255.0) as u8)
}

/// Draws the dock and returns the window-relative pixel rect it needs to receive clicks.
pub fn show(app: &mut Mirage, ui: &mut Ui) -> [i32; 4] {
    let ctx = ui.ctx().clone();
    let full = ui.max_rect();
    let cfg = app.cfg.dock.clone();
    let pal = app.palette;
    let corner = app.cfg.appearance.corner_radius;
    let border = app.cfg.appearance.border;
    let axis = Axis {
        edge: cfg.position,
        rect: full,
    };
    let items = app.dock_items();
    let n = items.len();

    // Cursor in window points, from the global position so it works while click-through.
    let ppp = ctx.pixels_per_point();
    let local = match app.placed_rect("dock") {
        Some(r) => {
            let (cx, cy) = sys::cursor_pos();
            Some(Pos2::new(
                (cx - r[0]) as f32 / ppp,
                (cy - r[1]) as f32 / ppp,
            ))
        }
        None => ctx.input(|i| i.pointer.hover_pos()),
    };
    let inside = |z: Rect| local.map(|p| z.contains(p)).unwrap_or(false);

    let s = cfg.icon_size;
    let thick = s + cfg.padding * 2.0;
    let base_sizes: Vec<f32> = items
        .iter()
        .map(|it| {
            if it.kind == ItemKind::Separator {
                SEPARATOR
            } else {
                s
            }
        })
        .collect();
    let gaps = cfg.spacing * n.saturating_sub(1) as f32;
    let base_total = base_sizes.iter().sum::<f32>() + gaps + cfg.padding * 2.0;
    let center = axis.main_start() + axis.main_len() / 2.0;
    let mut base_centers = Vec::with_capacity(n);
    {
        let mut p = center - base_total / 2.0 + cfg.padding;
        for &sz in &base_sizes {
            base_centers.push(p + sz / 2.0);
            p += sz + cfg.spacing;
        }
    }

    // --- Auto-hide ---------------------------------------------------------
    let hide_t = ctx.animate_bool_with_time(Id::unique("dock-hidden"), app.dock.hidden, 0.22);
    let slide = hide_t * (thick + cfg.margin + 8.0);
    let span = (center - base_total / 2.0, center + base_total / 2.0);
    let mag_extra = if cfg.magnification {
        s * (cfg.magnification_scale - 1.0).max(0.0)
    } else {
        0.0
    };
    let entry_zone = axis.rect(span.0, span.1, -2.0, cfg.margin + thick - slide);
    let stay_zone = axis.rect(
        span.0 - s,
        span.1 + s,
        -2.0,
        cfg.margin + thick + mag_extra + 10.0 - slide,
    );
    let dragging = app.dock.drag.is_some();
    let hovering = dragging
        || if app.dock.hovering {
            inside(stay_zone)
        } else {
            inside(entry_zone) && hide_t < 0.6
        };
    app.dock.hovering = hovering;

    let at_edge = local
        .map(|p| {
            let m = axis.main_of(p);
            axis.cross_of(p) <= 3.0 && m >= span.0 - s && m <= span.1 + s
        })
        .unwrap_or(false);
    // Auto-hide, either always or while a maximized window is in use (like macOS).
    let auto = cfg.autohide || (cfg.hide_when_maximized && app.live.fg_maximized);
    if auto {
        if hovering || at_edge || app.show_launchpad || app.control.open {
            app.dock.hidden = false;
            app.dock.leave_since = None;
        } else {
            let since = *app.dock.leave_since.get_or_insert_with(Instant::now);
            let delay = Duration::from_millis(cfg.autohide_delay_ms as u64);
            if since.elapsed() >= delay {
                app.dock.hidden = true;
            } else {
                ctx.request_repaint_after(delay - since.elapsed());
            }
        }
    } else {
        app.dock.hidden = false;
    }

    // --- Magnification -------------------------------------------------------
    let hs = ctx.animate_bool_with_time(
        Id::unique("dock-hover"),
        hovering && cfg.magnification,
        0.14,
    );
    if hovering {
        if let Some(p) = local {
            app.dock.pointer_main = axis.main_of(p);
        }
    }
    let range = cfg.magnification_range.max(0.5) * (s + cfg.spacing);
    let max_scale = cfg.magnification_scale.max(1.0);
    let sizes: Vec<f32> = items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            if it.kind == ItemKind::Separator {
                return SEPARATOR;
            }
            let d = (app.dock.pointer_main - base_centers[i]).abs();
            let k = if d < range {
                ((PI * d / range).cos() + 1.0) / 2.0
            } else {
                0.0
            };
            s * (1.0 + (max_scale - 1.0) * k * hs)
        })
        .collect();
    let total = sizes.iter().sum::<f32>() + gaps + cfg.padding * 2.0;
    let start = center - total / 2.0;

    // --- Body ----------------------------------------------------------------
    let (b0, b1) = if cfg.full_width {
        (
            axis.main_start() + cfg.margin,
            axis.main_start() + axis.main_len() - cfg.margin,
        )
    } else {
        (start, start + total)
    };
    let body = axis.rect(b0, b1, cfg.margin - slide, cfg.margin + thick - slide);
    let painter = ui.painter().clone();
    if hide_t < 0.999 && n > 0 {
        let shadow = Shadow {
            offset: [0, 4],
            blur: 26,
            spread: 0,
            color: Color32::from_black_alpha(55),
        };
        painter.add(shadow.as_shape(body, radius(corner)));
        let stroke = if border {
            Stroke::new(1.0, pal.border)
        } else {
            Stroke::NONE
        };
        painter.rect(
            body,
            radius(corner),
            pal.dock_fill,
            stroke,
            StrokeKind::Inside,
        );
        painter.rect_stroke(
            body.shrink(1.0),
            radius(corner - 1.0),
            Stroke::new(1.0, pal.inner_highlight),
            StrokeKind::Inside,
        );
    }
    let body_resp = ui.interact(body, Id::unique("dock-body"), Sense::click());
    if body_resp.secondary_clicked() {
        app.actions.push(Action::DockMenu);
    }

    // --- Items ---------------------------------------------------------------
    let mut pin_centers: Vec<f32> = Vec::new();
    let mut finished_bounces = Vec::new();
    let mut pos = start + cfg.padding;
    let mut hovered_label: Option<(Rect, String)> = None;
    for (i, item) in items.iter().enumerate() {
        let size = sizes[i];
        let m0 = pos;
        pos += size + cfg.spacing;

        if item.kind == ItemKind::Separator {
            let mc = m0 + size / 2.0;
            let a = axis.point(mc, cfg.margin + cfg.padding * 1.2 - slide);
            let b = axis.point(mc, cfg.margin + thick - cfg.padding * 1.2 - slide);
            painter.line_segment([a, b], Stroke::new(1.0, pal.text_dim.gamma_multiply(0.45)));
            continue;
        }

        let mut lift = 0.0;
        if let Some(t0) = app.dock.bounce.get(&item.id) {
            let t = t0.elapsed().as_secs_f32();
            if t < 1.8 && item.windows.is_empty() {
                lift = (t * PI * 2.2).sin().abs() * s * 0.42 * (1.0 - t / 1.8);
                ctx.request_repaint();
            } else {
                finished_bounces.push(item.id.clone());
            }
        }

        let c0 = cfg.margin + cfg.padding - slide + lift;
        let icon_rect = axis.rect(m0, m0 + size, c0, c0 + size);
        if let ItemKind::Pinned(_) = item.kind {
            pin_centers.push(m0 + size / 2.0);
        }

        let resp = ui.interact(
            icon_rect,
            Id::unique(("dock-item", &item.id)),
            Sense::click_and_drag(),
        );
        let being_dragged = app
            .dock
            .drag
            .as_ref()
            .map(|d| d.id == item.id)
            .unwrap_or(false);
        if !being_dragged {
            let tint = if resp.is_pointer_button_down_on() {
                Color32::from_gray(170)
            } else {
                Color32::WHITE
            };
            draw_icon(app, &painter, item, icon_rect, tint, cfg.icon_shadow);
        } else if let Some(last) = pin_centers.last_mut() {
            *last = f32::NAN; // ignore the dragged item when computing the drop slot
        }

        if !item.windows.is_empty() && cfg.indicator != IndicatorStyle::None {
            let mc = m0 + size / 2.0;
            let p = axis.point(mc, cfg.margin + (cfg.padding * 0.45).max(2.5) - slide);
            match cfg.indicator {
                IndicatorStyle::Dot => {
                    painter.circle_filled(p, 2.3, pal.indicator);
                }
                IndicatorStyle::Bar => {
                    let len = if item.windows.len() > 1 { 16.0 } else { 9.0 };
                    let r = match cfg.position {
                        Edge::Bottom => Rect::from_center_size(p, egui::vec2(len, 3.0)),
                        _ => Rect::from_center_size(p, egui::vec2(3.0, len)),
                    };
                    painter.rect_filled(r, CornerRadius::same(2), pal.accent);
                }
                IndicatorStyle::None => {}
            }
        }

        if resp.hovered() && cfg.show_labels && !dragging && hovering {
            hovered_label = Some((icon_rect, item.name.clone()));
        }

        if item.kind == ItemKind::ControlCenter {
            app.control.anchor_live = Some(icon_rect);
        }
        if resp.clicked() {
            app.actions.push(Action::Click(item.clone()));
        }
        if resp.middle_clicked() && matches!(item.kind, ItemKind::Pinned(_) | ItemKind::Running) {
            app.actions.push(Action::Launch(item.id.clone()));
        }
        if resp.secondary_clicked() {
            app.actions.push(if item.kind == ItemKind::Trash {
                Action::TrashMenu
            } else {
                Action::ItemMenu(item.clone())
            });
        }
        if let ItemKind::Pinned(pi) = item.kind {
            if resp.drag_started() {
                app.dock.drag = Some(Drag {
                    id: item.id.clone(),
                    from: pi,
                });
            }
        }
    }
    for id in finished_bounces {
        app.dock.bounce.remove(&id);
    }

    if let Some((r, text)) = hovered_label {
        tooltip(&painter, &axis, r, &text, &pal);
    }

    // --- Drag to reorder / drag off to remove -------------------------------
    if let Some(drag) = app.dock.drag.as_ref() {
        let pointer = ctx.input(|i| i.pointer.interact_pos()).or(local);
        let released = ctx.input(|i| !i.pointer.primary_down());
        if let Some(p) = pointer {
            let far = axis.cross_of(p) > cfg.margin + thick + s * 1.1;
            let ghost = Rect::from_center_size(p, egui::vec2(s, s));
            if let Some(item) = items.iter().find(|it| it.id == drag.id) {
                let tint = Color32::from_white_alpha(if far { 140 } else { 220 });
                draw_icon(app, &painter, item, ghost, tint, false);
            }
            if far {
                painter.text(
                    ghost.center_top() - egui::vec2(0.0, 8.0),
                    Align2::CENTER_BOTTOM,
                    "Remove",
                    FontId::proportional(12.0),
                    pal.text,
                );
            }
            if released {
                let drag = app.dock.drag.take().unwrap();
                if far {
                    app.actions.push(Action::Unpin(drag.id));
                } else {
                    let m = axis.main_of(p);
                    let to = pin_centers
                        .iter()
                        .filter(|c| !c.is_nan() && **c < m)
                        .count();
                    if to != drag.from {
                        app.actions.push(Action::MovePin {
                            from: drag.from,
                            to,
                        });
                    }
                }
            }
        } else if released {
            app.dock.drag = None;
        }
        ctx.request_repaint();
    }

    // --- Files dropped onto the dock get pinned --------------------------------
    let dropped: Vec<std::path::PathBuf> = ctx.input(|i| {
        i.raw
            .dropped_files
            .iter()
            .map(|f| f.path().to_path_buf())
            .collect()
    });
    for path in dropped {
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        app.actions.push(Action::Pin {
            id: path_id(&path.to_string_lossy()),
            name,
        });
    }

    // --- Click-through outside the dock ---------------------------------------
    // The window covers the whole edge, but only this region is drawn or clickable.
    let region = if dragging {
        full
    } else if hovering {
        // Body + magnified icons + labels.
        axis.rect(
            span.0 - s - 160.0,
            span.1 + s + 160.0,
            -2.0,
            axis_thickness(&axis),
        )
    } else {
        entry_zone.union(body)
    };
    let px = |v: f32| (v * ppp).round() as i32;
    // winit keeps a 1px non-client strip at the top of undecorated windows, so the
    // client area starts 1px below the window's own origin.
    [
        px(region.left()),
        px(region.top()) + 1,
        px(region.right()),
        px(region.bottom()) + 1,
    ]
}

fn axis_thickness(axis: &Axis) -> f32 {
    match axis.edge {
        Edge::Bottom => axis.rect.height(),
        _ => axis.rect.width(),
    }
}

pub fn draw_icon(
    app: &mut Mirage,
    painter: &Painter,
    item: &DockItem,
    rect: Rect,
    tint: Color32,
    shadow: bool,
) {
    let pal = app.palette;
    if item.kind == ItemKind::Launchpad {
        draw_launchpad_glyph(painter, rect, tint);
        return;
    }
    if item.kind == ItemKind::ControlCenter {
        draw_control_center_glyph(painter, rect, tint, app.control.open);
        return;
    }
    let tex = app.icon(&item.id);
    draw_texture_or_letter(painter, tex, rect, tint, shadow, &item.name, &pal);
}

pub fn draw_texture_or_letter(
    painter: &Painter,
    tex: Option<egui::TextureId>,
    rect: Rect,
    tint: Color32,
    shadow: bool,
    name: &str,
    pal: &Palette,
) {
    let w = rect.width();
    if shadow {
        let sh = Shadow {
            offset: [0, 2],
            blur: (w * 0.18).clamp(4.0, 30.0) as u8,
            spread: 0,
            color: Color32::from_black_alpha(40),
        };
        painter.add(sh.as_shape(rect.shrink(w * 0.16), radius(w * 0.2)));
    }
    match tex {
        Some(t) => {
            painter.image(
                t,
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                tint,
            );
        }
        None => {
            let r = rect.shrink(w * 0.08);
            painter.rect_filled(
                r,
                radius(w * 0.22),
                pal.tile.gamma_multiply(tint.a() as f32 / 255.0),
            );
            let letter = name
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default();
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                letter,
                FontId::proportional(w * 0.42),
                pal.text.gamma_multiply(tint.a() as f32 / 255.0),
            );
        }
    }
}

/// A Launchpad-style tile: dark rounded square with a 3×3 grid of colourful squares.
pub fn draw_launchpad_glyph(painter: &Painter, rect: Rect, tint: Color32) {
    let w = rect.width();
    let r = rect.shrink(w * 0.07);
    let a = tint.a() as f32 / 255.0;
    let dim = tint.r() as f32 / 255.0;
    let sh = Shadow {
        offset: [0, 2],
        blur: (w * 0.15) as u8,
        spread: 0,
        color: Color32::from_black_alpha((50.0 * a) as u8),
    };
    painter.add(sh.as_shape(r, radius(w * 0.22)));
    painter.rect_filled(
        r,
        radius(w * 0.22),
        Color32::from_rgb(52, 56, 70).gamma_multiply(a * dim),
    );
    let top = Rect::from_min_max(r.min, egui::pos2(r.max.x, r.center().y));
    painter.rect_filled(
        top,
        CornerRadius {
            nw: (w * 0.22) as u8,
            ne: (w * 0.22) as u8,
            sw: 0,
            se: 0,
        },
        Color32::from_white_alpha((14.0 * a) as u8),
    );
    const COLORS: [[u8; 3]; 9] = [
        [255, 95, 87],
        [255, 189, 46],
        [40, 200, 64],
        [10, 132, 255],
        [191, 90, 242],
        [255, 55, 95],
        [100, 210, 255],
        [255, 159, 10],
        [48, 209, 88],
    ];
    let inner = r.shrink(w * 0.17);
    let cell = inner.width() / 3.0;
    for (i, c) in COLORS.iter().enumerate() {
        let (cx, cy) = ((i % 3) as f32, (i / 3) as f32);
        let sq = Rect::from_min_size(
            egui::pos2(inner.left() + cx * cell, inner.top() + cy * cell),
            egui::vec2(cell, cell),
        )
        .shrink(cell * 0.14);
        let col = Color32::from_rgb(c[0], c[1], c[2]).gamma_multiply(a * dim);
        painter.rect_filled(sq, radius(cell * 0.25), col);
    }
}

/// Control Center tile: an indigo rounded square with two toggle switches.
pub fn draw_control_center_glyph(painter: &Painter, rect: Rect, tint: Color32, open: bool) {
    let w = rect.width();
    let r = rect.shrink(w * 0.07);
    let a = tint.a() as f32 / 255.0;
    let dim = tint.r() as f32 / 255.0;
    let sh = Shadow {
        offset: [0, 2],
        blur: (w * 0.15) as u8,
        spread: 0,
        color: Color32::from_black_alpha((50.0 * a) as u8),
    };
    painter.add(sh.as_shape(r, radius(w * 0.22)));
    let base = if open {
        Color32::from_rgb(88, 86, 214)
    } else {
        Color32::from_rgb(58, 62, 140)
    };
    painter.rect_filled(r, radius(w * 0.22), base.gamma_multiply(a * dim));
    let top = Rect::from_min_max(r.min, egui::pos2(r.max.x, r.center().y));
    painter.rect_filled(
        top,
        CornerRadius {
            nw: (w * 0.22) as u8,
            ne: (w * 0.22) as u8,
            sw: 0,
            se: 0,
        },
        Color32::from_white_alpha((22.0 * a) as u8),
    );
    // Two pills: the top one switched on (knob right), the bottom one off (knob left).
    let pill_w = r.width() * 0.58;
    let pill_h = r.height() * 0.22;
    for (i, on) in [(0, true), (1, false)] {
        let cy = r.center().y
            + if i == 0 {
                -pill_h * 0.75
            } else {
                pill_h * 0.75
            };
        let pill = Rect::from_center_size(egui::pos2(r.center().x, cy), egui::vec2(pill_w, pill_h));
        let track = if on {
            Color32::from_rgb(110, 200, 255)
        } else {
            Color32::from_white_alpha(70)
        };
        painter.rect_filled(pill, radius(pill_h * 0.5), track.gamma_multiply(a * dim));
        let kr = pill_h * 0.38;
        let kx = if on {
            pill.right() - pill_h * 0.5
        } else {
            pill.left() + pill_h * 0.5
        };
        painter.circle_filled(
            egui::pos2(kx, cy),
            kr,
            Color32::WHITE.gamma_multiply(a * dim),
        );
    }
}

fn tooltip(painter: &Painter, axis: &Axis, icon: Rect, text: &str, pal: &Palette) {
    let galley = painter.layout_no_wrap(
        text.to_string(),
        FontId::proportional(13.0),
        pal.tooltip_text,
    );
    let size = galley.size() + egui::vec2(20.0, 10.0);
    let rect = match axis.edge {
        Edge::Bottom => Rect::from_center_size(
            egui::pos2(icon.center().x, icon.top() - 10.0 - size.y / 2.0),
            size,
        ),
        Edge::Left => Rect::from_min_size(
            egui::pos2(icon.right() + 12.0, icon.center().y - size.y / 2.0),
            size,
        ),
        Edge::Right => Rect::from_min_size(
            egui::pos2(icon.left() - 12.0 - size.x, icon.center().y - size.y / 2.0),
            size,
        ),
    };
    // Keep it on-screen.
    let rect = rect.translate(egui::vec2(
        (axis.rect.left() + 4.0 - rect.left()).max(0.0)
            - (rect.right() - axis.rect.right() + 4.0).max(0.0),
        0.0,
    ));
    let sh = Shadow {
        offset: [0, 2],
        blur: 10,
        spread: 0,
        color: Color32::from_black_alpha(40),
    };
    painter.add(sh.as_shape(rect, CornerRadius::same(7)));
    painter.rect(
        rect,
        CornerRadius::same(7),
        pal.tooltip_bg,
        Stroke::new(1.0, pal.border),
        StrokeKind::Inside,
    );
    painter.galley(rect.min + egui::vec2(10.0, 5.0), galley, pal.tooltip_text);
}

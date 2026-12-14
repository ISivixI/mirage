//! Mirage's app design language (inspired by the "Appnamics" dashboard concept):
//! deep navy-indigo surfaces with a violet glow, a slim icon sidebar, a light hero band,
//! translucent cards, uppercase tabs with an accent underline, and pill controls.

use egui::{
    epaint::{Mesh, Shadow, Vertex, WHITE_UV},
    Align2, Color32, CornerRadius, FontId, Id, Painter, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use crate::theme;

pub const BG_TOP: Color32 = Color32::from_rgb(40, 45, 104);
pub const BG_BOTTOM: Color32 = Color32::from_rgb(20, 24, 54);
pub const SIDEBAR: Color32 = Color32::from_rgb(17, 21, 46);
pub const CARD: Color32 = Color32::from_rgba_premultiplied(14, 16, 26, 26);
pub const CARD_HOVER: Color32 = Color32::from_rgba_premultiplied(24, 26, 40, 40);
pub const CARD_BORDER: Color32 = Color32::from_rgba_premultiplied(22, 24, 34, 34);
pub const TEXT: Color32 = Color32::from_rgb(234, 237, 255);
pub const TEXT_DIM: Color32 = Color32::from_rgb(143, 151, 199);
pub const HERO: Color32 = Color32::from_rgb(244, 246, 251);
pub const HERO_TEXT: Color32 = Color32::from_rgb(36, 40, 66);
pub const HERO_DIM: Color32 = Color32::from_rgb(110, 116, 145);
pub const GREEN: Color32 = Color32::from_rgb(92, 184, 92);

pub fn accent(app_accent: [u8; 3]) -> Color32 {
    Color32::from_rgb(app_accent[0], app_accent[1], app_accent[2])
}

/// Vertical gradient over a plain rectangle.
pub fn gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    let i = mesh.vertices.len() as u32;
    for (pos, color) in [
        (rect.left_top(), top),
        (rect.right_top(), top),
        (rect.right_bottom(), bottom),
        (rect.left_bottom(), bottom),
    ] {
        mesh.vertices.push(Vertex {
            pos,
            uv: WHITE_UV,
            color,
        });
    }
    mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    painter.add(mesh);
}

/// Soft radial glow (concentric translucent circles).
pub fn glow(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let steps = 14;
    for k in 0..steps {
        let t = k as f32 / steps as f32;
        let r = radius * (1.0 - t);
        painter.circle_filled(center, r, color.gamma_multiply(0.07 + 0.05 * t));
    }
}

/// The app background: navy gradient with a violet glow near the top.
pub fn background(painter: &Painter, rect: Rect) {
    gradient(painter, rect, BG_TOP, BG_BOTTOM);
    let p = painter.with_clip_rect(rect);
    glow(
        &p,
        Pos2::new(rect.center().x, rect.top() + 40.0),
        rect.width() * 0.45,
        Color32::from_rgb(120, 90, 220),
    );
}

/// A rounded window body for borderless windows (Setup, Control Center).
pub fn window_body(painter: &Painter, rect: Rect, radius: u8) {
    let sh = Shadow {
        offset: [0, 14],
        blur: 40,
        spread: 0,
        color: Color32::from_black_alpha(110),
    };
    painter.add(sh.as_shape(rect, CornerRadius::same(radius)));
    painter.rect_filled(rect, CornerRadius::same(radius), BG_BOTTOM);
    let inner = rect.shrink(radius as f32 * 0.6);
    let p = painter.with_clip_rect(inner);
    gradient(&p, inner, BG_TOP, BG_BOTTOM);
    painter.rect_filled(
        Rect::from_min_max(rect.min, Pos2::new(rect.max.x, inner.min.y)),
        CornerRadius {
            nw: radius,
            ne: radius,
            sw: 0,
            se: 0,
        },
        BG_TOP,
    );
    glow(
        &p,
        Pos2::new(rect.center().x, rect.top() + 30.0),
        rect.width() * 0.4,
        Color32::from_rgb(120, 90, 220),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0, Color32::from_white_alpha(28)),
        StrokeKind::Inside,
    );
}

/// Card surface; returns the hover/click response when `id` is given.
pub fn card(
    ui: &mut Ui,
    rect: Rect,
    id: Option<Id>,
    selected: bool,
    accent: Color32,
) -> Option<Response> {
    let resp = id.map(|id| ui.interact(rect, id, Sense::click()));
    let hovered = resp.as_ref().map(|r| r.hovered()).unwrap_or(false);
    let fill = if hovered { CARD_HOVER } else { CARD };
    let stroke = if selected {
        Stroke::new(2.0, accent)
    } else {
        Stroke::new(1.0, CARD_BORDER)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(12),
        fill,
        stroke,
        StrokeKind::Inside,
    );
    resp
}

/// Light hero band with a big thin title, like the reference's header.
pub fn hero(ui: &mut Ui, rect: Rect, title: &str, subtitle: &str) {
    let p = ui.painter();
    gradient(p, rect, HERO, Color32::from_rgb(232, 236, 247));
    p.text(
        rect.left_center() + Vec2::new(32.0, -14.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(30.0),
        HERO_TEXT,
    );
    p.text(
        rect.left_center() + Vec2::new(33.0, 18.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(13.5),
        HERO_DIM,
    );
}

/// Round sidebar button with an icon-font glyph.
pub fn sidebar_button(
    ui: &mut Ui,
    center: Pos2,
    glyph: &str,
    color: Color32,
    selected: bool,
    tip: &str,
) -> bool {
    let rect = Rect::from_center_size(center, Vec2::splat(40.0));
    let resp = ui
        .interact(
            rect,
            Id::unique(("sidebar", glyph, center.y as i32)),
            Sense::click(),
        )
        .on_hover_text(tip);
    let p = ui.painter();
    if selected {
        p.rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left() - 12.0, center.y - 14.0),
                Vec2::new(3.0, 28.0),
            ),
            CornerRadius::same(2),
            color,
        );
    }
    let fill = if selected || resp.hovered() {
        color
    } else {
        color.gamma_multiply(0.75)
    };
    p.circle_filled(center, 17.0, fill);
    p.text(
        center,
        Align2::CENTER_CENTER,
        glyph,
        FontId::new(15.0, theme::icons()),
        Color32::WHITE,
    );
    resp.clicked()
}

/// Pill-shaped primary button (the reference's green CTA).
pub fn primary_button(ui: &mut Ui, rect: Rect, label: &str, color: Color32) -> bool {
    let resp = ui.interact(
        rect,
        Id::unique(("primary", label, rect.min.x as i32, rect.min.y as i32)),
        Sense::click(),
    );
    let fill = if resp.hovered() {
        color.gamma_multiply(1.12)
    } else {
        color
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::new(14.0, theme::bold()),
        Color32::WHITE,
    );
    resp.clicked()
}

pub fn secondary_button(ui: &mut Ui, rect: Rect, label: &str) -> bool {
    let resp = ui.interact(
        rect,
        Id::unique(("secondary", label, rect.min.x as i32, rect.min.y as i32)),
        Sense::click(),
    );
    let fill = Color32::from_white_alpha(if resp.hovered() { 34 } else { 18 });
    ui.painter().rect(
        rect,
        CornerRadius::same(8),
        fill,
        Stroke::new(1.0, Color32::from_white_alpha(30)),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(14.0),
        TEXT,
    );
    resp.clicked()
}

/// iOS-style switch. Returns true when toggled.
pub fn switch(ui: &mut Ui, rect: Rect, on: &mut bool, accent: Color32, id: Id) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    let t = ui.ctx().animate_bool_with_time(id, *on, 0.12);
    let track = Color32::from_white_alpha(40).lerp_to_gamma(accent, t);
    ui.painter()
        .rect_filled(rect, CornerRadius::same((rect.height() / 2.0) as u8), track);
    let r = rect.height() / 2.0 - 3.0;
    let x = rect.left() + 3.0 + r + t * (rect.width() - 6.0 - 2.0 * r);
    ui.painter()
        .circle_filled(Pos2::new(x, rect.center().y), r, Color32::WHITE);
    if resp.clicked() {
        *on = !*on;
        return true;
    }
    false
}

/// Pill slider. Returns Some(new value) while being changed.
pub fn slider(ui: &mut Ui, rect: Rect, value: f32, accent: Color32, id: Id) -> Option<f32> {
    let resp = ui.interact(
        rect.expand2(Vec2::new(4.0, 8.0)),
        id,
        Sense::click_and_drag(),
    );
    let p = ui.painter();
    let h = rect.height();
    p.rect_filled(
        rect,
        CornerRadius::same((h / 2.0) as u8),
        Color32::from_white_alpha(30),
    );
    let v = value.clamp(0.0, 1.0);
    let fill = Rect::from_min_size(rect.min, Vec2::new((rect.width() * v).max(h), h));
    p.rect_filled(fill, CornerRadius::same((h / 2.0) as u8), accent);
    let knob = Pos2::new(
        (rect.left() + rect.width() * v).clamp(rect.left() + h / 2.0, rect.right() - h / 2.0),
        rect.center().y,
    );
    p.circle_filled(
        knob + Vec2::new(0.0, 1.0),
        h * 0.75,
        Color32::from_black_alpha(50),
    );
    p.circle_filled(knob, h * 0.72, Color32::WHITE);
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            return Some(((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0));
        }
    }
    None
}

/// Visuals for egui widgets drawn on top of the navy surfaces.
pub fn apply_widget_style(ui: &mut Ui, accent: Color32) {
    let v = ui.visuals_mut();
    *v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = BG_BOTTOM;
    v.extreme_bg_color = Color32::from_rgba_unmultiplied(10, 12, 30, 160);
    v.faint_bg_color = Color32::from_white_alpha(10);
    v.selection.bg_fill = accent;
    v.hyperlink_color = accent;
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(8);
    }
    v.widgets.inactive.weak_bg_fill = Color32::from_white_alpha(18);
    v.widgets.inactive.bg_fill = Color32::from_white_alpha(18);
    v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(34);
    v.widgets.hovered.bg_fill = Color32::from_white_alpha(34);
    v.widgets.active.weak_bg_fill = accent;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_white_alpha(24));
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_white_alpha(20));
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_DIM);
}

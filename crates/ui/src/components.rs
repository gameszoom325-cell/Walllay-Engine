use egui::{
    Align2, Color32, CornerRadius, Frame, Margin, Pos2, Rect, Response, RichText, Sense, Stroke,
    Ui, Vec2,
};

use crate::theme::{
    ACCENT, ACTIVE_BLUE, BORDER, BORDER_SUBTLE, CARD, HOVER, MUTED_GRAY, ON_ACCENT, RADIUS_LG,
    RADIUS_MD, RADIUS_SM, SOFT_GRAY, SUCCESS, SUCCESS_BG, TEXT,
};

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(RADIUS_LG))
        .inner_margin(Margin::same(16))
}

pub fn active_card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.5, ACTIVE_BLUE))
        .corner_radius(CornerRadius::same(RADIUS_LG))
        .inner_margin(Margin::same(16))
}

pub fn primary_button(ui: &mut Ui, label: &str) -> Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .color(ON_ACCENT)
            .size(13.0)
            .strong(),
    )
    .fill(ACCENT)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(RADIUS_MD))
    .min_size(Vec2::new(0.0, 34.0));
    ui.add(btn)
}

pub fn secondary_button(ui: &mut Ui, label: &str) -> Response {
    let btn = egui::Button::new(RichText::new(label).color(TEXT).size(13.0))
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(RADIUS_MD))
        .min_size(Vec2::new(0.0, 34.0));
    ui.add(btn)
}

pub fn blue_pill_button(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let (fill, text_col, stroke) = if selected {
        (ACTIVE_BLUE, ACCENT, Stroke::NONE)
    } else {
        (Color32::TRANSPARENT, SOFT_GRAY, Stroke::NONE)
    };
    let btn = egui::Button::new(RichText::new(label).color(text_col).size(12.5).strong())
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(RADIUS_SM))
        .min_size(Vec2::new(0.0, 28.0));
    ui.add(btn)
}

pub fn status_badge(ui: &mut Ui, label: &str, ok: bool) {
    let (bg, fg) = if ok {
        (SUCCESS_BG, SUCCESS)
    } else {
        (HOVER, SOFT_GRAY)
    };
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, fg.gamma_multiply(0.35)))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(label).color(fg).size(11.5).strong());
        });
}

pub fn permission_chip(ui: &mut Ui, label: &str) {
    Frame::new()
        .fill(HOVER)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(RADIUS_SM))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(label).color(SOFT_GRAY).size(11.0));
        });
}

/// Smooth animated toggle switch matching the dark blue pill style in Settings/Widgets/Plugins.
pub fn toggle_switch(ui: &mut Ui, on: &mut bool) -> Response {
    let desired_size = Vec2::new(38.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
    let bg = lerp_color(HOVER, ACTIVE_BLUE, how_on);
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(11), bg);
    let knob_x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, how_on);
    painter.circle_filled(Pos2::new(knob_x, rect.center().y), 8.0, ACCENT);
    response
}

pub fn nav_item(ui: &mut Ui, icon: &str, label: &str, active: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    let bg = if active {
        ACTIVE_BLUE
    } else if response.hovered() {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active || response.hovered() {
        ACCENT
    } else {
        SOFT_GRAY
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(RADIUS_MD), bg);
    painter.text(
        Pos2::new(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        icon,
        egui::FontId::proportional(14.0),
        fg,
    );
    painter.text(
        Pos2::new(rect.left() + 36.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.5),
        fg,
    );
    response
}

/// Renders a crisp, layered procedural artwork preview so wallpapers look alive
/// even offline without relying on external CDN image URLs.
pub fn paint_wallpaper_art(
    painter: &egui::Painter,
    rect: Rect,
    palette: [[u8; 3]; 3],
    time: f64,
    animated: bool,
    rounding: u8,
) {
    let cr = CornerRadius::same(rounding);
    let top = Color32::from_rgb(palette[0][0], palette[0][1], palette[0][2]);
    let mid = Color32::from_rgb(palette[1][0], palette[1][1], palette[1][2]);
    let bot = Color32::from_rgb(palette[2][0], palette[2][1], palette[2][2]);

    painter.rect_filled(rect, cr, top);
    // Clip to card interior
    let clipped = painter.with_clip_rect(rect);

    let shift = if animated {
        ((time * 0.25).sin() as f32) * rect.width() * 0.05
    } else {
        0.0
    };

    // Soft atmospheric bands
    let horizon_y = rect.top() + rect.height() * 0.56;
    clipped.circle_filled(
        Pos2::new(rect.center().x + shift, horizon_y - rect.height() * 0.14),
        rect.width() * 0.34,
        mid.gamma_multiply(0.45),
    );
    clipped.circle_filled(
        Pos2::new(rect.center().x - shift * 0.8, horizon_y - rect.height() * 0.08),
        rect.width() * 0.24,
        mid.gamma_multiply(0.65),
    );

    // Horizon ridge silhouettes
    let ridge_pts = vec![
        Pos2::new(rect.left(), rect.bottom()),
        Pos2::new(rect.left(), horizon_y + rect.height() * 0.06),
        Pos2::new(rect.left() + rect.width() * 0.22, horizon_y - rect.height() * 0.09),
        Pos2::new(rect.left() + rect.width() * 0.44, horizon_y + rect.height() * 0.03),
        Pos2::new(rect.left() + rect.width() * 0.68, horizon_y - rect.height() * 0.13),
        Pos2::new(rect.left() + rect.width() * 0.88, horizon_y + rect.height() * 0.01),
        Pos2::new(rect.right(), horizon_y - rect.height() * 0.05),
        Pos2::new(rect.right(), rect.bottom()),
    ];
    clipped.add(egui::Shape::convex_polygon(
        ridge_pts,
        bot.gamma_multiply(0.92),
        Stroke::NONE,
    ));

    // Bottom dark scrim for legible overlaid text
    let scrim = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + rect.height() * 0.52),
        rect.max,
    );
    clipped.rect_filled(scrim, CornerRadius::same(rounding), Color32::from_black_alpha(120));
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0, Color32::from_white_alpha(18)),
        egui::StrokeKind::Inside,
    );
}

pub fn page_header(ui: &mut Ui, title: &str, subtitle: &str, right_ui: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).color(TEXT).size(30.0).strong());
            ui.label(RichText::new(subtitle).color(SOFT_GRAY).size(13.5));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right_ui);
    });
    ui.add_space(6.0);
}

pub fn metric_card(ui: &mut Ui, title: &str, value: &str, sub: &str, sub_color: Color32) {
    card_frame().show(ui, |ui| {
        ui.set_min_width(140.0);
        ui.label(RichText::new(title).color(SOFT_GRAY).size(12.0));
        ui.add_space(2.0);
        ui.label(RichText::new(value).color(TEXT).size(24.0).strong());
        ui.label(RichText::new(sub).color(sub_color).size(11.5));
    });
}

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(MUTED_GRAY).size(11.5).strong());
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}

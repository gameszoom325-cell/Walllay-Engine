use egui::{
    Align2, Color32, CornerRadius, Frame, Margin, Pos2, Rect, Response, RichText, Sense, Stroke,
    Ui, Vec2,
};

use crate::theme::{
    ACCENT, ACTIVE_BLUE, BORDER, BORDER_SUBTLE, CARD, HOVER, ON_ACCENT, RADIUS_LG, RADIUS_MD,
    RADIUS_SM, SOFT_GRAY, SUCCESS, SUCCESS_BG, TEXT,
};

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .corner_radius(CornerRadius::same(RADIUS_LG))
        .inner_margin(Margin::same(16))
}

pub fn active_card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.5_f32, ACTIVE_BLUE))
        .corner_radius(CornerRadius::same(RADIUS_LG))
        .inner_margin(Margin::same(16))
}

pub fn primary_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(ON_ACCENT).size(13.0_f32).strong())
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(RADIUS_MD))
            .min_size(Vec2::new(0.0_f32, 34.0_f32)),
    )
}

pub fn accent_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(ACCENT).size(13.0_f32).strong())
            .fill(ACTIVE_BLUE)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(RADIUS_MD))
            .min_size(Vec2::new(0.0_f32, 36.0_f32)),
    )
}

pub fn secondary_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(TEXT).size(13.0_f32))
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(CornerRadius::same(RADIUS_MD))
            .min_size(Vec2::new(0.0_f32, 34.0_f32)),
    )
}

pub fn pill_tab(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let (fill, fg) = if selected {
        (ACTIVE_BLUE, ACCENT)
    } else {
        (Color32::TRANSPARENT, SOFT_GRAY)
    };
    ui.add(
        egui::Button::new(RichText::new(label).color(fg).size(12.5_f32).strong())
            .fill(fill)
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(RADIUS_SM))
            .min_size(Vec2::new(0.0_f32, 28.0_f32)),
    )
}

pub fn status_badge(ui: &mut Ui, label: &str, ok: bool) {
    let (bg, fg) = if ok {
        (SUCCESS_BG, SUCCESS)
    } else {
        (HOVER, SOFT_GRAY)
    };
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.35_f32)))
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(label).color(fg).size(11.0_f32).strong());
        });
}

pub fn tag_chip(ui: &mut Ui, label: &str) {
    Frame::new()
        .fill(HOVER)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(RADIUS_SM))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(label).color(SOFT_GRAY).size(11.5_f32));
        });
}

pub fn toggle_switch(ui: &mut Ui, on: &mut bool) -> Response {
    let desired = Vec2::new(40.0_f32, 22.0_f32);
    let (rect, mut response) = ui.allocate_exact_size(desired, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let bg = lerp_color(HOVER, ACTIVE_BLUE, t);
    ui.painter().rect_filled(rect, CornerRadius::same(11), bg);
    let knob_x = egui::lerp(rect.left() + 11.0_f32..=rect.right() - 11.0_f32, t);
    ui.painter()
        .circle_filled(Pos2::new(knob_x, rect.center().y), 8.0_f32, ACCENT);
    response
}

pub fn nav_item(ui: &mut Ui, icon: &str, label: &str, active: bool) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 38.0_f32), Sense::click());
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
        Pos2::new(rect.left() + 14.0_f32, rect.center().y),
        Align2::LEFT_CENTER,
        icon,
        egui::FontId::proportional(14.0_f32),
        fg,
    );
    painter.text(
        Pos2::new(rect.left() + 40.0_f32, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.5_f32),
        fg,
    );
    response
}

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
    let clipped = painter.with_clip_rect(rect);

    let shift = if animated {
        ((time * 0.28_f64).sin() as f32) * rect.width() * 0.045_f32
    } else {
        0.0_f32
    };

    let horizon_y = rect.top() + rect.height() * 0.56_f32;
    clipped.circle_filled(
        Pos2::new(rect.center().x + shift, horizon_y - rect.height() * 0.12_f32),
        rect.width() * 0.34_f32,
        mid.gamma_multiply(0.42_f32),
    );
    clipped.circle_filled(
        Pos2::new(
            rect.center().x - shift * 0.7_f32,
            horizon_y - rect.height() * 0.07_f32,
        ),
        rect.width() * 0.23_f32,
        mid.gamma_multiply(0.65_f32),
    );

    let ridge_pts = vec![
        Pos2::new(rect.left(), rect.bottom()),
        Pos2::new(rect.left(), horizon_y + rect.height() * 0.06_f32),
        Pos2::new(
            rect.left() + rect.width() * 0.22_f32,
            horizon_y - rect.height() * 0.09_f32,
        ),
        Pos2::new(
            rect.left() + rect.width() * 0.44_f32,
            horizon_y + rect.height() * 0.03_f32,
        ),
        Pos2::new(
            rect.left() + rect.width() * 0.68_f32,
            horizon_y - rect.height() * 0.13_f32,
        ),
        Pos2::new(
            rect.left() + rect.width() * 0.88_f32,
            horizon_y + rect.height() * 0.01_f32,
        ),
        Pos2::new(rect.right(), horizon_y - rect.height() * 0.05_f32),
        Pos2::new(rect.right(), rect.bottom()),
    ];
    clipped.add(egui::Shape::convex_polygon(
        ridge_pts,
        bot.gamma_multiply(0.94_f32),
        Stroke::NONE,
    ));

    let scrim = Rect::from_min_max(
        Pos2::new(rect.left(), rect.top() + rect.height() * 0.56_f32),
        rect.max,
    );
    clipped.rect_filled(scrim, cr, Color32::from_black_alpha(110));
    painter.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0_f32, Color32::from_white_alpha(18)),
        egui::StrokeKind::Inside,
    );
}

pub fn page_header(ui: &mut Ui, title: &str, subtitle: &str, right_ui: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).color(TEXT).size(26.0_f32).strong());
            ui.label(RichText::new(subtitle).color(SOFT_GRAY).size(13.0_f32));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right_ui);
    });
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0_f32, 1.0_f32);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}

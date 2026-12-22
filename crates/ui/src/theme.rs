use egui::{Color32, CornerRadius, Margin, Stroke, Visuals};

pub const BG: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0D);
pub const SURFACE: Color32 = Color32::from_rgb(0x11, 0x11, 0x13);
pub const CARD: Color32 = Color32::from_rgb(0x18, 0x18, 0x1B);
pub const CARD_ALT: Color32 = Color32::from_rgb(0x14, 0x14, 0x17);
pub const HOVER: Color32 = Color32::from_rgb(0x23, 0x23, 0x27);
pub const ACCENT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0D);
pub const TEXT: Color32 = Color32::from_rgb(0xF4, 0xF4, 0xF5);
pub const SOFT_GRAY: Color32 = Color32::from_rgb(0xA1, 0xA1, 0xAA);
pub const MUTED_GRAY: Color32 = Color32::from_rgb(0x71, 0x71, 0x7A);
pub const ACTIVE_BLUE: Color32 = Color32::from_rgb(0x25, 0x63, 0xEB);
pub const BORDER: Color32 = Color32::from_rgb(0x27, 0x27, 0x2A);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x22);
pub const SUCCESS: Color32 = Color32::from_rgb(0x22, 0xC5, 0x5E);
pub const SUCCESS_BG: Color32 = Color32::from_rgb(0x0A, 0x29, 0x16);

pub const SIDEBAR_WIDTH: f32 = 220.0_f32;
pub const RADIUS_SM: u8 = 6;
pub const RADIUS_MD: u8 = 8;
pub const RADIUS_LG: u8 = 12;

pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.window_fill = BG;
    visuals.panel_fill = BG;
    visuals.faint_bg_color = SURFACE;
    visuals.extreme_bg_color = BG;
    visuals.override_text_color = Some(TEXT);
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER);

    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.weak_bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.widgets.inactive.bg_fill = CARD_ALT;
    visuals.widgets.inactive.weak_bg_fill = CARD_ALT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.widgets.hovered.bg_fill = HOVER;
    visuals.widgets.hovered.weak_bg_fill = HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(0x3F, 0x3F, 0x46));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.widgets.active.bg_fill = ACTIVE_BLUE;
    visuals.widgets.active.weak_bg_fill = ACTIVE_BLUE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACTIVE_BLUE);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.active.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.selection.bg_fill = ACTIVE_BLUE;
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0_f32, 10.0_f32);
    style.spacing.button_padding = egui::vec2(14.0_f32, 8.0_f32);
    style.spacing.window_margin = Margin::same(0);
    style.spacing.slider_width = 200.0_f32;
    ctx.set_style(style);
}

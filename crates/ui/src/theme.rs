use egui::{Color32, CornerRadius, Margin, Stroke, Visuals};

// Exact design tokens extracted from stitch_anima_studio_interface_design
pub const BG: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0D);
pub const SURFACE: Color32 = Color32::from_rgb(0x12, 0x12, 0x14);
pub const CARD: Color32 = Color32::from_rgb(0x18, 0x18, 0x1B);
pub const HOVER: Color32 = Color32::from_rgb(0x24, 0x24, 0x28);
pub const ACCENT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0D);
pub const TEXT: Color32 = Color32::from_rgb(0xF4, 0xF4, 0xF5);
pub const SOFT_GRAY: Color32 = Color32::from_rgb(0xA1, 0xA1, 0xAA);
pub const MUTED_GRAY: Color32 = Color32::from_rgb(0x71, 0x71, 0x7A);
pub const ACTIVE_BLUE: Color32 = Color32::from_rgb(0x25, 0x63, 0xEB);
pub const ACTIVE_BLUE_TINT: Color32 = Color32::from_rgb(0x17, 0x25, 0x54);
pub const BORDER: Color32 = Color32::from_rgb(0x27, 0x27, 0x2A);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x1F, 0x1F, 0x23);
pub const SUCCESS: Color32 = Color32::from_rgb(0x22, 0xC5, 0x5E);
pub const SUCCESS_BG: Color32 = Color32::from_rgb(0x0A, 0x29, 0x16);
pub const WARNING: Color32 = Color32::from_rgb(0xF5, 0x9E, 0x0B);
pub const ERROR: Color32 = Color32::from_rgb(0xEF, 0x44, 0x44);

pub const SIDEBAR_WIDTH: f32 = 236.0;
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
    visuals.window_stroke = Stroke::new(1.0, BORDER);

    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.weak_bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.widgets.inactive.bg_fill = CARD;
    visuals.widgets.inactive.weak_bg_fill = CARD;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.widgets.hovered.bg_fill = HOVER;
    visuals.widgets.hovered.weak_bg_fill = HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x3F, 0x3F, 0x46));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.widgets.active.bg_fill = ACTIVE_BLUE;
    visuals.widgets.active.weak_bg_fill = ACTIVE_BLUE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACTIVE_BLUE);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.corner_radius = CornerRadius::same(RADIUS_MD);

    visuals.selection.bg_fill = ACTIVE_BLUE;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.window_margin = Margin::same(0);
    style.spacing.slider_width = 220.0;
    ctx.set_style(style);
}

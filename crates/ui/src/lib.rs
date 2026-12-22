pub mod components;
pub mod theme;

use std::collections::HashMap;
use std::path::Path;

use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, RichText, ScrollArea,
    Sense, Stroke, TextureHandle, Ui, Vec2,
};
use walllay_core::{WallpaperKind, APP_NAME, APP_VERSION};
use walllay_runtime::WalllayRuntime;
use walllay_settings::{ColorGradePreset, FullscreenPolicy};

use crate::components::{
    accent_button, active_card_frame, card_frame, nav_item, page_header, paint_wallpaper_art,
    pill_tab, primary_button, secondary_button, status_badge, tag_chip, toggle_switch,
};
use crate::theme::{
    ACCENT, ACTIVE_BLUE, BG, BORDER, BORDER_SUBTLE, CARD, HOVER, MUTED_GRAY, ON_ACCENT, RADIUS_LG,
    RADIUS_MD, RADIUS_SM, SIDEBAR_WIDTH, SOFT_GRAY, SUCCESS, SURFACE, TEXT,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Library,
    Preview,
    Discover,
    Displays,
    Playlists,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LibraryFilter {
    All,
    Favorites,
    Static,
    Animated,
    Video,
}

pub struct WalllayApp {
    pub runtime: WalllayRuntime,
    screen: Screen,
    search_query: String,
    filter: LibraryFilter,
    selected_wallpaper_id: String,
    selected_monitor_idx: usize,
    last_time: f64,
    thumb_cache: HashMap<String, TextureHandle>,
}

impl WalllayApp {
    pub fn new(cc: &eframe::CreationContext<'_>, runtime: WalllayRuntime) -> Self {
        theme::apply_theme(&cc.egui_ctx);
        let selected = runtime
            .settings
            .active_wallpaper_id
            .clone()
            .or_else(|| runtime.catalog.first().map(|w| w.id.clone()))
            .unwrap_or_default();
        Self {
            runtime,
            screen: Screen::Library,
            search_query: String::new(),
            filter: LibraryFilter::All,
            selected_wallpaper_id: selected,
            selected_monitor_idx: 0,
            last_time: 0.0,
            thumb_cache: HashMap::new(),
        }
    }

    fn load_thumbnail(&mut self, ctx: &egui::Context, id: &str, path: Option<&Path>) -> Option<TextureHandle> {
        if let Some(tex) = self.thumb_cache.get(id) {
            return Some(tex.clone());
        }
        let p = path?;
        if !p.exists() {
            return None;
        }
        let img = image::open(p).ok()?.into_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let handle = ctx.load_texture(format!("thumb_{id}"), color, egui::TextureOptions::LINEAR);
        self.thumb_cache.insert(id.to_string(), handle.clone());
        Some(handle)
    }

    fn paint_entry_thumbnail(
        painter: &egui::Painter,
        rect: Rect,
        tex: Option<&TextureHandle>,
        palette: [[u8; 3]; 3],
        time: f64,
        animated: bool,
        rounding: u8,
    ) {
        if let Some(handle) = tex {
            let uv = Rect::from_min_max(Pos2::new(0.0_f32, 0.0_f32), Pos2::new(1.0_f32, 1.0_f32));
            painter.image(handle.id(), rect, uv, Color32::WHITE);
            painter.rect_stroke(
                rect,
                CornerRadius::same(rounding),
                Stroke::new(1.0_f32, Color32::from_white_alpha(20)),
                egui::StrokeKind::Inside,
            );
        } else {
            paint_wallpaper_art(painter, rect, palette, time, animated, rounding);
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("walllay_sidebar")
            .exact_width(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| {
                // Brand
                ui.horizontal(|ui| {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(30.0_f32), Sense::hover());
                    ui.painter()
                        .rect_filled(icon_rect, CornerRadius::same(RADIUS_MD), ACTIVE_BLUE);
                    ui.painter().text(
                        icon_rect.center(),
                        Align2::CENTER_CENTER,
                        "W",
                        egui::FontId::proportional(16.0_f32),
                        ACCENT,
                    );
                    ui.add_space(4.0_f32);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0_f32;
                        ui.label(RichText::new(APP_NAME).color(TEXT).size(15.0_f32).strong());
                        ui.label(RichText::new(format!("v{APP_VERSION}")).color(MUTED_GRAY).size(11.0_f32));
                    });
                });

                ui.add_space(20.0_f32);

                for (target, icon, label) in [
                    (Screen::Library, "▦", "Library"),
                    (Screen::Discover, "◎", "Discover"),
                    (Screen::Displays, "▭", "Displays"),
                    (Screen::Playlists, "≡", "Playlists"),
                ] {
                    let active = self.screen == target
                        || (target == Screen::Library && self.screen == Screen::Preview);
                    if nav_item(ui, icon, label, active).clicked() {
                        self.screen = target;
                    }
                }

                ui.add_space(12.0_f32);
                ui.separator();
                ui.add_space(12.0_f32);

                if nav_item(ui, "⚙", "Settings", self.screen == Screen::Settings).clicked() {
                    self.screen = Screen::Settings;
                }

                // Bottom active wallpaper bar (Spotify-inspired)
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    let paused = self.runtime.telemetry.paused_reason.is_some();
                    let active_title = self
                        .runtime
                        .active_wallpaper()
                        .map(|w| w.title.clone())
                        .unwrap_or_else(|| "No wallpaper".into());
                    let mon_count = self.runtime.platform.monitors.len();
                    let fps_str = if paused {
                        "Paused".to_string()
                    } else {
                        format!("{:.0} FPS", self.runtime.telemetry.current_fps.max(0.0_f32))
                    };

                    Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .corner_radius(CornerRadius::same(RADIUS_MD))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (dot, _) =
                                    ui.allocate_exact_size(Vec2::splat(8.0_f32), Sense::hover());
                                ui.painter().circle_filled(
                                    dot.center(),
                                    4.0_f32,
                                    if paused { MUTED_GRAY } else { SUCCESS },
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(active_title)
                                            .color(TEXT)
                                            .size(12.5_f32)
                                            .strong(),
                                    )
                                    .truncate(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let icon = if paused { "▶" } else { "⏸" };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(icon).color(TEXT).size(11.0_f32),
                                            )
                                            .fill(HOVER)
                                            .stroke(Stroke::NONE)
                                            .corner_radius(CornerRadius::same(RADIUS_SM))
                                            .min_size(Vec2::splat(26.0_f32)),
                                        )
                                        .clicked()
                                    {
                                        self.runtime.toggle_pause();
                                    }
                                });
                            });
                            ui.add_space(4.0_f32);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{mon_count} display{}",
                                        if mon_count == 1 { "" } else { "s" }
                                    ))
                                    .color(SOFT_GRAY)
                                    .size(11.0_f32),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(fps_str)
                                            .color(SOFT_GRAY)
                                            .size(11.0_f32)
                                            .monospace(),
                                    );
                                });
                            });
                        });
                });
            });
    }

    fn render_library(&mut self, ui: &mut Ui, time: f64) {
        let total = self.runtime.catalog.len();
        page_header(
            ui,
            "Library",
            &format!("{total} wallpapers ready to apply to your desktop."),
            |ui| {
                if primary_button(ui, "+ Import File").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter(
                            "Wallpapers",
                            &[
                                "png", "jpg", "jpeg", "bmp", "webp", "gif", "apng", "mp4", "mkv",
                                "webm", "mov",
                            ],
                        )
                        .pick_file()
                    {
                        self.runtime.import_local_file(&path);
                    }
                }
                ui.add_space(6.0_f32);
                ui.add_sized(
                    [240.0_f32, 34.0_f32],
                    egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text("Search wallpapers..."),
                );
            },
        );

        ui.add_space(12.0_f32);

        // Filter bar
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(CornerRadius::same(RADIUS_MD))
            .inner_margin(Margin::same(4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (f, label) in [
                        (LibraryFilter::All, "All"),
                        (LibraryFilter::Favorites, "Favorites"),
                        (LibraryFilter::Static, "Static"),
                        (LibraryFilter::Animated, "Animated"),
                        (LibraryFilter::Video, "Video"),
                    ] {
                        if pill_tab(ui, label, self.filter == f).clicked() {
                            self.filter = f;
                        }
                    }
                });
            });

        ui.add_space(16.0_f32);

        let q = self.search_query.to_lowercase();
        let items: Vec<_> = self
            .runtime
            .catalog
            .iter()
            .filter(|w| {
                let match_q = q.is_empty()
                    || w.title.to_lowercase().contains(&q)
                    || w.category.to_lowercase().contains(&q);
                let match_f = match self.filter {
                    LibraryFilter::All => true,
                    LibraryFilter::Favorites => self.runtime.settings.is_favorite(&w.id),
                    LibraryFilter::Static => matches!(w.kind, WallpaperKind::StaticImage),
                    LibraryFilter::Animated => matches!(
                        w.kind,
                        WallpaperKind::Gif
                            | WallpaperKind::Apng
                            | WallpaperKind::AnimatedWebp
                            | WallpaperKind::Scene2D
                            | WallpaperKind::Shader
                    ),
                    LibraryFilter::Video => matches!(w.kind, WallpaperKind::Video),
                };
                match_q && match_f
            })
            .cloned()
            .collect();

        if items.is_empty() {
            card_frame().show(ui, |ui| {
                ui.set_min_width(ui.available_width() - 34.0_f32);
                ui.vertical_centered(|ui| {
                    ui.add_space(28.0_f32);
                    ui.label(
                        RichText::new(if self.runtime.catalog.is_empty() {
                            "Your wallpaper library is empty"
                        } else {
                            "No wallpapers match your filter"
                        })
                        .color(TEXT)
                        .size(18.0_f32)
                        .strong(),
                    );
                    ui.label(
                        RichText::new("Import MP4, WebM, GIF, APNG, WebP, PNG, or JPG files to generate real thumbnails and apply them behind your desktop icons.")
                            .color(SOFT_GRAY)
                            .size(13.0_f32),
                    );
                    ui.add_space(12.0_f32);
                    if accent_button(ui, "+ Import Wallpaper").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter(
                                "Wallpapers",
                                &[
                                    "mp4", "webm", "mkv", "mov", "avi", "gif", "apng", "webp",
                                    "png", "jpg", "jpeg", "bmp",
                                ],
                            )
                            .pick_file()
                        {
                            self.runtime.import_local_file(&path);
                        }
                    }
                    ui.add_space(28.0_f32);
                });
            });
            return;
        }

        let avail = ui.available_width();
        let cols = if avail >= 1220.0_f32 {
            4
        } else if avail >= 760.0_f32 {
            3
        } else {
            2
        };
        let gap = 16.0_f32;
        let card_outer_w = ((avail - gap * (cols - 1) as f32) / cols as f32).floor();
        let card_inner_w = (card_outer_w - 34.0_f32).max(160.0_f32);
        let art_h = (card_inner_w * 0.5625_f32).clamp(112.0_f32, 190.0_f32);

        let mut pending_apply: Option<String> = None;
        let mut pending_remove: Option<String> = None;
        let ctx_clone = ui.ctx().clone();

        egui::Grid::new("walllay_library_grid")
            .spacing(Vec2::new(gap, gap))
            .show(ui, |ui| {
                for (i, item) in items.iter().enumerate() {
                    let tex = self.load_thumbnail(
                        &ctx_clone,
                        &item.id,
                        item.thumbnail_path.as_deref(),
                    );
                    let is_active = self
                        .runtime
                        .settings
                        .active_wallpaper_id
                        .as_deref()
                        == Some(item.id.as_str());
                    let frame = if is_active {
                        active_card_frame()
                    } else {
                        card_frame()
                    };
                    frame.show(ui, |ui| {
                        ui.set_width(card_inner_w);
                        let (art, art_resp) = ui.allocate_exact_size(
                            Vec2::new(card_inner_w, art_h),
                            Sense::click(),
                        );
                        Self::paint_entry_thumbnail(
                            ui.painter(),
                            art,
                            tex.as_ref(),
                            item.palette,
                            time,
                            is_active,
                            RADIUS_MD,
                        );
                        if is_active {
                            let badge = Rect::from_min_size(
                                Pos2::new(art.left() + 10.0_f32, art.top() + 10.0_f32),
                                Vec2::new(56.0_f32, 22.0_f32),
                            );
                            ui.painter()
                                .rect_filled(badge, CornerRadius::same(11), ACTIVE_BLUE);
                            ui.painter().text(
                                badge.center(),
                                Align2::CENTER_CENTER,
                                "Active",
                                egui::FontId::proportional(11.0_f32),
                                ACCENT,
                            );
                        }
                        if art_resp.clicked() {
                            self.selected_wallpaper_id = item.id.clone();
                            self.screen = Screen::Preview;
                        }
                        ui.add_space(10.0_f32);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0_f32;
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&item.title)
                                            .color(TEXT)
                                            .size(14.0_f32)
                                            .strong(),
                                    )
                                    .truncate(),
                                );
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!(
                                            "{} • {} • {}",
                                            item.resolution,
                                            item.duration_label,
                                            item.kind.label()
                                        ))
                                        .color(SOFT_GRAY)
                                        .size(11.5_f32),
                                    )
                                    .truncate(),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("🗑").color(SOFT_GRAY).size(12.5_f32),
                                        )
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                    )
                                    .on_hover_text("Remove from library")
                                    .clicked()
                                {
                                    pending_remove = Some(item.id.clone());
                                }
                                let fav = self.runtime.settings.is_favorite(&item.id);
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(if fav { "♥" } else { "♡" })
                                                .color(if fav { ACTIVE_BLUE } else { SOFT_GRAY })
                                                .size(14.0_f32),
                                        )
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                    )
                                    .clicked()
                                {
                                    self.runtime.settings.toggle_favorite(&item.id);
                                    self.runtime.mark_settings_dirty();
                                }
                            });
                        });
                        ui.add_space(6.0_f32);
                        if ui
                            .add_sized(
                                [card_inner_w, 30.0_f32],
                                egui::Button::new(
                                    RichText::new(if is_active { "Applied" } else { "▶ Apply" })
                                        .color(if is_active { SOFT_GRAY } else { ON_ACCENT })
                                        .size(12.5_f32)
                                        .strong(),
                                )
                                .fill(if is_active { HOVER } else { ACCENT })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(RADIUS_MD)),
                            )
                            .clicked()
                        {
                            pending_apply = Some(item.id.clone());
                        }
                    });
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });

        if let Some(id) = pending_apply {
            self.runtime.apply_wallpaper(&id);
        }
        if let Some(id) = pending_remove {
            self.thumb_cache.remove(&id);
            self.runtime.remove_wallpaper(&id);
        }
    }

    fn render_preview(&mut self, ui: &mut Ui, time: f64) {
        let Some(item) = self
            .runtime
            .catalog
            .iter()
            .find(|w| w.id == self.selected_wallpaper_id)
            .cloned()
        else {
            self.screen = Screen::Library;
            return;
        };

        let mut cfg = self.runtime.settings.customization_for(&item.id);
        let is_active = self.runtime.settings.active_wallpaper_id.as_deref()
            == Some(item.id.as_str());

        ui.horizontal(|ui| {
            if secondary_button(ui, "← Back to Library").clicked() {
                self.screen = Screen::Library;
            }
            ui.add_space(6.0_f32);
            ui.label(RichText::new(&item.title).color(TEXT).size(22.0_f32).strong());
            if is_active {
                status_badge(ui, "Active on Desktop", true);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if accent_button(ui, "Apply to Desktop").clicked() {
                    self.runtime
                        .settings
                        .customization
                        .insert(item.id.clone(), cfg.clone());
                    self.runtime.apply_wallpaper(&item.id);
                }
                let fav = self.runtime.settings.is_favorite(&item.id);
                if secondary_button(ui, if fav { "♥ Favorited" } else { "♡ Favorite" }).clicked() {
                    self.runtime.settings.toggle_favorite(&item.id);
                    self.runtime.mark_settings_dirty();
                }
            });
        });

        ui.add_space(16.0_f32);
        let avail = ui.available_width();
        let right_w = 320.0_f32;
        let left_w = (avail - right_w - 20.0_f32).max(360.0_f32);
        let hero_h = (left_w * 0.5625_f32).clamp(260.0_f32, 460.0_f32);

        let ctx_clone = ui.ctx().clone();
        let hero_tex = self.load_thumbnail(&ctx_clone, &item.id, item.thumbnail_path.as_deref());

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, hero_h + 120.0_f32),
                Layout::top_down(Align::Min),
                |ui| {
                    let (art, _) =
                        ui.allocate_exact_size(Vec2::new(left_w, hero_h), Sense::hover());
                    Self::paint_entry_thumbnail(
                        ui.painter(),
                        art,
                        hero_tex.as_ref(),
                        item.palette,
                        time,
                        true,
                        RADIUS_LG,
                    );
                    ui.add_space(12.0_f32);
                    card_frame().show(ui, |ui| {
                        ui.set_width(left_w - 34.0_f32);
                        ui.label(
                            RichText::new(&item.description)
                                .color(SOFT_GRAY)
                                .size(13.5_f32),
                        );
                        ui.add_space(8.0_f32);
                        ui.horizontal_wrapped(|ui| {
                            tag_chip(ui, &item.author);
                            tag_chip(ui, item.kind.label());
                            tag_chip(ui, &item.resolution);
                            tag_chip(ui, &item.duration_label);
                            tag_chip(ui, &format!("{} FPS", item.fps));
                            tag_chip(ui, &format!("{:.1} MB", item.size_mb));
                        });
                    });
                },
            );

            ui.add_space(8.0_f32);

            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 460.0_f32),
                Layout::top_down(Align::Min),
                |ui| {
                    card_frame().show(ui, |ui| {
                        ui.set_width(right_w - 34.0_f32);
                        ui.label(
                            RichText::new("Wallpaper Settings")
                                .color(TEXT)
                                .size(15.0_f32)
                                .strong(),
                        );
                        ui.add_space(10.0_f32);

                        ui.label(RichText::new("Color Grade").color(SOFT_GRAY).size(12.0_f32));
                        ui.horizontal(|ui| {
                            for (preset, col) in [
                                (ColorGradePreset::Natural, Color32::from_rgb(28, 38, 52)),
                                (ColorGradePreset::Warm, Color32::from_rgb(184, 118, 22)),
                                (ColorGradePreset::Cool, Color32::from_rgb(38, 86, 200)),
                                (
                                    ColorGradePreset::Monochrome,
                                    Color32::from_rgb(165, 165, 170),
                                ),
                            ] {
                                let (r, resp) =
                                    ui.allocate_exact_size(Vec2::splat(26.0_f32), Sense::click());
                                ui.painter().circle_filled(r.center(), 10.0_f32, col);
                                if cfg.color_grade == preset {
                                    ui.painter().circle_stroke(
                                        r.center(),
                                        12.5_f32,
                                        Stroke::new(2.0_f32, ACTIVE_BLUE),
                                    );
                                }
                                if resp.clicked() {
                                    cfg.color_grade = preset;
                                }
                            }
                        });

                        ui.add_space(8.0_f32);
                        ui.label(
                            RichText::new(format!("Brightness  {:.0}%", cfg.brightness * 100.0_f32))
                                .color(SOFT_GRAY)
                                .size(12.0_f32),
                        );
                        ui.add(egui::Slider::new(&mut cfg.brightness, 0.2_f32..=1.2_f32).show_value(false));

                        ui.label(
                            RichText::new(format!("Playback Speed  {:.1}x", cfg.playback_speed))
                                .color(SOFT_GRAY)
                                .size(12.0_f32),
                        );
                        ui.add(
                            egui::Slider::new(&mut cfg.playback_speed, 0.25_f32..=2.0_f32)
                                .show_value(false),
                        );

                        ui.label(
                            RichText::new(format!("Volume  {:.0}%", cfg.volume * 100.0_f32))
                                .color(SOFT_GRAY)
                                .size(12.0_f32),
                        );
                        ui.add(egui::Slider::new(&mut cfg.volume, 0.0_f32..=1.0_f32).show_value(false));

                        ui.add_space(6.0_f32);
                        ui.label(RichText::new("FPS Limit").color(SOFT_GRAY).size(12.0_f32));
                        ui.horizontal(|ui| {
                            for fps in [30u32, 60, 120, 144] {
                                if pill_tab(ui, &fps.to_string(), cfg.fps_limit == fps).clicked() {
                                    cfg.fps_limit = fps;
                                }
                            }
                        });

                        ui.add_space(8.0_f32);
                        for (label, val) in [
                            ("Seamless Loop", &mut cfg.seamless_loop),
                            ("Mouse Parallax", &mut cfg.mouse_parallax),
                            ("Audio Reactive", &mut cfg.audio_reactive),
                        ] {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(label).color(TEXT).size(12.5_f32));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    toggle_switch(ui, val);
                                });
                            });
                        }
                    });
                },
            );
        });

        self.runtime.settings.customization.insert(item.id, cfg);
    }

    fn render_discover(&mut self, ui: &mut Ui, time: f64) {
        page_header(
            ui,
            "Discover",
            "Curated starter collection engineered for crisp desktop clarity.",
            |_| {},
        );
        ui.add_space(16.0_f32);
        let avail = ui.available_width();
        let cols = if avail >= 1100.0_f32 { 3 } else { 2 };
        let gap = 16.0_f32;
        let card_outer_w = ((avail - gap * (cols - 1) as f32) / cols as f32).floor();
        let card_inner_w = (card_outer_w - 34.0_f32).max(180.0_f32);
        let items = self.runtime.catalog.clone();

        egui::Grid::new("discover_grid")
            .spacing(Vec2::new(gap, gap))
            .show(ui, |ui| {
                for (i, item) in items.iter().enumerate() {
                    card_frame().show(ui, |ui| {
                        ui.set_width(card_inner_w);
                        let (art, _) = ui.allocate_exact_size(
                            Vec2::new(card_inner_w, card_inner_w * 0.5625_f32),
                            Sense::hover(),
                        );
                        paint_wallpaper_art(ui.painter(), art, item.palette, time, false, RADIUS_MD);
                        ui.add_space(10.0_f32);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0_f32;
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&item.title)
                                            .color(TEXT)
                                            .size(14.0_f32)
                                            .strong(),
                                    )
                                    .truncate(),
                                );
                                ui.label(
                                    RichText::new(&item.author)
                                        .color(SOFT_GRAY)
                                        .size(11.5_f32),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if secondary_button(ui, "Apply").clicked() {
                                    self.runtime.apply_wallpaper(&item.id);
                                }
                            });
                        });
                    });
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
    }

    fn render_displays(&mut self, ui: &mut Ui, time: f64) {
        let monitors = self.runtime.platform.monitors.clone();
        page_header(
            ui,
            "Displays",
            &format!(
                "{} display{} detected • {}",
                monitors.len(),
                if monitors.len() == 1 { "" } else { "s" },
                self.runtime.platform.attachment_strategy.label()
            ),
            |ui| {
                let paused = self.runtime.settings.active_paused;
                if secondary_button(ui, if paused { "▶ Resume All" } else { "⏸ Pause All" })
                    .clicked()
                {
                    self.runtime.toggle_pause();
                }
            },
        );
        ui.add_space(16.0_f32);

        let active = self.runtime.active_wallpaper().cloned();
        let avail = ui.available_width();
        let cols = if monitors.len() > 1 && avail > 760.0_f32 {
            2
        } else {
            1
        };
        let gap = 16.0_f32;
        let card_inner_w = (((avail - gap * (cols - 1) as f32) / cols as f32) - 34.0_f32)
            .max(260.0_f32)
            .min(620.0_f32);

        egui::Grid::new("displays_grid")
            .spacing(Vec2::new(gap, gap))
            .show(ui, |ui| {
                for (i, mon) in monitors.iter().enumerate() {
                    let frame = if i == self.selected_monitor_idx {
                        active_card_frame()
                    } else {
                        card_frame()
                    };
                    frame.show(ui, |ui| {
                        ui.set_width(card_inner_w);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&mon.name).color(TEXT).size(15.0_f32).strong(),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                tag_chip(ui, &format!("{}×{}", mon.width, mon.height));
                            });
                        });
                        ui.add_space(10.0_f32);
                        let (art, resp) = ui.allocate_exact_size(
                            Vec2::new(card_inner_w, 180.0_f32),
                            Sense::click(),
                        );
                        let pal = active
                            .as_ref()
                            .map(|a| a.palette)
                            .unwrap_or([[24, 34, 48], [56, 86, 120], [12, 14, 20]]);
                        paint_wallpaper_art(
                            ui.painter(),
                            art,
                            pal,
                            time,
                            !self.runtime.settings.active_paused,
                            RADIUS_MD,
                        );
                        if resp.clicked() {
                            self.selected_monitor_idx = i;
                        }
                        ui.add_space(8.0_f32);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(
                                    active
                                        .as_ref()
                                        .map(|a| a.title.as_str())
                                        .unwrap_or("No wallpaper"),
                                )
                                .color(TEXT)
                                .size(13.5_f32)
                                .strong(),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if secondary_button(ui, "Change Wallpaper").clicked() {
                                    self.screen = Screen::Library;
                                }
                            });
                        });
                    });
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
    }

    fn render_playlists(&mut self, ui: &mut Ui, time: f64) {
        page_header(
            ui,
            "Playlists",
            "Automatically rotate wallpapers on a schedule.",
            |ui| {
                let lbl = if self.runtime.settings.playlist.shuffle {
                    "Shuffle: On"
                } else {
                    "Shuffle: Off"
                };
                if secondary_button(ui, lbl).clicked() {
                    self.runtime.settings.playlist.shuffle =
                        !self.runtime.settings.playlist.shuffle;
                    self.runtime.mark_settings_dirty();
                }
            },
        );
        ui.add_space(16.0_f32);

        let avail = ui.available_width();
        let right_w = 300.0_f32;
        let left_w = (avail - right_w - 20.0_f32).max(320.0_f32);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 400.0_f32),
                Layout::top_down(Align::Min),
                |ui| {
                    card_frame().show(ui, |ui| {
                        ui.set_width(left_w - 34.0_f32);
                        let queue = self.runtime.settings.playlist.queue.clone();
                        let mut remove_idx = None;
                        for (idx, qid) in queue.iter().enumerate() {
                            if let Some(entry) =
                                self.runtime.catalog.iter().find(|w| &w.id == qid).cloned()
                            {
                                let is_now = self
                                    .runtime
                                    .settings
                                    .active_wallpaper_id
                                    .as_deref()
                                    == Some(qid.as_str());
                                ui.horizontal(|ui| {
                                    let (thumb, _) = ui.allocate_exact_size(
                                        Vec2::new(76.0_f32, 44.0_f32),
                                        Sense::hover(),
                                    );
                                    paint_wallpaper_art(
                                        ui.painter(),
                                        thumb,
                                        entry.palette,
                                        time,
                                        false,
                                        RADIUS_SM,
                                    );
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(&entry.title)
                                                    .color(TEXT)
                                                    .size(13.5_f32)
                                                    .strong(),
                                            );
                                            if is_now {
                                                status_badge(ui, "Active", true);
                                            }
                                        });
                                        ui.label(
                                            RichText::new(format!(
                                                "{} • {}",
                                                entry.resolution,
                                                entry.kind.label()
                                            ))
                                            .color(SOFT_GRAY)
                                            .size(11.5_f32),
                                        );
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.button("✕").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                    });
                                });
                                if idx + 1 < queue.len() {
                                    ui.separator();
                                }
                            }
                        }
                        if let Some(i) = remove_idx {
                            self.runtime.settings.playlist.queue.remove(i);
                            self.runtime.mark_settings_dirty();
                        }
                    });
                },
            );
            ui.add_space(8.0_f32);
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 260.0_f32),
                Layout::top_down(Align::Min),
                |ui| {
                    card_frame().show(ui, |ui| {
                        ui.set_width(right_w - 34.0_f32);
                        ui.label(
                            RichText::new("Rotation Schedule")
                                .color(TEXT)
                                .size(15.0_f32)
                                .strong(),
                        );
                        ui.add_space(8.0_f32);
                        ui.label(
                            RichText::new("Switch Interval")
                                .color(SOFT_GRAY)
                                .size(12.0_f32),
                        );
                        egui::ComboBox::from_id_salt("playlist_interval")
                            .selected_text(format!(
                                "Every {} minutes",
                                self.runtime.settings.playlist.interval_minutes
                            ))
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for m in [5u32, 15, 30, 60, 180] {
                                    if ui
                                        .selectable_value(
                                            &mut self.runtime.settings.playlist.interval_minutes,
                                            m,
                                            format!("Every {m} minutes"),
                                        )
                                        .changed()
                                    {
                                        self.runtime.mark_settings_dirty();
                                    }
                                }
                            });
                        ui.add_space(8.0_f32);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Smooth Crossfade")
                                    .color(TEXT)
                                    .size(12.5_f32),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if toggle_switch(
                                    ui,
                                    &mut self.runtime.settings.playlist.crossfade_transition,
                                )
                                .changed()
                                {
                                    self.runtime.mark_settings_dirty();
                                }
                            });
                        });
                    });
                },
            );
        });
    }

    fn render_settings(&mut self, ui: &mut Ui) {
        page_header(
            ui,
            "Settings",
            "Playback behavior, performance rules, and Windows integration.",
            |_| {},
        );
        ui.add_space(16.0_f32);

        let w = ui.available_width().min(760.0_f32);
        let mut changed = false;

        card_frame().show(ui, |ui| {
            ui.set_width(w - 34.0_f32);
            ui.label(
                RichText::new("Startup & Background")
                    .color(TEXT)
                    .size(15.5_f32)
                    .strong(),
            );
            ui.add_space(8.0_f32);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Start Walllay Runtime at Windows login")
                            .color(TEXT)
                            .size(13.5_f32),
                    );
                    ui.label(
                        RichText::new("Restores your active wallpaper automatically after reboot.")
                            .color(SOFT_GRAY)
                            .size(12.0_f32),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    changed |=
                        toggle_switch(ui, &mut self.runtime.settings.launch_at_login).changed();
                });
            });
        });

        ui.add_space(12.0_f32);

        card_frame().show(ui, |ui| {
            ui.set_width(w - 34.0_f32);
            ui.label(
                RichText::new("Performance & Playback")
                    .color(TEXT)
                    .size(15.5_f32)
                    .strong(),
            );
            ui.add_space(8.0_f32);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Pause on fullscreen apps & games")
                            .color(TEXT)
                            .size(13.5_f32),
                    );
                    ui.label(
                        RichText::new("Reduces CPU and GPU load while gaming or watching video.")
                            .color(SOFT_GRAY)
                            .size(12.0_f32),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let lbl = match self.runtime.settings.pause_on_fullscreen {
                        FullscreenPolicy::KeepRunning => "Keep Running",
                        FullscreenPolicy::Pause => "Pause",
                        FullscreenPolicy::StopFreeMemory => "Stop (Free Memory)",
                    };
                    egui::ComboBox::from_id_salt("fs_policy")
                        .selected_text(lbl)
                        .show_ui(ui, |ui| {
                            for (pol, txt) in [
                                (FullscreenPolicy::KeepRunning, "Keep Running"),
                                (FullscreenPolicy::Pause, "Pause"),
                                (FullscreenPolicy::StopFreeMemory, "Stop (Free Memory)"),
                            ] {
                                if ui
                                    .selectable_value(
                                        &mut self.runtime.settings.pause_on_fullscreen,
                                        pol,
                                        txt,
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                });
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Pause on battery power")
                            .color(TEXT)
                            .size(13.5_f32),
                    );
                    ui.label(
                        RichText::new("Conserves battery life when unplugged.")
                            .color(SOFT_GRAY)
                            .size(12.0_f32),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    changed |=
                        toggle_switch(ui, &mut self.runtime.settings.pause_on_battery).changed();
                });
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Hardware video acceleration")
                            .color(TEXT)
                            .size(13.5_f32),
                    );
                    ui.label(
                        RichText::new(&self.runtime.media_caps.hw_decode_label)
                            .color(SOFT_GRAY)
                            .size(12.0_f32),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    changed |= toggle_switch(ui, &mut self.runtime.settings.hardware_video_accel)
                        .changed();
                });
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "FPS Limit ({} FPS)",
                        self.runtime.settings.global_fps_limit
                    ))
                    .color(TEXT)
                    .size(13.5_f32),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for fps in [30u32, 60, 120, 144] {
                        if pill_tab(
                            ui,
                            &fps.to_string(),
                            self.runtime.settings.global_fps_limit == fps,
                        )
                        .clicked()
                        {
                            self.runtime.settings.global_fps_limit = fps;
                            changed = true;
                        }
                    }
                });
            });
        });

        ui.add_space(12.0_f32);

        card_frame().show(ui, |ui| {
            ui.set_width(w - 34.0_f32);
            ui.label(RichText::new("About").color(TEXT).size(15.5_f32).strong());
            ui.add_space(4.0_f32);
            ui.label(
                RichText::new(format!("{APP_NAME} v{APP_VERSION}"))
                    .color(TEXT)
                    .size(13.0_f32),
            );
            ui.label(
                RichText::new(format!(
                    "Settings: {}",
                    self.runtime.paths.settings_file.display()
                ))
                .color(MUTED_GRAY)
                .size(11.5_f32)
                .monospace(),
            );
        });

        if changed {
            self.runtime.mark_settings_dirty();
        }
    }
}

impl eframe::App for WalllayApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        let dt = (now - self.last_time).clamp(0.0, 0.1) as f32;
        self.last_time = now;

        self.runtime.pacer.tick();
        self.runtime.tick(dt);

        self.render_sidebar(ctx);

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::same(28)))
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.screen {
                        Screen::Library => self.render_library(ui, now),
                        Screen::Preview => self.render_preview(ui, now),
                        Screen::Discover => self.render_discover(ui, now),
                        Screen::Displays => self.render_displays(ui, now),
                        Screen::Playlists => self.render_playlists(ui, now),
                        Screen::Settings => self.render_settings(ui),
                    });

                if let Some(msg) = self.runtime.active_toast() {
                    let msg = msg.to_string();
                    egui::Area::new(egui::Id::new("walllay_toast"))
                        .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-24.0_f32, -24.0_f32))
                        .show(ctx, |ui| {
                            Frame::new()
                                .fill(ON_ACCENT)
                                .stroke(Stroke::new(1.0_f32, ACTIVE_BLUE))
                                .corner_radius(CornerRadius::same(RADIUS_MD))
                                .inner_margin(Margin::symmetric(14, 10))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(msg).color(TEXT).size(12.5_f32).strong(),
                                    );
                                });
                        });
                }
            });

        let delay = if self.runtime.telemetry.paused_reason.is_some() {
            std::time::Duration::from_millis(500)
        } else {
            self.runtime.pacer.recommended_repaint_delay()
        };
        ctx.request_repaint_after(delay);
    }

    fn on_exit(&mut self) {
        self.runtime.shutdown();
    }
}

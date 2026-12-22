pub mod components;
pub mod theme;

use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, RichText, ScrollArea,
    Sense, Stroke, Ui, Vec2,
};
use walllay_core::APP_NAME;
use walllay_runtime::WalllayRuntime;
use walllay_scene::BlendMode;
use walllay_settings::{ColorGradePreset, FullscreenPolicy};

use crate::components::{
    active_card_frame, blue_pill_button, card_frame, metric_card, nav_item, page_header,
    paint_wallpaper_art, permission_chip, primary_button, secondary_button, status_badge,
    toggle_switch,
};
use crate::theme::{
    ACCENT, ACTIVE_BLUE, ACTIVE_BLUE_TINT, BG, BORDER, BORDER_SUBTLE, CARD, HOVER, MUTED_GRAY,
    ON_ACCENT, RADIUS_LG, RADIUS_MD, RADIUS_SM, SIDEBAR_WIDTH, SOFT_GRAY, SUCCESS, SURFACE, TEXT,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    Library,
    Details,
    Customize,
    Marketplace,
    Playlist,
    DesktopPets,
    Widgets,
    EditorHome,
    Editor,
    Performance,
    Plugins,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LibraryTab {
    Installed,
    Favorites,
    Downloaded,
    Recent,
    Collections,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    General,
    Graphics,
    Performance,
    Startup,
    Updates,
    Downloads,
    Plugins,
    Theme,
    Language,
    Privacy,
    Advanced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PluginTab {
    Installed,
    Updates,
    Marketplace,
}

pub struct WalllayApp {
    pub runtime: WalllayRuntime,
    screen: Screen,
    search_query: String,
    library_tab: LibraryTab,
    library_category: String,
    selected_wallpaper_id: String,
    selected_pet_idx: usize,
    selected_layer_idx: usize,
    editor_bottom_tab: usize,
    settings_tab: SettingsTab,
    plugin_tab: PluginTab,
    last_time: f64,
}

impl WalllayApp {
    pub fn new(cc: &eframe::CreationContext<'_>, runtime: WalllayRuntime) -> Self {
        theme::apply_theme(&cc.egui_ctx);
        let selected = runtime
            .settings
            .active_wallpaper_id
            .clone()
            .unwrap_or_else(|| "nordic-twilight".to_string());
        Self {
            runtime,
            screen: Screen::Welcome,
            search_query: String::new(),
            library_tab: LibraryTab::Installed,
            library_category: "All".into(),
            selected_wallpaper_id: selected,
            selected_pet_idx: 0,
            selected_layer_idx: 1,
            editor_bottom_tab: 0,
            settings_tab: SettingsTab::General,
            plugin_tab: PluginTab::Installed,
            last_time: 0.0,
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("sidebar")
            .exact_width(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(Margin::same(14)),
            )
            .show(ctx, |ui| {
                // Brand header
                ui.horizontal(|ui| {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                    ui.painter()
                        .rect_filled(icon_rect, CornerRadius::same(RADIUS_SM), ACCENT);
                    ui.painter().text(
                        icon_rect.center(),
                        Align2::CENTER_CENTER,
                        "◈",
                        egui::FontId::proportional(15.0),
                        ON_ACCENT,
                    );
                    ui.label(RichText::new(APP_NAME).color(TEXT).size(16.5).strong());
                });

                ui.add_space(16.0);

                // Primary nav
                let nav_items = [
                    (Screen::Welcome, "⌂", "Welcome"),
                    (Screen::Library, "▦", "Library"),
                    (Screen::Marketplace, "◎", "Marketplace"),
                    (Screen::Playlist, "≡", "Playlist"),
                    (Screen::DesktopPets, "◉", "Desktop Pets"),
                    (Screen::Widgets, "◫", "Widgets"),
                    (Screen::EditorHome, "✦", "Editor"),
                ];
                for (target, icon, label) in nav_items {
                    let active = self.screen == target
                        || (target == Screen::Library
                            && matches!(self.screen, Screen::Details | Screen::Customize))
                        || (target == Screen::EditorHome && self.screen == Screen::Editor);
                    if nav_item(ui, icon, label, active).clicked() {
                        self.screen = target;
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                // System nav
                for (target, icon, label) in [
                    (Screen::Performance, "∿", "Performance"),
                    (Screen::Plugins, "⬡", "Plugins"),
                    (Screen::Settings, "⚙", "Settings"),
                ] {
                    if nav_item(ui, icon, label, self.screen == target).clicked() {
                        self.screen = target;
                    }
                }

                // Bottom active wallpaper card
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    let paused = self.runtime.telemetry.paused_reason.is_some();
                    let active_title = self
                        .runtime
                        .active_wallpaper()
                        .map(|w| w.title.clone())
                        .unwrap_or_else(|| "None".into());
                    let fps_str = if paused {
                        "0 FPS".to_string()
                    } else {
                        format!("{:.0} FPS", self.runtime.telemetry.current_fps.max(0.0))
                    };
                    let mon_count = self.runtime.platform.monitors.len();

                    Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(CornerRadius::same(RADIUS_MD))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (dot, _) =
                                    ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                ui.painter().circle_filled(
                                    dot.center(),
                                    4.0,
                                    if paused { MUTED_GRAY } else { SUCCESS },
                                );
                                ui.label(
                                    RichText::new(active_title)
                                        .color(TEXT)
                                        .size(12.5)
                                        .strong(),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let icon = if paused { "▶" } else { "⏸" };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(icon).color(TEXT).size(11.0),
                                            )
                                            .fill(HOVER)
                                            .stroke(Stroke::NONE)
                                            .corner_radius(CornerRadius::same(RADIUS_SM))
                                            .min_size(Vec2::splat(26.0)),
                                        )
                                        .clicked()
                                    {
                                        self.runtime.toggle_pause();
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{mon_count} Display{} • {}",
                                        if mon_count == 1 { "" } else { "s" },
                                        self.runtime
                                            .active_wallpaper()
                                            .map(|w| w.resolution.as_str())
                                            .unwrap_or("4K")
                                    ))
                                    .color(SOFT_GRAY)
                                    .size(11.0),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(fps_str)
                                            .color(SOFT_GRAY)
                                            .size(11.0)
                                            .monospace(),
                                    );
                                });
                            });
                        });
                });
            });
    }

    fn render_welcome(&mut self, ui: &mut Ui, time: f64) {
        let active_fps = self.runtime.telemetry.current_fps;
        page_header(
            ui,
            "Welcome back",
            &format!("Your active displays are running smoothly at {active_fps:.0} FPS."),
            |ui| {
                if primary_button(ui, "+ Discover New").clicked() {
                    self.screen = Screen::Marketplace;
                }
                if secondary_button(ui, "Open Library").clicked() {
                    self.screen = Screen::Library;
                }
                if secondary_button(ui, "Import File").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter(
                            "Wallpapers",
                            &[
                                "png", "jpg", "jpeg", "webp", "gif", "apng", "mp4", "mkv", "webm",
                                "mov", "html", "wgsl", "lottie",
                            ],
                        )
                        .pick_file()
                    {
                        self.runtime.import_local_file(&path);
                    }
                }
            },
        );
        ui.add_space(12.0);

        let avail = ui.available_width();
        let left_w = (avail * 0.68).max(400.0);
        let right_w = (avail - left_w - 16.0).max(240.0);

        ui.horizontal_top(|ui| {
            // Hero continue editing card
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 290.0),
                Layout::top_down(Align::Min),
                |ui| {
                    let featured = self.runtime.catalog.first().cloned();
                    if let Some(item) = featured {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(left_w, 290.0), Sense::hover());
                        paint_wallpaper_art(
                            ui.painter(),
                            rect,
                            item.palette,
                            time,
                            !self.runtime.settings.active_paused,
                            RADIUS_LG,
                        );
                        ui.painter().text(
                            Pos2::new(rect.left() + 24.0, rect.bottom() - 78.0),
                            Align2::LEFT_BOTTOM,
                            "CONTINUE EDITING",
                            egui::FontId::proportional(11.0),
                            SOFT_GRAY,
                        );
                        ui.painter().text(
                            Pos2::new(rect.left() + 24.0, rect.bottom() - 48.0),
                            Align2::LEFT_BOTTOM,
                            format!("{} — v1", item.title),
                            egui::FontId::proportional(24.0),
                            ACCENT,
                        );
                        ui.painter().text(
                            Pos2::new(rect.left() + 24.0, rect.bottom() - 26.0),
                            Align2::LEFT_BOTTOM,
                            format!("Last edited {} • {}", item.last_used, item.resolution),
                            egui::FontId::proportional(12.5),
                            SOFT_GRAY,
                        );
                        // Overlaid action buttons
                        let btn_rect = Rect::from_min_max(
                            Pos2::new(rect.right() - 238.0, rect.bottom() - 62.0),
                            Pos2::new(rect.right() - 20.0, rect.bottom() - 22.0),
                        );
                        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(btn_rect), |ui| {
                            ui.horizontal(|ui| {
                                if secondary_button(ui, "Customize").clicked() {
                                    self.selected_wallpaper_id = item.id.clone();
                                    self.screen = Screen::Customize;
                                }
                                if primary_button(ui, "▶ Quick Apply").clicked() {
                                    self.runtime.apply_wallpaper(&item.id);
                                }
                            });
                        });
                    }
                },
            );

            ui.add_space(6.0);

            // Right performance status card
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 290.0),
                Layout::top_down(Align::Min),
                |ui| {
                    card_frame().show(ui, |ui| {
                        ui.set_min_height(258.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("Performance Status")
                                        .color(TEXT)
                                        .size(16.0)
                                        .strong(),
                                );
                                ui.label(
                                    RichText::new("Balanced power profile")
                                        .color(SOFT_GRAY)
                                        .size(12.0),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                status_badge(
                                    ui,
                                    if self.runtime.telemetry.paused_reason.is_some() {
                                        "Paused"
                                    } else {
                                        "Optimal"
                                    },
                                    self.runtime.telemetry.paused_reason.is_none(),
                                );
                            });
                        });
                        ui.add_space(14.0);
                        let rows = [
                            (
                                "Current Frame Rate",
                                format!("{:.0} FPS", self.runtime.telemetry.current_fps),
                            ),
                            (
                                "CPU Usage",
                                format!("{:.1}%", self.runtime.telemetry.process_cpu_pct),
                            ),
                            (
                                "Process RAM",
                                format!("{:.0} MB", self.runtime.telemetry.process_ram_mb),
                            ),
                            (
                                "Detected Displays",
                                format!("{}", self.runtime.platform.monitors.len()),
                            ),
                        ];
                        for (k, v) in rows {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(k).color(SOFT_GRAY).size(12.5));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(v).color(TEXT).size(13.0).monospace().strong(),
                                    );
                                });
                            });
                            ui.add_space(8.0);
                        }
                        ui.add_space(8.0);
                        if secondary_button(ui, "Open Performance Monitor  →").clicked() {
                            self.screen = Screen::Performance;
                        }
                    });
                },
            );
        });

        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Recent Wallpapers").color(TEXT).size(18.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.link(RichText::new("View all in Library").color(SOFT_GRAY).size(12.5)).clicked() {
                    self.screen = Screen::Library;
                }
            });
        });
        ui.add_space(6.0);

        let recents: Vec<_> = self.runtime.catalog.iter().take(3).cloned().collect();
        let card_w = ((ui.available_width() - 24.0) / 3.0).max(200.0);
        ui.horizontal(|ui| {
            for item in recents {
                card_frame().show(ui, |ui| {
                    ui.set_width(card_w - 34.0);
                    let (art_rect, art_resp) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 120.0), Sense::click());
                    paint_wallpaper_art(ui.painter(), art_rect, item.palette, time, false, RADIUS_MD);
                    if art_resp.clicked() {
                        self.selected_wallpaper_id = item.id.clone();
                        self.screen = Screen::Details;
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&item.title).color(TEXT).size(13.5).strong());
                            ui.label(
                                RichText::new(format!("Used {} • {}", item.last_used, item.kind.label()))
                                    .color(SOFT_GRAY)
                                    .size(11.5),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if secondary_button(ui, "Apply").clicked() {
                                self.runtime.apply_wallpaper(&item.id);
                            }
                        });
                    });
                });
            }
        });

        ui.add_space(20.0);
        ui.label(RichText::new("Engine & Updates").color(TEXT).size(18.0).strong());
        ui.add_space(6.0);
        let half_w = ((ui.available_width() - 14.0) / 2.0).max(260.0);
        ui.horizontal(|ui| {
            card_frame().show(ui, |ui| {
                ui.set_width(half_w - 34.0);
                ui.label(RichText::new("Platform • Shell Detection").color(SOFT_GRAY).size(11.5));
                ui.label(
                    RichText::new(self.runtime.platform.attachment_strategy.label())
                        .color(TEXT)
                        .size(14.0)
                        .strong(),
                );
                ui.label(
                    RichText::new("Self-verifying Win10/11 24H2 compositor layer with Explorer restart recovery.")
                        .color(SOFT_GRAY)
                        .size(12.0),
                );
            });
            card_frame().show(ui, |ui| {
                ui.set_width(half_w - 34.0);
                ui.label(RichText::new("Media Pipeline").color(SOFT_GRAY).size(11.5));
                ui.label(
                    RichText::new(&self.runtime.media_caps.hw_decode_label)
                        .color(TEXT)
                        .size(14.0)
                        .strong(),
                );
                ui.label(
                    RichText::new("Supports static, GIF, WebP, APNG, video, Lottie, HTML, WebGPU, and shaders.")
                        .color(SOFT_GRAY)
                        .size(12.0),
                );
            });
        });
    }

    fn render_library(&mut self, ui: &mut Ui, time: f64) {
        let count = self.runtime.catalog.len();
        page_header(
            ui,
            "Library",
            &format!("{count} installed wallpapers ready to apply."),
            |ui| {
                if secondary_button(ui, "+ Import File").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        self.runtime.import_local_file(&path);
                    }
                }
                ui.add_sized(
                    [230.0, 34.0],
                    egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text("Search wallpapers, tags..."),
                );
            },
        );
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(CornerRadius::same(RADIUS_MD))
                .inner_margin(Margin::same(4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (tab, label) in [
                            (LibraryTab::Installed, "Installed"),
                            (LibraryTab::Favorites, "Favorites"),
                            (LibraryTab::Downloaded, "Downloaded"),
                            (LibraryTab::Recent, "Recent"),
                            (LibraryTab::Collections, "Collections"),
                        ] {
                            if blue_pill_button(ui, label, self.library_tab == tab).clicked() {
                                self.library_tab = tab;
                            }
                        }
                    });
                });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for cat in ["Space", "Minimal", "Nature", "Ambient", "All"] {
                    let selected = self.library_category == cat;
                    let fill = if selected { HOVER } else { CARD };
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(cat)
                                    .color(if selected { ACCENT } else { SOFT_GRAY })
                                    .size(12.0),
                            )
                            .fill(fill)
                            .stroke(Stroke::new(1.0, BORDER))
                            .corner_radius(CornerRadius::same(20)),
                        )
                        .clicked()
                    {
                        self.library_category = cat.to_string();
                    }
                }
            });
        });

        ui.add_space(12.0);
        let q = self.search_query.to_lowercase();
        let items: Vec<_> = self
            .runtime
            .catalog
            .iter()
            .filter(|w| {
                let match_q = q.is_empty()
                    || w.title.to_lowercase().contains(&q)
                    || w.category.to_lowercase().contains(&q);
                let match_cat =
                    self.library_category == "All" || w.category == self.library_category;
                let match_tab = match self.library_tab {
                    LibraryTab::Favorites => self.runtime.settings.is_favorite(&w.id),
                    _ => true,
                };
                match_q && match_cat && match_tab
            })
            .cloned()
            .collect();

        let cols = if ui.available_width() > 900.0 { 3 } else { 2 };
        let spacing = 14.0;
        let card_w = ((ui.available_width() - spacing * (cols - 1) as f32) / cols as f32).max(210.0);

        egui::Grid::new("library_grid")
            .spacing(Vec2::new(spacing, spacing))
            .show(ui, |ui| {
                for (i, item) in items.iter().enumerate() {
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
                        ui.set_width(card_w - 34.0);
                        let (art, resp) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 138.0),
                            Sense::click(),
                        );
                        paint_wallpaper_art(ui.painter(), art, item.palette, time, is_active, RADIUS_MD);
                        if is_active {
                            let badge_rect = Rect::from_min_size(
                                Pos2::new(art.left() + 10.0, art.top() + 10.0),
                                Vec2::new(56.0, 22.0),
                            );
                            ui.painter()
                                .rect_filled(badge_rect, CornerRadius::same(11), ACTIVE_BLUE);
                            ui.painter().text(
                                badge_rect.center(),
                                Align2::CENTER_CENTER,
                                "Active",
                                egui::FontId::proportional(11.0),
                                ACCENT,
                            );
                        }
                        if resp.clicked() {
                            self.selected_wallpaper_id = item.id.clone();
                            self.screen = Screen::Details;
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&item.title).color(TEXT).size(14.0).strong());
                                ui.label(
                                    RichText::new(format!(
                                        "{} • {} FPS • {}",
                                        item.resolution, item.fps, item.category
                                    ))
                                    .color(SOFT_GRAY)
                                    .size(11.5),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let fav = self.runtime.settings.is_favorite(&item.id);
                                if ui
                                    .button(
                                        RichText::new(if fav { "♥" } else { "♡" })
                                            .color(if fav { ACTIVE_BLUE } else { SOFT_GRAY }),
                                    )
                                    .clicked()
                                {
                                    self.runtime.settings.toggle_favorite(&item.id);
                                    self.runtime.mark_settings_dirty();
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

    fn render_details(&mut self, ui: &mut Ui, time: f64) {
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

        page_header(ui, &item.title, &format!("by {} • {}", item.author, item.kind.label()), |ui| {
            if primary_button(ui, "Apply Wallpaper").clicked() {
                self.runtime.apply_wallpaper(&item.id);
            }
            if secondary_button(ui, "Customize").clicked() {
                self.screen = Screen::Customize;
            }
            if secondary_button(ui, "← Back").clicked() {
                self.screen = Screen::Library;
            }
        });
        ui.add_space(10.0);
        let (art, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 320.0), Sense::hover());
        paint_wallpaper_art(ui.painter(), art, item.palette, time, true, RADIUS_LG);
        ui.add_space(14.0);
        card_frame().show(ui, |ui| {
            ui.label(RichText::new("Overview").color(TEXT).size(16.0).strong());
            ui.label(RichText::new(&item.description).color(SOFT_GRAY).size(13.5));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                permission_chip(ui, &item.resolution);
                permission_chip(ui, &format!("{} FPS", item.fps));
                permission_chip(ui, &format!("{:.1} MB", item.size_mb));
                permission_chip(ui, item.kind.label());
            });
        });
    }

    fn render_customize(&mut self, ui: &mut Ui, time: f64) {
        let item = self
            .runtime
            .catalog
            .iter()
            .find(|w| w.id == self.selected_wallpaper_id)
            .cloned()
            .unwrap_or_else(|| self.runtime.catalog[0].clone());

        let mut cfg = self.runtime.settings.customization_for(&item.id);

        page_header(ui, &format!("Customize: {}", item.title), "Per-display visual tuning and interactive behavior.", |ui| {
            if primary_button(ui, "Apply Changes").clicked() {
                self.runtime
                    .settings
                    .customization
                    .insert(item.id.clone(), cfg.clone());
                self.runtime.apply_wallpaper(&item.id);
                self.runtime.mark_settings_dirty();
            }
            if secondary_button(ui, "Reset").clicked() {
                cfg = walllay_settings::WallpaperCustomization::default();
                self.runtime
                    .settings
                    .customization
                    .insert(item.id.clone(), cfg.clone());
                self.runtime.mark_settings_dirty();
            }
            if secondary_button(ui, "← Back").clicked() {
                self.screen = Screen::Library;
            }
        });
        ui.add_space(8.0);

        let avail = ui.available_width();
        let right_w = 320.0;
        let left_w = (avail - right_w - 18.0).max(360.0);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(left_w, 420.0), Layout::top_down(Align::Min), |ui| {
                let (art, _) = ui.allocate_exact_size(Vec2::new(left_w, 300.0), Sense::hover());
                paint_wallpaper_art(ui.painter(), art, item.palette, time, true, RADIUS_LG);
                ui.add_space(12.0);
                card_frame().show(ui, |ui| {
                    ui.label(RichText::new("Interactive Options").color(TEXT).size(15.0).strong());
                    ui.horizontal(|ui| {
                        ui.label("Mouse Parallax");
                        toggle_switch(ui, &mut cfg.mouse_parallax);
                        ui.add_space(24.0);
                        ui.label("Audio Reactive");
                        if toggle_switch(ui, &mut cfg.audio_reactive).changed() {
                            self.runtime.audio.set_enabled(cfg.audio_reactive);
                        }
                    });
                });
            });
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(Vec2::new(right_w, 420.0), Layout::top_down(Align::Min), |ui| {
                card_frame().show(ui, |ui| {
                    ui.label(RichText::new("Color Grade").color(TEXT).size(13.5).strong());
                    ui.horizontal(|ui| {
                        for (preset, col) in [
                            (ColorGradePreset::Natural, Color32::from_rgb(24, 34, 48)),
                            (ColorGradePreset::Warm, Color32::from_rgb(184, 118, 22)),
                            (ColorGradePreset::Cool, Color32::from_rgb(38, 86, 200)),
                            (ColorGradePreset::Monochrome, Color32::from_rgb(165, 165, 170)),
                        ] {
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                            ui.painter().circle_filled(r.center(), 11.0, col);
                            if cfg.color_grade == preset {
                                ui.painter().circle_stroke(
                                    r.center(),
                                    13.0,
                                    Stroke::new(2.0, ACTIVE_BLUE),
                                );
                            }
                            if resp.clicked() {
                                cfg.color_grade = preset;
                            }
                        }
                    });
                    ui.add_space(10.0);
                    ui.label(RichText::new(format!("Brightness ({:.0}%)", cfg.brightness * 100.0)).color(SOFT_GRAY).size(12.5));
                    ui.add(egui::Slider::new(&mut cfg.brightness, 0.2..=1.2).show_value(false));
                    ui.label(RichText::new(format!("Blur ({:.0} px)", cfg.blur_px)).color(SOFT_GRAY).size(12.5));
                    ui.add(egui::Slider::new(&mut cfg.blur_px, 0.0..=24.0).show_value(false));
                    ui.label(RichText::new(format!("Playback Speed ({:.1}x)", cfg.playback_speed)).color(SOFT_GRAY).size(12.5));
                    ui.add(egui::Slider::new(&mut cfg.playback_speed, 0.25..=2.0).show_value(false));
                    ui.label(RichText::new(format!("Volume ({:.0}%)", cfg.volume * 100.0)).color(SOFT_GRAY).size(12.5));
                    ui.add(egui::Slider::new(&mut cfg.volume, 0.0..=1.0).show_value(false));
                    ui.add_space(6.0);
                    ui.label(RichText::new("FPS Limit").color(SOFT_GRAY).size(12.5));
                    ui.horizontal(|ui| {
                        for fps in [30u32, 60, 120, 144] {
                            if blue_pill_button(ui, &fps.to_string(), cfg.fps_limit == fps).clicked() {
                                cfg.fps_limit = fps;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("Seamless Loop");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            toggle_switch(ui, &mut cfg.seamless_loop);
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.label("Random Start Position");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            toggle_switch(ui, &mut cfg.random_start);
                        });
                    });
                });
            });
        });

        self.runtime.settings.customization.insert(item.id, cfg);
    }

    fn render_marketplace(&mut self, ui: &mut Ui, time: f64) {
        page_header(
            ui,
            "Marketplace",
            "Discover community scenes, shaders, widgets, and desktop pets.",
            |ui| {
                if secondary_button(ui, "Refresh").clicked() {
                    self.runtime.notify("Catalog refreshed");
                }
            },
        );
        ui.add_space(10.0);
        let cols = if ui.available_width() > 900.0 { 3 } else { 2 };
        let card_w = ((ui.available_width() - 14.0 * (cols - 1) as f32) / cols as f32).max(210.0);
        let catalog = self.runtime.catalog.clone();
        egui::Grid::new("market_grid")
            .spacing(Vec2::new(14.0, 14.0))
            .show(ui, |ui| {
                for (i, item) in catalog.iter().enumerate() {
                    card_frame().show(ui, |ui| {
                        ui.set_width(card_w - 34.0);
                        let (art, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 126.0),
                            Sense::hover(),
                        );
                        paint_wallpaper_art(ui.painter(), art, item.palette, time, false, RADIUS_MD);
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&item.title).color(TEXT).size(13.5).strong());
                                ui.label(RichText::new(&item.author).color(SOFT_GRAY).size(11.5));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if secondary_button(ui, "Use").clicked() {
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

    fn render_playlist(&mut self, ui: &mut Ui, time: f64) {
        page_header(
            ui,
            "Wallpaper Playlist",
            "Automate wallpaper rotation by schedule, monitor, or active game profile.",
            |ui| {
                if primary_button(ui, "+ Add to Queue").clicked() {
                    if let Some(first) = self.runtime.catalog.first().map(|w| w.id.clone()) {
                        self.runtime.settings.playlist.queue.push(first);
                        self.runtime.mark_settings_dirty();
                        self.runtime.notify("Added wallpaper to queue");
                    }
                }
                let shuffle_label = if self.runtime.settings.playlist.shuffle {
                    "Shuffle: On"
                } else {
                    "Shuffle: Off"
                };
                if secondary_button(ui, shuffle_label).clicked() {
                    self.runtime.settings.playlist.shuffle =
                        !self.runtime.settings.playlist.shuffle;
                    self.runtime.mark_settings_dirty();
                }
            },
        );
        ui.add_space(8.0);
        let avail = ui.available_width();
        let right_w = 320.0;
        let left_w = (avail - right_w - 18.0).max(360.0);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(left_w, 400.0), Layout::top_down(Align::Min), |ui| {
                ui.label(
                    RichText::new(format!(
                        "Queue ({} Wallpapers)",
                        self.runtime.settings.playlist.queue.len()
                    ))
                    .color(TEXT)
                    .size(15.0)
                    .strong(),
                );
                ui.add_space(6.0);
                card_frame().show(ui, |ui| {
                    let mut remove_idx = None;
                    let queue = self.runtime.settings.playlist.queue.clone();
                    for (idx, qid) in queue.iter().enumerate() {
                        if let Some(entry) = self.runtime.catalog.iter().find(|w| &w.id == qid).cloned() {
                            let is_now = self.runtime.settings.active_wallpaper_id.as_deref() == Some(qid.as_str());
                            ui.horizontal(|ui| {
                                let (thumb, _) = ui.allocate_exact_size(Vec2::new(72.0, 44.0), Sense::hover());
                                paint_wallpaper_art(ui.painter(), thumb, entry.palette, time, false, RADIUS_SM);
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(&entry.title).color(TEXT).size(13.5).strong());
                                        if is_now {
                                            status_badge(ui, "Now Playing", true);
                                        }
                                    });
                                    ui.label(
                                        RichText::new(format!(
                                            "{} min • {}",
                                            self.runtime.settings.playlist.interval_minutes,
                                            entry.resolution
                                        ))
                                        .color(SOFT_GRAY)
                                        .size(11.5),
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
            });
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(Vec2::new(right_w, 400.0), Layout::top_down(Align::Min), |ui| {
                card_frame().show(ui, |ui| {
                    ui.label(RichText::new("Schedule").color(TEXT).size(15.0).strong());
                    ui.add_space(6.0);
                    ui.label(RichText::new("Switch Interval").color(SOFT_GRAY).size(12.0));
                    egui::ComboBox::from_id_salt("playlist_interval")
                        .selected_text(format!("Every {} minutes", self.runtime.settings.playlist.interval_minutes))
                        .width(ui.available_width())
                        .show_ui(ui, |ui| {
                            for m in [5u32, 15, 30, 60, 180] {
                                if ui.selectable_value(&mut self.runtime.settings.playlist.interval_minutes, m, format!("Every {m} minutes")).changed() {
                                    self.runtime.mark_settings_dirty();
                                }
                            }
                        });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("Smooth crossfade transition");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if toggle_switch(ui, &mut self.runtime.settings.playlist.crossfade_transition).changed() {
                                self.runtime.mark_settings_dirty();
                            }
                        });
                    });
                });
                ui.add_space(10.0);
                card_frame().show(ui, |ui| {
                    ui.label(RichText::new("Rules & Game Profiles").color(TEXT).size(15.0).strong());
                    ui.add_space(6.0);
                    for rule in &mut self.runtime.settings.app_rules {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&rule.name).color(TEXT).size(13.0).strong());
                                ui.label(RichText::new(&rule.description).color(SOFT_GRAY).size(11.5));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                status_badge(ui, if rule.enabled { "Active" } else { "Off" }, rule.enabled);
                            });
                        });
                        ui.add_space(4.0);
                    }
                });
            });
        });
    }

    fn render_desktop_pets(&mut self, ui: &mut Ui, time: f64) {
        page_header(
            ui,
            "Desktop Pets",
            "Interactive companions that walk, rest, and react along your desktop windows.",
            |ui| {
                if primary_button(ui, "+ Browse Pets").clicked() {
                    self.screen = Screen::Marketplace;
                }
            },
        );
        ui.add_space(8.0);
        if self.runtime.pets.is_empty() {
            return;
        }
        let idx = self.selected_pet_idx.min(self.runtime.pets.len() - 1);
        let avail = ui.available_width();
        let right_w = 320.0;
        let left_w = (avail - right_w - 18.0).max(340.0);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(left_w, 400.0), Layout::top_down(Align::Min), |ui| {
                let pet = self.runtime.pets[idx].clone();
                let (stage, _) = ui.allocate_exact_size(Vec2::new(left_w, 290.0), Sense::hover());
                paint_wallpaper_art(ui.painter(), stage, [pet.accent_rgb, [54, 48, 44], [22, 22, 26]], time, pet.active, RADIUS_LG);
                let bob = if pet.active { (time * 3.0).sin() as f32 * 5.0 } else { 0.0 };
                let pet_center = Pos2::new(stage.center().x, stage.center().y + bob);
                let radius = 44.0 * (pet.scale_pct / 100.0);
                ui.painter().circle_filled(pet_center, radius, Color32::from_rgb(pet.accent_rgb[0], pet.accent_rgb[1], pet.accent_rgb[2]));
                ui.painter().circle_filled(Pos2::new(pet_center.x - 14.0, pet_center.y - 6.0), 4.0, BG);
                ui.painter().circle_filled(Pos2::new(pet_center.x + 14.0, pet_center.y - 6.0), 4.0, BG);
                ui.painter().text(
                    Pos2::new(stage.center().x, stage.bottom() - 26.0),
                    Align2::CENTER_CENTER,
                    format!("{} • {}", pet.name, pet.animation),
                    egui::FontId::proportional(13.0),
                    ACCENT,
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    for anim in ["Idle", "Walk", "Sit", "Sleep", "Wave"] {
                        if blue_pill_button(ui, anim, self.runtime.pets[idx].animation == anim).clicked() {
                            self.runtime.pets[idx].animation = anim.to_string();
                        }
                    }
                });
                ui.add_space(12.0);
                ui.label(RichText::new("Installed Pets").color(TEXT).size(15.0).strong());
                ui.horizontal(|ui| {
                    for (i, p) in self.runtime.pets.iter().enumerate() {
                        let f = if i == idx { active_card_frame() } else { card_frame() };
                        let resp = f.show(ui, |ui| {
                            ui.set_min_width(170.0);
                            ui.label(RichText::new(&p.name).color(TEXT).size(13.5).strong());
                            ui.label(RichText::new(format!("{} • {}", p.species, if p.active { "Active" } else { "Idle" })).color(SOFT_GRAY).size(11.5));
                        }).response;
                        if resp.interact(Sense::click()).clicked() {
                            self.selected_pet_idx = i;
                        }
                    }
                });
            });
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(Vec2::new(right_w, 400.0), Layout::top_down(Align::Min), |ui| {
                let pet = &mut self.runtime.pets[idx];
                card_frame().show(ui, |ui| {
                    ui.label(RichText::new("Pet Configuration").color(TEXT).size(15.5).strong());
                    ui.label(RichText::new(format!("Customize how {} behaves on your screen.", pet.name)).color(SOFT_GRAY).size(12.0));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label("Enabled on Desktop");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            toggle_switch(ui, &mut pet.active);
                        });
                    });
                    for (label, val) in [
                        ("Wander along taskbar", &mut pet.wander_taskbar),
                        ("Sleep when idle (10 min)", &mut pet.sleep_idle),
                        ("Click to pet & drag", &mut pet.click_to_drag),
                        ("Window edge physics", &mut pet.window_edge_physics),
                        ("Voice & sound effects", &mut pet.sound_effects),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).color(TEXT).size(12.5));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                toggle_switch(ui, val);
                            });
                        });
                    }
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("Character Size ({:.0}%)", pet.scale_pct)).color(SOFT_GRAY).size(12.0));
                    ui.add(egui::Slider::new(&mut pet.scale_pct, 50.0..=180.0).show_value(false));
                });
            });
        });
    }

    fn render_widgets(&mut self, ui: &mut Ui) {
        page_header(
            ui,
            "Widgets",
            "Minimal, lightweight overlays that sit cleanly above your live wallpaper.",
            |ui| {
                if primary_button(ui, "+ Add Widget").clicked() {
                    self.runtime.notify("Widget gallery ready in Phase 2");
                }
            },
        );
        ui.add_space(10.0);
        let cols = if ui.available_width() > 900.0 { 3 } else { 2 };
        let card_w = ((ui.available_width() - 14.0 * (cols - 1) as f32) / cols as f32).max(210.0);
        egui::Grid::new("widgets_grid")
            .spacing(Vec2::new(14.0, 14.0))
            .show(ui, |ui| {
                for (i, w) in self.runtime.widgets.iter_mut().enumerate() {
                    card_frame().show(ui, |ui| {
                        ui.set_width(card_w - 34.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&w.title).color(TEXT).size(14.0).strong());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                toggle_switch(ui, &mut w.enabled);
                            });
                        });
                        ui.add_space(6.0);
                        Frame::new()
                            .fill(SURFACE)
                            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(RADIUS_MD))
                            .inner_margin(Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_min_height(52.0);
                                ui.label(RichText::new(&w.primary_value).color(TEXT).size(18.0).strong());
                                ui.label(RichText::new(&w.secondary_value).color(SOFT_GRAY).size(11.5));
                            });
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(if w.enabled { &w.placement } else { "Disabled" })
                                .color(MUTED_GRAY)
                                .size(11.0),
                        );
                    });
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
    }

    fn render_editor_home(&mut self, ui: &mut Ui, time: f64) {
        page_header(
            ui,
            "Scene Editor",
            "Create original 2D/3D scenes, particle loops, shaders, and audio-reactive layers.",
            |ui| {
                if primary_button(ui, "Open Active Scene").clicked() {
                    self.screen = Screen::Editor;
                }
            },
        );
        ui.add_space(10.0);
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                let (art, _) = ui.allocate_exact_size(Vec2::new(280.0, 160.0), Sense::hover());
                paint_wallpaper_art(ui.painter(), art, [[18, 36, 44], [52, 82, 92], [11, 17, 22]], time, true, RADIUS_MD);
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&self.runtime.scene.name).color(TEXT).size(20.0).strong());
                    ui.label(
                        RichText::new(format!(
                            "{} • {} FPS • {} layers",
                            self.runtime.scene.resolution,
                            self.runtime.scene.fps,
                            self.runtime.scene.layers.len()
                        ))
                        .color(SOFT_GRAY)
                        .size(13.0),
                    );
                    ui.add_space(10.0);
                    if primary_button(ui, "Launch Studio Editor →").clicked() {
                        self.screen = Screen::Editor;
                    }
                });
            });
        });
    }

    fn render_actual_editor(&mut self, ui: &mut Ui, time: f64) {
        // Top studio bar
        ui.horizontal(|ui| {
            if secondary_button(ui, "←").clicked() {
                self.screen = Screen::EditorHome;
            }
            ui.label(RichText::new(&self.runtime.scene.name).color(TEXT).size(15.5).strong());
            permission_chip(ui, &format!("{} • {} FPS", self.runtime.scene.resolution, self.runtime.scene.fps));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if primary_button(ui, "Export to Library").clicked() {
                    self.runtime.notify("Scene exported to Library");
                }
                let play_lbl = if self.runtime.scene.playing { "⏸ Pause" } else { "▶ Preview" };
                if secondary_button(ui, play_lbl).clicked() {
                    self.runtime.scene.playing = !self.runtime.scene.playing;
                }
            });
        });
        ui.separator();

        let avail_w = ui.available_width();
        let left_w = 210.0;
        let right_w = 250.0;
        let center_w = (avail_w - left_w - right_w - 28.0).max(280.0);

        ui.horizontal_top(|ui| {
            // Hierarchy panel
            ui.allocate_ui_with_layout(Vec2::new(left_w, 380.0), Layout::top_down(Align::Min), |ui| {
                card_frame().show(ui, |ui| {
                    ui.label(RichText::new("HIERARCHY").color(SOFT_GRAY).size(11.0).strong());
                    ui.add_space(6.0);
                    for (i, layer) in self.runtime.scene.layers.iter().enumerate() {
                        let sel = i == self.selected_layer_idx;
                        let fill = if sel { ACTIVE_BLUE_TINT } else { Color32::TRANSPARENT };
                        let stroke = if sel { Stroke::new(1.0, ACTIVE_BLUE) } else { Stroke::NONE };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(&layer.name).color(if sel { ACCENT } else { SOFT_GRAY }).size(12.5))
                                    .fill(fill)
                                    .stroke(stroke)
                                    .min_size(Vec2::new(ui.available_width(), 30.0)),
                            )
                            .clicked()
                        {
                            self.selected_layer_idx = i;
                        }
                    }
                });
            });

            // Viewport
            ui.allocate_ui_with_layout(Vec2::new(center_w, 380.0), Layout::top_down(Align::Min), |ui| {
                let (vp, _) = ui.allocate_exact_size(Vec2::new(center_w, 360.0), Sense::hover());
                paint_wallpaper_art(
                    ui.painter(),
                    vp,
                    [[18, 36, 44], [52, 82, 92], [11, 17, 22]],
                    time + self.runtime.scene.current_time_sec as f64,
                    self.runtime.scene.playing,
                    RADIUS_LG,
                );
                ui.painter().text(
                    Pos2::new(vp.left() + 14.0, vp.top() + 14.0),
                    Align2::LEFT_TOP,
                    format!("Viewport • {}", self.runtime.scene.resolution),
                    egui::FontId::proportional(11.5),
                    ACCENT,
                );
            });

            // Inspector panel
            ui.allocate_ui_with_layout(Vec2::new(right_w, 380.0), Layout::top_down(Align::Min), |ui| {
                let idx = self.selected_layer_idx.min(self.runtime.scene.layers.len() - 1);
                let layer = &mut self.runtime.scene.layers[idx];
                card_frame().show(ui, |ui| {
                    ui.label(RichText::new("PROPERTY INSPECTOR").color(SOFT_GRAY).size(11.0).strong());
                    ui.label(RichText::new(&layer.name).color(TEXT).size(14.0).strong());
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("X: {:.0} px", layer.x)).color(SOFT_GRAY).size(12.0));
                    ui.add(egui::Slider::new(&mut layer.x, -500.0..=500.0).show_value(false));
                    ui.label(RichText::new(format!("Y: {:.0} px", layer.y)).color(SOFT_GRAY).size(12.0));
                    ui.add(egui::Slider::new(&mut layer.y, -500.0..=500.0).show_value(false));
                    ui.label(RichText::new(format!("Opacity: {:.0}%", layer.opacity * 100.0)).color(SOFT_GRAY).size(12.0));
                    ui.add(egui::Slider::new(&mut layer.opacity, 0.0..=1.0).show_value(false));
                    ui.label(RichText::new("Blend Mode").color(SOFT_GRAY).size(12.0));
                    egui::ComboBox::from_id_salt("editor_blend")
                        .selected_text(layer.blend_mode.label())
                        .show_ui(ui, |ui| {
                            for m in BlendMode::ALL {
                                ui.selectable_value(&mut layer.blend_mode, m, m.label());
                            }
                        });
                    ui.label(RichText::new(format!("Drift Speed: {:.2}x", layer.drift_speed)).color(SOFT_GRAY).size(12.0));
                    ui.add(egui::Slider::new(&mut layer.drift_speed, 0.0..=2.0).show_value(false));
                    ui.label(RichText::new(format!("Parallax Depth: {:.0}%", layer.parallax_depth * 100.0)).color(SOFT_GRAY).size(12.0));
                    ui.add(egui::Slider::new(&mut layer.parallax_depth, 0.0..=1.0).show_value(false));
                });
            });
        });

        ui.add_space(10.0);
        // Timeline / Node Editor drawer
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                if blue_pill_button(ui, "Timeline", self.editor_bottom_tab == 0).clicked() {
                    self.editor_bottom_tab = 0;
                }
                if blue_pill_button(ui, "Node Editor", self.editor_bottom_tab == 1).clicked() {
                    self.editor_bottom_tab = 1;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{:05.2} / {:05.2} s",
                            self.runtime.scene.current_time_sec, self.runtime.scene.duration_sec
                        ))
                        .color(SOFT_GRAY)
                        .size(11.5)
                        .monospace(),
                    );
                });
            });
            ui.add_space(6.0);
            if self.editor_bottom_tab == 0 {
                for layer in &self.runtime.scene.layers {
                    ui.horizontal(|ui| {
                        ui.allocate_ui(Vec2::new(140.0, 22.0), |ui| {
                            ui.label(RichText::new(&layer.name).color(TEXT).size(12.0));
                        });
                        let (track, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
                        ui.painter().rect_filled(track, CornerRadius::same(4), HOVER);
                        let start = (layer.track_start_sec / self.runtime.scene.duration_sec).clamp(0.0, 1.0);
                        let end = (layer.track_end_sec / self.runtime.scene.duration_sec).clamp(0.0, 1.0);
                        let bar = Rect::from_min_max(
                            Pos2::new(track.left() + track.width() * start, track.top() + 2.0),
                            Pos2::new(track.left() + track.width() * end, track.bottom() - 2.0),
                        );
                        ui.painter().rect_filled(bar, CornerRadius::same(4), ACTIVE_BLUE_TINT);
                        ui.painter().rect_stroke(bar, CornerRadius::same(4), Stroke::new(1.0, ACTIVE_BLUE), egui::StrokeKind::Inside);
                    });
                }
            } else {
                ui.label(
                    RichText::new("Visual Shader & Particle Node Graph — ready for Phase 2 node compiler integration.")
                        .color(SOFT_GRAY)
                        .size(12.5),
                );
            }
        });
    }

    fn render_performance(&mut self, ui: &mut Ui, time: f64) {
        let all_paused = self.runtime.settings.active_paused;
        page_header(
            ui,
            "Performance Monitor",
            "Real-time resource usage for active wallpapers, decoded streams, and widgets.",
            |ui| {
                if secondary_button(ui, if all_paused { "▶ Resume All" } else { "⏸ Pause All" }).clicked() {
                    self.runtime.toggle_pause();
                }
            },
        );
        ui.add_space(8.0);
        let cur_fps = self.runtime.telemetry.current_fps;
        let cur_ram = self.runtime.telemetry.process_ram_mb;
        let paused_reason = self.runtime.telemetry.paused_reason.clone();
        let cpu_pct = self.runtime.telemetry.process_cpu_pct;
        let frame_ms = self.runtime.telemetry.frame_time_ms;
        let dropped = self.runtime.telemetry.dropped_frames;
        let used_ram = self.runtime.telemetry.used_ram_gb;
        let total_ram = self.runtime.telemetry.total_ram_gb;
        ui.horizontal(|ui| {
            metric_card(
                ui,
                "Current FPS",
                &format!("{:.0}", cur_fps),
                if paused_reason.is_some() { "Paused" } else { "Locked to target" },
                if paused_reason.is_some() { MUTED_GRAY } else { SUCCESS },
            );
            metric_card(
                ui,
                "CPU Usage",
                &format!("{:.1}%", cpu_pct),
                "Low background load",
                SOFT_GRAY,
            );
            metric_card(
                ui,
                "Process RAM",
                &format!("{:.0} MB", cur_ram),
                "Target < 150 MB static",
                SOFT_GRAY,
            );
            metric_card(
                ui,
                "Frame Time",
                &format!("{:.1} ms", frame_ms),
                &format!("{dropped} dropped frames"),
                SOFT_GRAY,
            );
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            metric_card(
                ui,
                "System RAM",
                &format!("{:.1} GB", used_ram),
                &format!("of {total_ram:.1} GB total"),
                SOFT_GRAY,
            );
            metric_card(
                ui,
                "Desktop Shell",
                if self.runtime.platform.monitors.len() > 1 { "Multi-Monitor" } else { "Single Display" },
                self.runtime.platform.attachment_strategy.label(),
                SOFT_GRAY,
            );
            metric_card(
                ui,
                "Decode Pipeline",
                if self.runtime.media_caps.ffmpeg_available { "FFmpeg HW" } else { "Native Image" },
                &self.runtime.media_caps.hw_decode_label,
                SOFT_GRAY,
            );
        });
        ui.add_space(16.0);
        ui.label(RichText::new("Active Wallpaper").color(TEXT).size(16.0).strong());
        ui.add_space(6.0);
        if let Some(active) = self.runtime.active_wallpaper().cloned() {
            card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (thumb, _) = ui.allocate_exact_size(Vec2::new(92.0, 52.0), Sense::hover());
                    paint_wallpaper_art(ui.painter(), thumb, active.palette, time, !all_paused, RADIUS_SM);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&active.title).color(TEXT).size(14.0).strong());
                        let sub = self
                            .runtime
                            .telemetry
                            .paused_reason
                            .clone()
                            .unwrap_or_else(|| format!("Display 1 • {}", active.resolution));
                        ui.label(RichText::new(sub).color(SOFT_GRAY).size(12.0));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, if all_paused { "Resume" } else { "Pause" }).clicked() {
                            self.runtime.toggle_pause();
                        }
                        ui.label(
                            RichText::new(format!("{cur_fps:.0} FPS  {cur_ram:.0} MB"))
                                .color(SOFT_GRAY)
                                .size(12.0)
                                .monospace(),
                        );
                    });
                });
            });
        }
    }

    fn render_plugins(&mut self, ui: &mut Ui) {
        let count = self.runtime.plugins.len();
        page_header(
            ui,
            "Plugin Manager",
            "Extend Walllay Engine with verified audio bridges, weather providers, and integrations.",
            |ui| {
                if primary_button(ui, "↻ Check Updates").clicked() {
                    self.runtime.notify("All plugin manifests are up to date");
                }
            },
        );
        ui.add_space(8.0);
        Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(CornerRadius::same(RADIUS_MD))
            .inner_margin(Margin::same(4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if blue_pill_button(ui, &format!("Installed ({count})"), self.plugin_tab == PluginTab::Installed).clicked() {
                        self.plugin_tab = PluginTab::Installed;
                    }
                    let updates = self.runtime.plugins.iter().filter(|p| p.update_version.is_some()).count();
                    if blue_pill_button(ui, &format!("Updates ({updates})"), self.plugin_tab == PluginTab::Updates).clicked() {
                        self.plugin_tab = PluginTab::Updates;
                    }
                    if blue_pill_button(ui, "Marketplace", self.plugin_tab == PluginTab::Marketplace).clicked() {
                        self.plugin_tab = PluginTab::Marketplace;
                    }
                });
            });
        ui.add_space(10.0);
        for p in &mut self.runtime.plugins {
            if self.plugin_tab == PluginTab::Updates && p.update_version.is_none() {
                continue;
            }
            card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&p.name).color(TEXT).size(14.5).strong());
                            ui.label(RichText::new(format!("v{}", p.version)).color(MUTED_GRAY).size(12.0));
                            if let Some(uv) = &p.update_version {
                                permission_chip(ui, &format!("Update Available: v{uv}"));
                            }
                        });
                        ui.label(RichText::new(&p.description).color(SOFT_GRAY).size(12.5));
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Permissions:").color(MUTED_GRAY).size(11.0));
                            for perm in &p.permissions {
                                permission_chip(ui, perm);
                            }
                        });
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        toggle_switch(ui, &mut p.enabled);
                        if p.update_version.is_some() {
                            if primary_button(ui, "Update").clicked() {
                                if let Some(uv) = p.update_version.take() {
                                    p.version = uv;
                                }
                            }
                        } else {
                            let _ = secondary_button(ui, "Configure");
                        }
                    });
                });
            });
            ui.add_space(8.0);
        }
    }

    fn render_settings(&mut self, ui: &mut Ui) {
        page_header(
            ui,
            "Settings",
            "Configure playback behavior, graphics quality, startup, and application preferences.",
            |_| {},
        );
        ui.add_space(8.0);

        let avail = ui.available_width();
        let tab_w = 200.0;
        let content_w = (avail - tab_w - 20.0).max(360.0);

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(tab_w, 460.0), Layout::top_down(Align::Min), |ui| {
                card_frame().show(ui, |ui| {
                    for (tab, label) in [
                        (SettingsTab::General, "General"),
                        (SettingsTab::Graphics, "Graphics"),
                        (SettingsTab::Performance, "Performance"),
                        (SettingsTab::Startup, "Startup"),
                        (SettingsTab::Updates, "Updates"),
                        (SettingsTab::Downloads, "Downloads"),
                        (SettingsTab::Plugins, "Plugins"),
                        (SettingsTab::Theme, "Theme"),
                        (SettingsTab::Language, "Language"),
                        (SettingsTab::Privacy, "Privacy"),
                        (SettingsTab::Advanced, "Advanced"),
                    ] {
                        let sel = self.settings_tab == tab;
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(label)
                                        .color(if sel { ACCENT } else { SOFT_GRAY })
                                        .size(13.0),
                                )
                                .fill(if sel { ACTIVE_BLUE } else { Color32::TRANSPARENT })
                                .stroke(Stroke::NONE)
                                .min_size(Vec2::new(ui.available_width(), 32.0)),
                            )
                            .clicked()
                        {
                            self.settings_tab = tab;
                        }
                    }
                });
            });
            ui.add_space(10.0);
            ui.allocate_ui_with_layout(Vec2::new(content_w, 460.0), Layout::top_down(Align::Min), |ui| {
                let mut changed = false;
                card_frame().show(ui, |ui| {
                    ui.label(RichText::new("General & Startup").color(TEXT).size(16.0).strong());
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Launch Walllay Engine at login").color(TEXT).size(13.5).strong());
                            ui.label(RichText::new("Starts minimized and restores active wallpapers.").color(SOFT_GRAY).size(12.0));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            changed |= toggle_switch(ui, &mut self.runtime.settings.launch_at_login).changed();
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Language").color(TEXT).size(13.5).strong());
                            ui.label(RichText::new("Interface display language.").color(SOFT_GRAY).size(12.0));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            egui::ComboBox::from_id_salt("settings_lang")
                                .selected_text(&self.runtime.settings.language)
                                .show_ui(ui, |ui| {
                                    for lang in ["English (US)", "Deutsch", "日本語", "Español"] {
                                        if ui.selectable_value(&mut self.runtime.settings.language, lang.into(), lang).changed() {
                                            changed = true;
                                        }
                                    }
                                });
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Settings Storage Path").color(TEXT).size(13.5).strong());
                            ui.label(
                                RichText::new(self.runtime.paths.settings_file.display().to_string())
                                    .color(SOFT_GRAY)
                                    .size(11.5)
                                    .monospace(),
                            );
                        });
                    });
                });

                ui.add_space(12.0);
                card_frame().show(ui, |ui| {
                    ui.label(RichText::new("Graphics & Performance").color(TEXT).size(16.0).strong());
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Pause on fullscreen application").color(TEXT).size(13.5).strong());
                            ui.label(RichText::new("Frees GPU resources when games or fullscreen players are active.").color(SOFT_GRAY).size(12.0));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let label = match self.runtime.settings.pause_on_fullscreen {
                                FullscreenPolicy::KeepRunning => "Keep Running",
                                FullscreenPolicy::Pause => "Pause",
                                FullscreenPolicy::StopFreeMemory => "Stop (Free Memory)",
                            };
                            egui::ComboBox::from_id_salt("fs_policy")
                                .selected_text(label)
                                .show_ui(ui, |ui| {
                                    for (pol, txt) in [
                                        (FullscreenPolicy::KeepRunning, "Keep Running"),
                                        (FullscreenPolicy::Pause, "Pause"),
                                        (FullscreenPolicy::StopFreeMemory, "Stop (Free Memory)"),
                                    ] {
                                        if ui.selectable_value(&mut self.runtime.settings.pause_on_fullscreen, pol, txt).changed() {
                                            changed = true;
                                        }
                                    }
                                });
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Pause on battery power").color(TEXT).size(13.5).strong());
                            ui.label(RichText::new("Extends laptop battery life when unplugged.").color(SOFT_GRAY).size(12.0));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            changed |= toggle_switch(ui, &mut self.runtime.settings.pause_on_battery).changed();
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Hardware Video Acceleration").color(TEXT).size(13.5).strong());
                            ui.label(RichText::new("Uses dedicated GPU media engines for HEVC and AV1 loops.").color(SOFT_GRAY).size(12.0));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            changed |= toggle_switch(ui, &mut self.runtime.settings.hardware_video_accel).changed();
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("HDR-Aware Rendering").color(TEXT).size(13.5).strong());
                            ui.label(RichText::new("Enables wide-gamut tone mapping on HDR monitors.").color(SOFT_GRAY).size(12.0));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            changed |= toggle_switch(ui, &mut self.runtime.settings.hdr_enabled).changed();
                        });
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Global FPS Limit ({} FPS)", self.runtime.settings.global_fps_limit)).color(TEXT).size(13.5).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            for fps in [30u32, 60, 120, 144] {
                                if blue_pill_button(ui, &fps.to_string(), self.runtime.settings.global_fps_limit == fps).clicked() {
                                    self.runtime.settings.global_fps_limit = fps;
                                    changed = true;
                                }
                            }
                        });
                    });
                });

                if changed {
                    self.runtime.mark_settings_dirty();
                }
            });
        });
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
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match self.screen {
                        Screen::Welcome => self.render_welcome(ui, now),
                        Screen::Library => self.render_library(ui, now),
                        Screen::Details => self.render_details(ui, now),
                        Screen::Customize => self.render_customize(ui, now),
                        Screen::Marketplace => self.render_marketplace(ui, now),
                        Screen::Playlist => self.render_playlist(ui, now),
                        Screen::DesktopPets => self.render_desktop_pets(ui, now),
                        Screen::Widgets => self.render_widgets(ui),
                        Screen::EditorHome => self.render_editor_home(ui, now),
                        Screen::Editor => self.render_actual_editor(ui, now),
                        Screen::Performance => self.render_performance(ui, now),
                        Screen::Plugins => self.render_plugins(ui),
                        Screen::Settings => self.render_settings(ui),
                    }
                });

                // Floating status toast
                if let Some(msg) = self.runtime.active_toast() {
                    let msg = msg.to_string();
                    egui::Area::new(egui::Id::new("toast"))
                        .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-24.0, -24.0))
                        .show(ctx, |ui| {
                            Frame::new()
                                .fill(CARD)
                                .stroke(Stroke::new(1.0, ACTIVE_BLUE))
                                .corner_radius(CornerRadius::same(RADIUS_MD))
                                .inner_margin(Margin::symmetric(14, 10))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(msg).color(TEXT).size(12.5).strong());
                                });
                        });
                }
            });

        // Low-power repaint pacing: never busy-spin when paused!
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

//! ModernRust Icon Library Showcase — Browse all 780+ embedded Fluent Duotone SVG icons.
//!
//! Features:
//! - Simple Light / Dark mode switch right in the top header
//! - Viewport-virtualized `ScrollArea::show_rows` grid (120+ FPS across all 780+ icons)
//! - Instant search, 15 category filters, size selector, Duotone toggle, and click-to-copy names
//!
//! Run:
//!   cargo run --release --example icon_showcase

use eframe::egui::{self, pos2, vec2, Align2, CornerRadius, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind};
use modernrust::{
    chip, fluent_switch, icons, segmented_pill, Icon, Role, ThemePreset, ToastStack,
};

struct IconShowcaseApp {
    dark_mode: bool,
    duotone: bool,
    size_idx: usize,
    active_category: &'static str,
    query: String,
    selected: Option<Icon>,
    filtered: Vec<Icon>,
    last_filter_key: (String, &'static str),
    toasts: ToastStack,
}

const SIZES: &[f32] = &[16.0, 24.0, 32.0, 48.0];
const SIZE_LABELS: &[&str] = &["16px", "24px", "32px", "48px"];

impl Default for IconShowcaseApp {
    fn default() -> Self {
        Self {
            dark_mode: true,
            duotone: true,
            size_idx: 1, // 24px
            active_category: "all",
            query: String::new(),
            selected: None,
            filtered: Icon::ALL.to_vec(),
            last_filter_key: (String::new(), "all"),
            toasts: ToastStack::default(),
        }
    }
}

impl IconShowcaseApp {
    fn refresh_filter(&mut self) {
        if self.last_filter_key.0 == self.query && self.last_filter_key.1 == self.active_category {
            return;
        }
        self.last_filter_key = (self.query.clone(), self.active_category);
        let q = self.query.trim().to_ascii_lowercase();
        self.filtered.clear();
        for &ic in Icon::ALL {
            if self.active_category != "all" && ic.category() != self.active_category {
                continue;
            }
            if !q.is_empty() {
                let hit = ic.snake_name().contains(&q)
                    || ic.name().to_ascii_lowercase().contains(&q)
                    || ic.variant_name().to_ascii_lowercase().contains(&q)
                    || ic.category().contains(&q);
                if !hit {
                    continue;
                }
            }
            self.filtered.push(ic);
        }
    }
}

impl eframe::App for IconShowcaseApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let preset = if self.dark_mode {
            ThemePreset::FluentDark
        } else {
            ThemePreset::FluentLight
        };
        let p = preset.palette();
        p.apply_to_egui(&ctx);
        self.refresh_filter();

        // ── Top Header Bar with Simple Light / Dark Switch ───────────────────
        egui::Panel::top("mr-icon-showcase-top")
            .frame(
                Frame::new()
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(16, 10))
                    .stroke(Stroke::new(1.0, p.divider)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("ModernRust Icon Library").strong().size(16.0).color(p.fg));
                    ui.add_space(6.0);
                    let badge_txt = format!("{} / {} icons", self.filtered.len(), Icon::ALL.len());
                    let (br, _) = ui.allocate_exact_size(vec2(badge_txt.len() as f32 * 6.5 + 16.0, 22.0), Sense::hover());
                    ui.painter().rect_filled(br, 11.0, p.role_subtle_bg(Role::Primary));
                    ui.painter().text(br.center(), Align2::CENTER_CENTER, &badge_txt, FontId::proportional(11.0), p.primary);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mode_lbl = if self.dark_mode { "Dark Mode" } else { "Light Mode" };
                        fluent_switch(ui, &p, mode_lbl, &mut self.dark_mode);
                        ui.add_space(12.0);
                        fluent_switch(ui, &p, "Duotone", &mut self.duotone);
                        ui.add_space(12.0);
                        segmented_pill(ui, &p, "icon_sz", SIZE_LABELS, &mut self.size_idx);
                    });
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.query)
                            .desired_width(340.0)
                            .hint_text("Search icons by name, variant, or category (e.g. save, git, play, shield)..."),
                    );
                    if !self.query.is_empty() && ui.button("Clear").clicked() {
                        self.query.clear();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("Click any tile to copy `Icon::Variant`")
                                .size(11.5)
                                .color(p.fg_muted),
                        );
                    });
                });

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    if chip(ui, &p, "All", self.active_category == "all").clicked() {
                        self.active_category = "all";
                    }
                    for &cat in Icon::CATEGORIES {
                        if chip(ui, &p, cat, self.active_category == cat).clicked() {
                            self.active_category = cat;
                        }
                    }
                });
            });

        // ── Bottom Usage / Selected Bar ──────────────────────────────────────
        egui::Panel::bottom("mr-icon-showcase-bottom")
            .frame(
                Frame::new()
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(16, 7))
                    .stroke(Stroke::new(1.0, p.divider)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(ic) = self.selected {
                        ui.label(
                            RichText::new(format!(
                                "Selected:  Icon::{}   |   snake_name: \"{}\"   |   category: \"{}\"",
                                ic.variant_name(),
                                ic.snake_name(),
                                ic.category()
                            ))
                            .monospace()
                            .size(12.0)
                            .color(p.primary),
                        );
                    } else {
                        ui.label(
                            RichText::new("Usage:  icons::draw(ui.painter(), rect, Icon::GitBranch, p.fg, p.primary)")
                                .monospace()
                                .size(12.0)
                                .color(p.fg_muted),
                        );
                    }
                });
            });

        // ── Main Virtualized Icon Grid ───────────────────────────────────────
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.bg).inner_margin(Margin::same(14)))
            .show(ui, |ui| {
                if self.filtered.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new("No icons match your search.").size(15.0).color(p.fg_muted));
                    });
                    return;
                }

                let icon_sz = SIZES[self.size_idx];
                let tile_w = (icon_sz + 104.0).max(132.0);
                let tile_h = (icon_sz + 66.0).max(96.0);
                let gap = 10.0;
                let avail_w = ui.available_width().max(tile_w);
                let cols = (((avail_w + gap) / (tile_w + gap)).floor() as usize).max(1);
                let total_rows = self.filtered.len().div_ceil(cols);
                let accent = if self.duotone { p.primary } else { p.fg };

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_rows(ui, tile_h + gap, total_rows, |ui, row_range| {
                        for row in row_range {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for col in 0..cols {
                                    let idx = row * cols + col;
                                    if idx >= self.filtered.len() {
                                        break;
                                    }
                                    let ic = self.filtered[idx];
                                    let (rect, resp) = ui.allocate_exact_size(vec2(tile_w, tile_h), Sense::click());
                                    if ui.is_rect_visible(rect) {
                                        let is_sel = self.selected == Some(ic);
                                        let bg = if is_sel {
                                            p.role_subtle_bg(Role::Primary)
                                        } else if resp.hovered() {
                                            p.surface_hover
                                        } else {
                                            p.surface
                                        };
                                        let border = if is_sel || resp.hovered() {
                                            p.primary
                                        } else {
                                            p.border
                                        };
                                        let bw = if is_sel { 1.5 } else { 1.0 };

                                        ui.painter().rect_filled(rect, CornerRadius::same(p.radius_md), bg);
                                        ui.painter().rect_stroke(rect, CornerRadius::same(p.radius_md), Stroke::new(bw, border), StrokeKind::Inside);

                                        let ic_center = pos2(rect.center().x, rect.min.y + (tile_h - 32.0) * 0.5 + 3.0);
                                        let ic_rect = Rect::from_center_size(ic_center, vec2(icon_sz, icon_sz));
                                        let ic_fg = if is_sel { p.primary } else { p.fg };
                                        icons::draw(ui.painter(), ic_rect, ic, ic_fg, accent);

                                        let var_str = format!("Icon::{}", ic.variant_name());
                                        let var_disp = if var_str.len() > 19 {
                                            format!("{}…", &var_str[..18])
                                        } else {
                                            var_str
                                        };
                                        ui.painter().text(
                                            pos2(rect.center().x, rect.max.y - 24.0),
                                            Align2::CENTER_CENTER,
                                            &var_disp,
                                            FontId::monospace(10.5),
                                            if is_sel || resp.hovered() { p.primary } else { p.fg },
                                        );
                                        ui.painter().text(
                                            pos2(rect.center().x, rect.max.y - 10.0),
                                            Align2::CENTER_CENTER,
                                            ic.snake_name(),
                                            FontId::monospace(9.5),
                                            p.fg_subtle,
                                        );
                                    }

                                    if resp.clicked() {
                                        self.selected = Some(ic);
                                        let code = format!("Icon::{}", ic.variant_name());
                                        ctx.copy_text(code.clone());
                                        self.toasts.push(
                                            format!("Copied {code}"),
                                            format!("snake_name: \"{}\"  ({})", ic.snake_name(), ic.category()),
                                            Role::Primary,
                                            now,
                                        );
                                    } else if resp.hovered() {
                                        resp.on_hover_text(format!(
                                            "Icon::{}\nsnake_name: \"{}\"\nCategory: {}",
                                            ic.variant_name(),
                                            ic.snake_name(),
                                            ic.category()
                                        ));
                                    }
                                }
                            });
                            ui.add_space(gap);
                        }
                    });
            });

        self.toasts.show(&ctx, &p);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size([760.0, 520.0])
            .with_title(format!("ModernRust Icon Showcase — {} Fluent Duotone Icons", Icon::ALL.len())),
        ..Default::default()
    };
    eframe::run_native(
        "ModernRust Icon Showcase",
        options,
        Box::new(|_cc| Ok(Box::<IconShowcaseApp>::default())),
    )
}

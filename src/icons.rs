//! Persistent `24×24` SVG icon engine for ModernRust backed by `resvg` + `tiny-skia`.
//!
//! Icons are auto-discovered from `assets/icons/**/*.svg` by `build.rs`, embedded directly into
//! the binary, dynamically recolored to match any active `ThemePalette` (`currentColor` -> fg,
//! `#0067C0` -> accent), rasterized with true subpixel anti-aliasing at exact HiDPI resolution,
//! and cached as GPU `egui::TextureHandle`s.

use egui::{pos2, vec2, Color32, ColorImage, Context, Id, Painter, Rect, TextureHandle, TextureOptions};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

include!(concat!(env!("OUT_DIR"), "/generated_icons.rs"));

const ICON_CACHE_MAX: usize = 2048;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum CacheKey {
    /// White-rasterized icon tinted dynamically on the GPU (zero re-rasterization on hover/theme color changes).
    Mono(Icon, u32),
    /// Dual-tone icon with distinct foreground (`currentColor`) and accent (`#0067C0`) colors.
    Dual(Icon, u32, Color32, Color32),
}

struct CachedEntry {
    tex: TextureHandle,
    last_used: u64,
}

#[derive(Clone, Default)]
struct IconTextureCache {
    map: Arc<Mutex<HashMap<CacheKey, CachedEntry>>>,
    clock: Arc<AtomicU64>,
}

fn hex_color(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

/// Buckets requested pixel sizes to avoid GPU texture cache churn when resizing icons smoothly.
#[inline]
pub(crate) fn quantize_px(px: u32) -> u32 {
    let clamped = px.clamp(12, 256);
    if clamped <= 32 {
        (clamped + 1) & !1 // even pixels up to 32px
    } else if clamped <= 64 {
        ((clamped + 3) / 4) * 4
    } else {
        ((clamped + 7) / 8) * 8
    }
}

#[inline]
fn svg_has_dual_tone(svg: &str) -> bool {
    svg.contains("#0067C0") || svg.contains("#0067c0")
}

/// Rasterizes an SVG icon with dynamic `fg` (`currentColor`) and `accent` (`#0067C0`) recoloring
/// into a premultiplied RGBA `egui::ColorImage` of size `px x px`.
pub fn rasterize_svg(svg: &str, px: u32, fg: Color32, accent: Color32) -> Option<ColorImage> {
    let px = px.clamp(8, 256);
    let fg_hex = hex_color(fg);
    let acc_hex = hex_color(accent);
    let themed = svg
        .replace("currentColor", &fg_hex)
        .replace("#0067C0", &acc_hex)
        .replace("#0067c0", &acc_hex);

    let opts = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(&themed, &opts).ok()?;
    let sz = tree.size();
    let sx = (px as f32) / sz.width().max(1.0);
    let sy = (px as f32) / sz.height().max(1.0);

    let mut pixmap = resvg::tiny_skia::Pixmap::new(px, px)?;
    let tf = resvg::tiny_skia::Transform::from_scale(sx, sy);
    resvg::render(&tree, tf, &mut pixmap.as_mut());

    Some(ColorImage::from_rgba_premultiplied(
        [px as usize, px as usize],
        pixmap.data(),
    ))
}

fn get_cache(ctx: &Context) -> IconTextureCache {
    let cache_id = Id::unique("modernrust_svg_icon_cache");
    if let Some(existing) = ctx.data(|d| d.get_temp::<IconTextureCache>(cache_id)) {
        return existing;
    }
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<IconTextureCache>(cache_id).clone()
    })
}

fn get_or_load_texture(
    ctx: &Context,
    icon: Icon,
    px: u32,
    fg: Color32,
    accent: Color32,
) -> Option<(TextureHandle, Color32)> {
    let px = quantize_px(px);
    let svg = icon.svg_source();
    let use_mono_tint = fg == accent || !svg_has_dual_tone(svg);

    let (key, tint, rast_fg, rast_acc) = if use_mono_tint {
        (CacheKey::Mono(icon, px), fg, Color32::WHITE, Color32::WHITE)
    } else {
        (CacheKey::Dual(icon, px, fg, accent), Color32::WHITE, fg, accent)
    };

    let cache = get_cache(ctx);
    let tick = cache.clock.fetch_add(1, Ordering::Relaxed) + 1;

    if let Ok(mut guard) = cache.map.lock() {
        if let Some(entry) = guard.get_mut(&key) {
            entry.last_used = tick;
            return Some((entry.tex.clone(), tint));
        }
    }

    let img = rasterize_svg(svg, px, rast_fg, rast_acc)?;
    let tex_name = match key {
        CacheKey::Mono(_, _) => format!("mr_icon_mono_{:?}_{}", icon, px),
        CacheKey::Dual(_, _, f, a) => format!(
            "mr_icon_{:?}_{}_{:02x}{:02x}{:02x}_{:02x}{:02x}{:02x}",
            icon, px, f.r(), f.g(), f.b(), a.r(), a.g(), a.b()
        ),
    };
    let tex = ctx.load_texture(tex_name, img, TextureOptions::LINEAR);
    if let Ok(mut guard) = cache.map.lock() {
        if guard.len() >= ICON_CACHE_MAX {
            // Evict the oldest 25% of entries (true LRU) instead of wiping the entire cache.
            let mut ages: Vec<(CacheKey, u64)> = guard.iter().map(|(&k, v)| (k, v.last_used)).collect();
            ages.sort_unstable_by_key(|&(_, used)| used);
            let evict_count = (ICON_CACHE_MAX / 4).max(1);
            for (old_k, _) in ages.into_iter().take(evict_count) {
                guard.remove(&old_k);
            }
        }
        guard.insert(key, CachedEntry { tex: tex.clone(), last_used: tick });
    }
    Some((tex, tint))
}

/// Draws a ModernRust SVG icon centered inside `rect` with exact HiDPI subpixel anti-aliasing.
///
/// Monochrome icons are rasterized once in white and tinted on the GPU, avoiding CPU
/// re-rasterization and texture uploads during hover/color animations.
pub fn draw(painter: &Painter, rect: Rect, icon: Icon, color: Color32, accent: Color32) {
    if !painter.clip_rect().intersects(rect) {
        return;
    }
    let ctx = painter.ctx();
    let s = rect.width().min(rect.height()).max(8.0);
    let px = (s * ctx.pixels_per_point()).round().clamp(12.0, 256.0) as u32;
    let draw_rect = Rect::from_center_size(rect.center(), vec2(s, s));
    if let Some((tex, tint)) = get_or_load_texture(ctx, icon, px, color, accent) {
        painter.image(
            tex.id(),
            draw_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            tint,
        );
    }
}

/// Convenience helper: allocates a square `size x size` region and paints `icon`.
pub fn widget(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32, accent: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    draw(ui.painter(), rect, icon, color, accent);
    resp
}

//! Exports all embedded `modernrust::Icon` SVGs as crisp 64×64 subpixel anti-aliased
//! multi-layer alpha masks for `ModernTtk` (`scripts/build_icon_atlas.py` compresses the
//! output into `modernttk/_icon_atlas.bin`).
//!
//! Usage:
//!   cargo run --release --example build_ttk_atlas -- <output_raw_path>

use modernrust::Icon;
use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};

const ATLAS_PX: u32 = 64;

fn render_rgb_masks(svg: &str, px: u32) -> Option<(Vec<u8>, Vec<u8>, Vec<u8>)> {
    // Map the 3 dynamic theme tokens to orthogonal pure RGB channels:
    //   currentColor -> #ff0000 (R)
    //   #0067C0      -> #00ff00 (G)
    //   #ffffff      -> #0000ff (B)
    let mapped = svg
        .replace("#ffffff", "#0000ff")
        .replace("#FFFFFF", "#0000ff")
        .replace("currentColor", "#ff0000")
        .replace("#0067C0", "#00ff00")
        .replace("#0067c0", "#00ff00");

    let opts = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(&mapped, &opts).ok()?;
    let sz = tree.size();
    let sx = (px as f32) / sz.width().max(1.0);
    let sy = (px as f32) / sz.height().max(1.0);

    let mut pixmap = resvg::tiny_skia::Pixmap::new(px, px)?;
    let tf = resvg::tiny_skia::Transform::from_scale(sx, sy);
    resvg::render(&tree, tf, &mut pixmap.as_mut());

    let n = (px * px) as usize;
    let mut fg_mask = vec![0u8; n];
    let mut acc_mask = vec![0u8; n];
    let mut white_mask = vec![0u8; n];

    let data = pixmap.data();
    for i in 0..n {
        let r = data[i * 4];
        let g = data[i * 4 + 1];
        let b = data[i * 4 + 2];

        // Premultiplied tiny-skia output:
        // White layer sits on top -> b is exact alpha of white layer.
        white_mask[i] = b;

        // Recover fg & accent coverage underneath white layer cleanly
        let rem_after_b = 255u16.saturating_sub(b as u16);
        let r_un = if b == 0 {
            r
        } else if rem_after_b > 0 {
            ((r as u32 * 255 + rem_after_b as u32 / 2) / rem_after_b as u32).min(255) as u8
        } else {
            0
        };
        let g_un = if b == 0 {
            g
        } else if rem_after_b > 0 {
            ((g as u32 * 255 + rem_after_b as u32 / 2) / rem_after_b as u32).min(255) as u8
        } else {
            0
        };

        fg_mask[i] = r_un;
        // Un-attenuate accent coverage under fg so Porter-Duff `fg over accent` is bit-exact
        let rem_after_r = 255u16.saturating_sub(r_un as u16);
        acc_mask[i] = if r_un == 0 {
            g_un
        } else if rem_after_r > 0 {
            ((g_un as u32 * 255 + rem_after_r as u32 / 2) / rem_after_r as u32).min(255) as u8
        } else {
            0
        };
    }

    Some((fg_mask, acc_mask, white_mask))
}

fn write_str(w: &mut impl Write, s: &str) -> std::io::Result<()> {
    let bytes = s.as_bytes();
    w.write_all(&(bytes.len() as u16).to_le_bytes())?;
    w.write_all(bytes)
}

fn main() -> std::io::Result<()> {
    let out_path = env::args()
        .nth(1)
        .unwrap_or_else(|| "ttk_atlas_raw.bin".to_string());
    let file = File::create(&out_path)?;
    let mut w = BufWriter::new(file);

    w.write_all(b"MRAT")?;
    w.write_all(&(ATLAS_PX as u16).to_le_bytes())?;
    w.write_all(&(Icon::ALL.len() as u32).to_le_bytes())?;

    let mut count = 0usize;
    for &ic in Icon::ALL {
        let (fg, acc, wh) = render_rgb_masks(ic.svg_source(), ATLAS_PX)
            .unwrap_or_else(|| panic!("Failed to rasterize {:?}", ic));
        write_str(&mut w, ic.snake_name())?;
        write_str(&mut w, ic.name())?;
        write_str(&mut w, ic.category())?;

        let has_acc = acc.iter().any(|&v| v > 0);
        let has_wh = wh.iter().any(|&v| v > 0);
        let flags: u8 = (if has_acc { 1 } else { 0 }) | (if has_wh { 2 } else { 0 });
        w.write_all(&[flags])?;
        w.write_all(&fg)?;
        if has_acc {
            w.write_all(&acc)?;
        }
        if has_wh {
            w.write_all(&wh)?;
        }
        count += 1;
    }
    w.flush()?;
    println!("Exported {count} icons ({ATLAS_PX}x{ATLAS_PX}) to {out_path}");
    Ok(())
}

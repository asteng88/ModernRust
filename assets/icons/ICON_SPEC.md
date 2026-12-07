# ModernRust & ModernTtk Shared Icon Set Specification

Every `.svg` file placed inside `assets/icons/<category>/<snake_name>.svg` is **automatically discovered** by `build.rs` and compiled into `modernrust::Icon` (embedded directly in your binary — zero external files at runtime). The exact same catalog is also baked into `ModernTtk`'s dual-layer high-DPI binary atlas (`modernttk/_icon_atlas.bin`) for sub-millisecond Light/Dark rendering in Python/Tkinter.

## Design Rules (for Visual Consistency Across All Apps)

1. **Grid & ViewBox:** `viewBox="0 0 24 24"`, with `2px` optical padding (content inside `2..22`).
2. **Stroke Style:** `stroke-width="1.75"`, `stroke-linecap="round"`, `stroke-linejoin="round"`, `fill="none"` by default.
3. **Dynamic Light & Dark Mode Tokens:**
   - **`currentColor`** — primary strokes/fills, automatically recolored to the active theme's foreground (`palette.fg` or button text color).
   - **`#0067C0`** — accent strokes and subtle duotone fills (`fill="#0067C0" fill-opacity="0.14"`), automatically recolored to the active theme's `accent` (`palette.primary` or semantic `Role`).
4. **Adding New Icons:**
   - Drop any conforming 24×24 SVG into `assets/icons/<category>/<snake_name>.svg` (e.g., `assets/icons/editorial/highlighter.svg` -> `modernrust::Icon::Highlighter` / `"highlighter"`).
   - Rebuild `ModernRust` (`cargo build`), and re-run `cargo run --release --example build_ttk_atlas` to update `P:\ModernTtk\modernttk\_icon_atlas.bin`.

## Attribution

Base vector geometry is adapted from the open-source [Lucide](https://lucide.dev) icon collection (ISC License) and restyled with ModernRust/ModernTtk Fluent duotone tokens.

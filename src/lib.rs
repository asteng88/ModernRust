//! **ModernRust** — Windows 11 Fluent & semantic UI component library for `egui`,
//! inspired by `ModernTtk`.

pub mod anim;
pub mod icons;
pub mod menu;
pub mod panel;
pub mod prompt;
pub mod theme;
pub mod widgets;

pub use icons::Icon;
pub use menu::{menu_button, show_menu_body, MenuEntry};
pub use panel::{edge_collapse_tab, section_card, side_panel_header};
pub use prompt::{PromptBox, PromptOutcome, ToastItem, ToastStack};
pub use theme::{Role, ThemePalette, ThemePreset};
pub use widgets::{chip, fluent_switch, modern_button, progress_bar, segmented_pill, ButtonVariant};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_contrast_and_roles_are_valid() {
        for &preset in ThemePreset::ALL {
            let p = preset.palette();
            assert!(!p.name.is_empty());
            let fg_primary = p.role_text(Role::Primary);
            assert_ne!(fg_primary, p.role_color(Role::Primary));
            let _ = p.role_hover(Role::Success);
            let _ = p.role_active(Role::Danger);
            let _ = p.role_subtle_bg(Role::Warning);
        }
    }

    #[test]
    fn animation_curves_respect_unit_bounds() {
        assert_eq!(anim::ease_out_cubic(0.0), 0.0);
        assert_eq!(anim::ease_out_cubic(1.0), 1.0);
        assert!(anim::ease_out_cubic(0.5) > 0.5);
        assert_eq!(anim::ease_in_out_cubic(0.0), 0.0);
        assert_eq!(anim::ease_in_out_cubic(1.0), 1.0);
    }

    #[test]
    fn toast_stack_caps_and_prunes_expired() {
        let mut stack = ToastStack::default();
        for i in 0..7 {
            stack.push_with_duration(format!("T{i}"), "msg", Role::Info, i as f64, 3.0);
        }
        assert_eq!(stack.len(), 5);
        stack.prune(20.0);
        assert!(stack.is_empty());
    }

    #[test]
    fn all_discovered_svg_icons_rasterize_cleanly() {
        assert!(Icon::ALL.len() >= 700, "expected at least 700 icons, got {}", Icon::ALL.len());
        assert!(Icon::CATEGORIES.len() >= 14, "expected at least 14 categories");
        assert_eq!(Icon::from_name("git_branch"), Some(Icon::GitBranch));
        assert_eq!(Icon::from_name("GitBranch"), Some(Icon::GitBranch));
        assert_eq!(Icon::GitBranch.snake_name(), "git_branch");
        let p = ThemePreset::FluentLight.palette();
        for &ic in Icon::ALL {
            let img = icons::rasterize_svg(ic.svg_source(), 32, p.fg, p.primary)
                .unwrap_or_else(|| panic!("SVG icon {:?} failed to rasterize", ic));
            assert_eq!(img.size, [32, 32]);
            assert!(
                img.pixels.iter().any(|px| px.a() > 0),
                "SVG icon {:?} rendered completely blank",
                ic
            );
        }
    }

    #[test]
    fn icon_px_bucketing_reduces_cache_churn() {
        assert_eq!(icons::quantize_px(13), 14);
        assert_eq!(icons::quantize_px(14), 14);
        assert_eq!(icons::quantize_px(33), 36);
        assert_eq!(icons::quantize_px(35), 36);
        assert_eq!(icons::quantize_px(65), 72);
        assert_eq!(icons::quantize_px(500), 256);
    }

    #[test]
    fn apply_to_egui_is_idempotent_and_switches_themes() {
        let ctx = egui::Context::default();
        let dark = ThemePreset::FluentDark.palette();
        let light = ThemePreset::FluentLight.palette();
        dark.apply_to_egui(&ctx);
        assert!(ctx.global_style().visuals.dark_mode);
        // Second call hits the palette cache without error
        dark.apply_to_egui(&ctx);
        assert!(ctx.global_style().visuals.dark_mode);
        // Switching theme invalidates cache and updates visuals
        light.apply_to_egui(&ctx);
        assert!(!ctx.global_style().visuals.dark_mode);
    }

    #[test]
    fn menu_entry_accepts_borrowed_and_owned_strings() {
        let a = MenuEntry::command("save", "Save").with_shortcut("Ctrl+S");
        let b = MenuEntry::command("open", String::from("Open")).with_shortcut(String::from("Ctrl+O"));
        let c = MenuEntry::section("Document");
        assert!(matches!(a, MenuEntry::Command { .. }));
        assert!(matches!(b, MenuEntry::Command { .. }));
        assert!(matches!(c, MenuEntry::Section(_)));
    }
}

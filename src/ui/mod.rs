//! egui view code. Each submodule renders one region of the window and takes
//! whatever slice of app state it needs, so the panels stay independently
//! readable.
//!
//! Panels never mutate app state directly. They return an `Action` enum
//! describing what the user asked for, which `app.rs` applies. That keeps the
//! borrow checker happy and makes the state transitions easy to follow in one
//! place.

pub mod file_list;
pub mod missing_vips;
pub mod preview_panel;
pub mod settings_panel;
pub mod toolbar;

/// Symbols drawn as text. egui's bundled fonts cover far fewer symbols than
/// a system font, and a missing one renders as an empty box, so every
/// non-ASCII symbol the UI uses lives here and is checked by a test.
pub mod glyph {
    /// Remove a row from the list.
    pub const REMOVE: &str = "\u{1F5D9}";
    /// Arrow keys, for the selection hint.
    pub const UP: &str = "\u{23F6}";
    pub const DOWN: &str = "\u{23F7}";
    /// "Converting to", in the status bar.
    pub const TO: &str = "\u{23F5}";
    /// Job finished.
    pub const DONE: &str = "\u{2611}";
    /// Job failed.
    pub const FAILED: &str = "\u{26A0}";
}

#[cfg(test)]
mod tests {
    use super::glyph;

    /// Every symbol must exist in egui's default font for the family it is
    /// drawn in: status icons in monospace, the rest proportional.
    ///
    /// `has_glyph` only reports characters found in a fallback font (it also
    /// says false for the primary font's own characters), so these symbols
    /// are picked from the emoji fallbacks.
    #[test]
    fn symbols_exist_in_the_default_fonts() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();

        let proportional = [glyph::REMOVE, glyph::UP, glyph::DOWN, glyph::TO];
        let monospace = [glyph::DONE, glyph::FAILED];
        for (font, symbols) in [
            (egui::FontId::proportional(14.0), &proportional[..]),
            (egui::FontId::monospace(14.0), &monospace[..]),
        ] {
            for &symbol in symbols {
                assert!(
                    ctx.fonts_mut(|f| f.has_glyphs(&font, symbol)),
                    "U+{:04X} is missing from the {:?} font",
                    symbol.chars().next().unwrap() as u32,
                    font.family
                );
            }
        }
    }
}

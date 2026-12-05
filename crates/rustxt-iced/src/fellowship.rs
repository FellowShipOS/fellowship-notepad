//! Optional FellowshipOS integration through the shared theme contract.
//!
//! This module deliberately contains no compositor IPC and defines no theme
//! fields. Standalone builds do not compile the Fellowship dependency.

#[cfg(feature = "fellowship")]
use rustxt_core::config::Palette;

/// Convert the shared theme's current mode/colors to RusTXT's existing palette.
#[cfg(feature = "fellowship")]
pub fn palette() -> Palette {
    let colors = fellowship_theme::colours();
    let hex = fellowship_theme::Rgb::hex;
    Palette {
        mode: fellowship_theme::mode().to_string(),
        background: hex(colors.bg),
        chrome: Some(hex(colors.surface)),
        foreground: hex(colors.text),
        muted: Some(hex(colors.muted)),
        accent: Some(hex(colors.accent)),
        selection: Some(hex(colors.bg.mix(colors.accent, 0.35))),
        border: Some(hex(colors.border)),
        menu: Some(hex(colors.raised)),
    }
}

/// Reload only after Settings or Theme Studio applies a changed choice.
#[cfg(feature = "fellowship")]
pub fn reload_if_changed() -> bool {
    if fellowship_theme::choices_changed() {
        fellowship_theme::reload();
        true
    } else {
        false
    }
}

#[cfg(feature = "fellowship")]
pub fn default_font() -> iced::Font {
    iced::Font::with_name(fellowship_theme::fonts::DESKTOP)
}

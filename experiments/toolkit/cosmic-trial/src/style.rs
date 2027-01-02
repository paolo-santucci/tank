//! The neutral greys of UI-2 as a COSMIC theme.

use cosmic::cosmic_theme::ThemeBuilder;
use cosmic::cosmic_theme::palette::{Srgb, Srgba};
use cosmic::iced::{Background, Color};
use cosmic::{Theme, theme};
use std::sync::Arc;

/// The dark theme built around Tank's greys. The library derives buttons, fields and lists from these.
pub fn theme() -> Theme {
    let colour = |v: [u8; 3]| Srgb::from(v).into_format::<f32>();
    let panel: Srgba = colour(trial_core::PANEL).into();
    let mut builder = ThemeBuilder::dark();
    builder.bg_color = Some(panel);
    builder.primary_container_bg = Some(panel);
    builder.secondary_container_bg = Some(panel);
    builder.neutral_tint = Some(colour(trial_core::PANEL));
    builder.accent = Some(colour(trial_core::TEXT));
    // Slider tracks and switches have no colours of their own in the theme: they take these two neutrals.
    let palette = builder.palette.as_mut();
    palette.neutral_6 = colour(trial_core::WELL).into();
    palette.neutral_2 = colour([0x80; 3]).into();
    Theme::custom(Arc::new(builder.build()))
}

/// A list on the panel's own grey. The theme would pick a lighter grey with black text.
pub fn list() -> theme::Container<'static> {
    theme::Container::custom(|_| cosmic::iced::widget::container::Style {
        text_color: Some(Color::WHITE),
        ..Default::default()
    })
}

/// A container with one plain colour.
pub fn flat([r, g, b]: [u8; 3]) -> theme::Container<'static> {
    theme::Container::custom(move |_| cosmic::iced::widget::container::Style {
        background: Some(Background::Color(Color::from_rgb8(r, g, b))),
        ..Default::default()
    })
}

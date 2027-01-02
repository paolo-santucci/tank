//! Everything the three trial windows have in common, so that a difference between them comes from the toolkit.
//!
//! This is throwaway experiment code for M0. The picture pipeline in [`picture`] only gives the sliders something
//! plausible to move: it is not Tank's engine and says nothing about its colour or tone.

pub mod bench;
pub mod controls;
pub mod history;
pub mod options;
pub mod picture;
pub mod words;

/// Grey around the photograph, as sRGB code values (UI-2).
pub const SURROUND: [u8; 3] = [0x77; 3];
/// Grey of the panels, as sRGB code values (UI-2 as it stood during the trial).
pub const PANEL: [u8; 3] = [0x68; 3];
/// Main text on the panels: 5.6:1 on [`PANEL`].
pub const TEXT: [u8; 3] = [0xFF; 3];
/// Secondary text on the panels: 4.6:1 on [`PANEL`], just above the 4.5:1 of ACC-1.
pub const TEXT_QUIET: [u8; 3] = [0xEA; 3];
/// Slider tracks and field wells: 3.3:1 against [`PANEL`], as ACC-2 asks.
pub const WELL: [u8; 3] = [0x14; 3];
/// Width of the adjustment panel in logical pixels.
pub const PANEL_WIDTH: f32 = 320.0;
/// First size of the window in logical pixels.
pub const WINDOW: (f32, f32) = (1440.0, 900.0);
/// Smallest window Tank supports (WRK-10).
pub const WINDOW_MIN: (f32, f32) = (1024.0, 600.0);
/// Margin between the photograph and the edge of its area, in logical pixels (CAN-2).
pub const MARGIN: f32 = 32.0;
/// Width of the white border (UI-3), in logical pixels.
pub const BORDER: f32 = 12.0;

/// WCAG 2.2 contrast ratio of two sRGB colours.
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let luminance = |c: [u8; 3]| {
        let [r, g, b] = c.map(|v| picture::srgb_to_linear(f32::from(v) / 255.0) as f64);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_colours_meet_the_contrast_targets() {
        assert!(contrast(TEXT, PANEL) >= 4.5);
        assert!(
            contrast(TEXT_QUIET, PANEL) >= 4.5,
            "{}",
            contrast(TEXT_QUIET, PANEL)
        );
        assert!(contrast(WELL, PANEL) >= 3.0, "{}", contrast(WELL, PANEL));
    }

    /// UI-2's surround cannot carry normal-size text: even white stays just under 4.5:1.
    #[test]
    fn white_text_on_the_surround_misses_the_target() {
        let ratio = contrast([0xFF; 3], SURROUND);
        assert!((4.4..4.5).contains(&ratio), "{ratio}");
    }
}

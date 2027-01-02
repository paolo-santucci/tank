//! The adjustments of the Develop panel (DEV-6 to DEV-9 and DEV-29), described once as data.

use crate::words::Word;

/// A numeric adjustment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slider {
    Temperature,
    Tint,
    Exposure,
    Contrast,
    Highlights,
    Shadows,
    HighlightColour,
    WhitePoint,
    BlackPoint,
    Grey,
}

/// Range, step and presentation of a [`Slider`].
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub label: Word,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    /// One arrow-key step.
    pub step: f64,
    pub decimals: usize,
    pub unit: &'static str,
}

impl Slider {
    pub const ALL: [Slider; 10] = [
        Slider::Temperature,
        Slider::Tint,
        Slider::Exposure,
        Slider::Contrast,
        Slider::Highlights,
        Slider::Shadows,
        Slider::HighlightColour,
        Slider::WhitePoint,
        Slider::BlackPoint,
        Slider::Grey,
    ];

    pub const fn spec(self) -> Spec {
        const fn percent(label: Word) -> Spec {
            Spec {
                label,
                min: -100.0,
                max: 100.0,
                default: 0.0,
                step: 1.0,
                decimals: 0,
                unit: "",
            }
        }
        match self {
            Slider::Temperature => Spec {
                label: Word::Temperature,
                min: 2000.0,
                max: 25000.0,
                default: 5500.0,
                step: 50.0,
                decimals: 0,
                unit: "K",
            },
            Slider::Tint => percent(Word::Tint),
            Slider::Exposure => Spec {
                label: Word::Exposure,
                min: -5.0,
                max: 5.0,
                default: 0.0,
                step: 0.05,
                decimals: 2,
                unit: "EV",
            },
            Slider::Contrast => percent(Word::Contrast),
            Slider::Highlights => percent(Word::Highlights),
            Slider::Shadows => percent(Word::Shadows),
            Slider::HighlightColour => percent(Word::HighlightColour),
            Slider::WhitePoint => percent(Word::WhitePoint),
            Slider::BlackPoint => percent(Word::BlackPoint),
            Slider::Grey => percent(Word::Grey),
        }
    }
}

/// One module of the panel, in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Module {
    WhiteBalance,
    Exposure,
    Profile,
    Tone,
}

impl Module {
    pub const ALL: [Module; 4] = [
        Module::WhiteBalance,
        Module::Exposure,
        Module::Profile,
        Module::Tone,
    ];

    pub const fn title(self) -> Word {
        match self {
            Module::WhiteBalance => Word::WhiteBalance,
            Module::Exposure => Word::ExposureModule,
            Module::Profile => Word::Profile,
            Module::Tone => Word::Tone,
        }
    }

    /// Sliders always in sight.
    pub const fn sliders(self) -> &'static [Slider] {
        match self {
            Module::WhiteBalance => &[Slider::Temperature, Slider::Tint],
            Module::Exposure => &[Slider::Exposure],
            Module::Profile => &[],
            Module::Tone => &[
                Slider::Contrast,
                Slider::Highlights,
                Slider::Shadows,
                Slider::HighlightColour,
            ],
        }
    }

    /// Sliders behind "Advanced" (CTL-18).
    pub const fn advanced(self) -> &'static [Slider] {
        match self {
            Module::Tone => &[Slider::WhitePoint, Slider::BlackPoint, Slider::Grey],
            _ => &[],
        }
    }
}

/// White balance presets with their temperature and tint (DEV-28). The first is "as shot".
pub const PRESETS: [(Word, f64, f64); 6] = [
    (Word::AsShot, 5500.0, 0.0),
    (Word::Daylight, 5500.0, 0.0),
    (Word::Cloudy, 6500.0, 0.0),
    (Word::Shade, 7500.0, 0.0),
    (Word::Tungsten, 2850.0, 0.0),
    (Word::Fluorescent, 3800.0, 20.0),
];

/// Entries of the profile list. Made-up names: no profile is read.
pub const PROFILES: [&str; 3] = ["E-M1 Mark III, Rawler", "DCP 1", "DCP 2"];

/// The values of the whole panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Values {
    sliders: [f64; Slider::ALL.len()],
    pub preset: usize,
    pub profile: usize,
    pub look_table: bool,
    pub curve: bool,
}

impl Default for Values {
    fn default() -> Self {
        Values {
            sliders: Slider::ALL.map(|s| s.spec().default),
            preset: 0,
            profile: 0,
            look_table: true,
            curve: false,
        }
    }
}

impl Values {
    pub fn get(&self, slider: Slider) -> f64 {
        self.sliders[slider as usize]
    }

    /// Stores a value within the range of its slider. NaN is ignored.
    pub fn set(&mut self, slider: Slider, value: f64) {
        if value.is_nan() {
            return;
        }
        let spec = slider.spec();
        self.sliders[slider as usize] = value.clamp(spec.min, spec.max);
    }

    pub fn choose_preset(&mut self, index: usize) {
        let Some((_, temperature, tint)) = PRESETS.get(index) else {
            return;
        };
        self.preset = index;
        self.set(Slider::Temperature, *temperature);
        self.set(Slider::Tint, *tint);
    }

    /// The tone sliders are off while the profile's own curve replaces them (DEV-15).
    pub fn enabled(&self, slider: Slider) -> bool {
        !(self.curve
            && (Module::Tone.sliders().contains(&slider)
                || Module::Tone.advanced().contains(&slider)))
    }

    pub fn is_default(&self, module: Module) -> bool {
        let fresh = Values::default();
        let sliders = module
            .sliders()
            .iter()
            .chain(module.advanced())
            .all(|s| self.get(*s) == fresh.get(*s));
        let rest = match module {
            Module::WhiteBalance => self.preset == fresh.preset,
            Module::Profile => {
                (self.profile, self.look_table, self.curve)
                    == (fresh.profile, fresh.look_table, fresh.curve)
            }
            Module::Exposure | Module::Tone => true,
        };
        sliders && rest
    }

    pub fn reset(&mut self, module: Module) {
        let fresh = Values::default();
        for slider in module.sliders().iter().chain(module.advanced()) {
            self.sliders[*slider as usize] = fresh.get(*slider);
        }
        match module {
            Module::WhiteBalance => self.preset = fresh.preset,
            Module::Profile => {
                (self.profile, self.look_table, self.curve) =
                    (fresh.profile, fresh.look_table, fresh.curve)
            }
            Module::Exposure | Module::Tone => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_touches_only_its_module() {
        let mut values = Values::default();
        values.set(Slider::Exposure, 1.5);
        values.set(Slider::Grey, 10.0);
        assert!(!values.is_default(Module::Tone));
        values.reset(Module::Tone);
        assert!(values.is_default(Module::Tone));
        assert_eq!(values.get(Slider::Exposure), 1.5);
    }

    #[test]
    fn values_stay_in_range() {
        let mut values = Values::default();
        values.set(Slider::Exposure, 40.0);
        assert_eq!(values.get(Slider::Exposure), 5.0);
        values.set(Slider::Exposure, f64::NAN);
        assert_eq!(values.get(Slider::Exposure), 5.0);
    }
}

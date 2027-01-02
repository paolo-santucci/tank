//! The interface text in Italian and English (UI-6).

/// Every text of the trial window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Word {
    Library,
    Develop,
    Workspace,
    LibraryNotHere,
    WhiteBalance,
    ExposureModule,
    Profile,
    Tone,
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
    Preset,
    AsShot,
    Daylight,
    Cloudy,
    Shade,
    Tungsten,
    Fluorescent,
    ColourProfile,
    LookTable,
    ProfileCurve,
    CurveReplacesTone,
    Advanced,
    Reset,
    Changed,
    Undo,
    Redo,
    Fit,
    FullSize,
    WhiteBorder,
    HidePanel,
    NotManaged,
    Photograph,
}

/// The language of the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Italian,
    English,
}

impl Language {
    /// Follows the usual order of the locale variables. Anything but Italian is shown in English.
    pub fn from_env() -> Language {
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.is_empty());
        match locale {
            Some(value) if value.starts_with("it") => Language::Italian,
            _ => Language::English,
        }
    }

    /// The decimal separator of typed and shown numbers (CTL-13).
    pub const fn decimal(self) -> char {
        match self {
            Language::Italian => ',',
            Language::English => '.',
        }
    }

    pub const fn word(self, word: Word) -> &'static str {
        let (italian, english) = match word {
            Word::Library => ("Libreria", "Library"),
            Word::Develop => ("Sviluppo", "Develop"),
            Word::Workspace => ("Area di lavoro", "Workspace"),
            Word::LibraryNotHere => (
                "La libreria non fa parte di questa prova",
                "The library is not part of this trial",
            ),
            Word::WhiteBalance => ("Bilanciamento del bianco", "White balance"),
            Word::ExposureModule | Word::Exposure => ("Esposizione", "Exposure"),
            Word::Profile => ("Profilo colore", "Colour profile"),
            Word::Tone => ("Tono", "Tone"),
            Word::Temperature => ("Temperatura", "Temperature"),
            Word::Tint => ("Tinta", "Tint"),
            Word::Contrast => ("Contrasto", "Contrast"),
            Word::Highlights => ("Alte luci", "Highlights"),
            Word::Shadows => ("Ombre", "Shadows"),
            Word::HighlightColour => ("Colore nelle alte luci", "Colour in highlights"),
            Word::WhitePoint => ("Punto di bianco", "White point"),
            Word::BlackPoint => ("Punto di nero", "Black point"),
            Word::Grey => ("Grigio di riferimento", "Reference grey"),
            Word::Preset => ("Luce", "Light"),
            Word::AsShot => ("Come scattata", "As shot"),
            Word::Daylight => ("Luce diurna", "Daylight"),
            Word::Cloudy => ("Nuvoloso", "Cloudy"),
            Word::Shade => ("Ombra", "Shade"),
            Word::Tungsten => ("Tungsteno", "Tungsten"),
            Word::Fluorescent => ("Fluorescente", "Fluorescent"),
            Word::ColourProfile => ("Profilo", "Profile"),
            Word::LookTable => ("LookTable", "LookTable"),
            Word::ProfileCurve => ("Curva del profilo", "Profile curve"),
            Word::CurveReplacesTone => (
                "Disattivato: è in uso la curva del profilo",
                "Off while the profile curve is in use",
            ),
            Word::Advanced => ("Avanzate", "Advanced"),
            Word::Reset => ("Ripristina", "Reset"),
            Word::Changed => ("modificato", "changed"),
            Word::Undo => ("Annulla", "Undo"),
            Word::Redo => ("Ripeti", "Redo"),
            Word::Fit => ("Adatta", "Fit"),
            Word::FullSize => ("100%", "100%"),
            Word::WhiteBorder => ("Bordo bianco", "White border"),
            Word::HidePanel => ("Pannello", "Panel"),
            Word::NotManaged => (
                "Prova: colori non adattati al monitor",
                "Trial: colours not adapted to the monitor",
            ),
            Word::Photograph => ("Fotografia", "Photograph"),
        };
        match self {
            Language::Italian => italian,
            Language::English => english,
        }
    }

    /// A value as shown, with the decimals and the sign its slider asks for. The unit is not included.
    pub fn number(self, value: f64, decimals: usize, signed: bool) -> String {
        // Rounding first avoids showing "-0".
        let scale = 10f64.powi(decimals as i32);
        let value = (value * scale).round() / scale + 0.0;
        let text = if signed && value > 0.0 {
            format!("+{value:.decimals$}")
        } else {
            format!("{value:.decimals$}")
        };
        text.replace('-', "\u{2212}")
            .replace('.', &self.decimal().to_string())
    }

    /// Reads a typed number with either decimal separator and either minus sign.
    pub fn parse(self, text: &str) -> Option<f64> {
        let clean: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let clean = clean.replace('\u{2212}', "-").replace(',', ".");
        let digits = clean.trim_end_matches(|c: char| c.is_alphabetic() || c == '%');
        digits.parse().ok().filter(|v: &f64| v.is_finite())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_round_trip_in_both_languages() {
        for language in [Language::Italian, Language::English] {
            let shown = language.number(-1.25, 2, true);
            assert_eq!(language.parse(&shown), Some(-1.25));
        }
        assert_eq!(Language::Italian.number(-0.001, 2, true), "0,00");
        assert_eq!(Language::Italian.parse("+0,35 EV"), Some(0.35));
        assert_eq!(Language::Italian.parse("abc"), None);
    }
}

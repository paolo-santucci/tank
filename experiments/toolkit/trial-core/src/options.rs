//! Command-line options, the same for the three programs.

use std::path::PathBuf;

/// What to show and measure.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// A picture of the user's to show in place of the synthetic one. Read only.
    pub image: Option<PathBuf>,
    /// Shows the patches of [`crate::picture::CHART`] untouched, to check that code values reach the screen unchanged.
    pub chart: bool,
    /// Moves the exposure slider for this many frames, prints the timings and quits.
    pub bench: Option<usize>,
}

pub const HELP: &str = "Options:
  --image FILE   show this PNG, JPEG or TIFF instead of the synthetic picture
  --chart        show patches of known code values, for pixel checks
  --bench N      move the exposure slider for N frames, print timings as JSON and quit
  --help         show this text

Set LANG to an Italian or another locale to change the language.";

impl Options {
    /// Reads the process arguments. `Err` holds what to print before leaving.
    pub fn from_args() -> Result<Options, String> {
        Self::parse(std::env::args().skip(1))
    }

    fn parse(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
        let mut options = Options::default();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--image" => {
                    options.image = Some(args.next().ok_or("--image needs a file")?.into())
                }
                "--chart" => options.chart = true,
                "--bench" => {
                    let frames = args
                        .next()
                        .and_then(|n| n.parse().ok())
                        .filter(|n| *n >= 10);
                    options.bench =
                        Some(frames.ok_or("--bench needs a number of frames, at least 10")?);
                }
                "--help" => return Err(HELP.into()),
                other => return Err(format!("unknown option {other}\n\n{HELP}")),
            }
        }
        Ok(options)
    }
}

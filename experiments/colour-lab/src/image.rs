//! Images held in memory, the synthetic test chart and the PNG writer.

use std::io::BufWriter;
use std::path::Path;

use crate::dcp::srgb_encode;
use crate::math::{Vec3, scale};
use crate::perceptual::lightness;
use crate::render::Renderer;
use crate::spaces::RgbSpace;
use crate::spectral::Reference;

/// Scene-linear Rec.2020, D65, middle grey at 0.18. Row-major.
pub struct SceneImage {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Vec3>,
}

impl SceneImage {
    /// Mean L* of the rendering, on a sample of the pixels exposed by `ev`.
    pub fn mean_lightness(&self, renderer: &Renderer, ev: f64) -> f64 {
        let display = RgbSpace::rec709();
        let gain = ev.exp2();
        let sample = self.pixels.iter().step_by(97);
        let count = sample.len().max(1) as f64;
        sample
            .map(|rgb| lightness(display.luminance(renderer.render(scale(*rgb, gain)))))
            .sum::<f64>()
            / count
    }

    /// Exposure change within 3 EV that gives a rendering the mean L* asked for.
    ///
    /// Renderers place middle grey differently, and the brighter of two images looks
    /// better whatever its colours are. Mean lightness never falls with exposure, so
    /// a bisection finds the match.
    pub fn matching_ev(&self, renderer: &Renderer, target: f64) -> f64 {
        let (mut lo, mut hi) = (-3.0, 3.0);
        for _ in 0..14 {
            let mid = (lo + hi) / 2.0;
            if self.mean_lightness(renderer, mid) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    }

    pub fn exposed(&self, ev: f64) -> SceneImage {
        SceneImage {
            width: self.width,
            height: self.height,
            pixels: self.pixels.iter().map(|p| scale(*p, ev.exp2())).collect(),
        }
    }

    /// Render with one renderer and write an 8-bit sRGB PNG.
    pub fn write_png(&self, renderer: &Renderer, path: &Path) -> Result<(), String> {
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let mut bytes = vec![0u8; self.pixels.len() * 3];
        let rows = self.height.div_ceil(threads).max(1) * self.width;
        // Each worker owns its own slice of the output, so order cannot matter.
        std::thread::scope(|scope| {
            for (input, output) in self.pixels.chunks(rows).zip(bytes.chunks_mut(rows * 3)) {
                scope.spawn(move || {
                    for (rgb, out) in input.iter().zip(output.as_chunks_mut::<3>().0) {
                        *out = renderer
                            .render(*rgb)
                            .map(|v| (srgb_encode(v) * 255.0).round() as u8);
                    }
                });
            }
        });
        let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let file = std::fs::File::create(path).map_err(|e| fail(&e))?;
        let size = u32::try_from(self.width)
            .ok()
            .zip(u32::try_from(self.height).ok());
        let (width, height) = size.ok_or_else(|| fail(&"image too large"))?;
        let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_source_srgb(png::SrgbRenderingIntent::RelativeColorimetric);
        let mut writer = encoder.write_header().map_err(|e| fail(&e))?;
        writer.write_image_data(&bytes).map_err(|e| fail(&e))?;
        writer.finish().map_err(|e| fail(&e))
    }
}

/// Exposure sweeps from -6 EV on the left to +6 EV on the right, one colour a row:
/// neutral, dark and light skin, foliage, blue sky, orange, red, blue, cyan, and the
/// nearly pure Rec.709 red, green and blue.
pub fn sweep_chart(data: &Reference) -> SceneImage {
    const WIDTH: usize = 1200;
    const ROW: usize = 48;
    let rec2020 = RgbSpace::rec2020();
    let light = data.illuminants.get("D65");
    let patches = [
        "neutral 5 (.70 D)",
        "dark skin",
        "light skin",
        "foliage",
        "blue sky",
        "orange",
        "red",
        "blue",
        "cyan",
    ];
    let mut colours: Vec<Vec3> = patches
        .iter()
        .map(|n| rec2020.from_xyz.apply(data.xyz(light, data.checker.get(n))))
        .collect();
    let rec709 = RgbSpace::rec709().to(&rec2020);
    for pure in [[1.0, 0.03, 0.03], [0.03, 1.0, 0.03], [0.03, 0.03, 1.0]] {
        colours.push(rec709.apply(pure));
    }
    let mut pixels = Vec::with_capacity(WIDTH * ROW * colours.len());
    for colour in &colours {
        let level = 0.18 / rec2020.luminance(*colour);
        for _ in 0..ROW {
            pixels.extend((0..WIDTH).map(|x| {
                let ev = 12.0 * x as f64 / (WIDTH - 1) as f64 - 6.0;
                scale(*colour, level * ev.exp2())
            }));
        }
    }
    SceneImage {
        width: WIDTH,
        height: ROW * colours.len(),
        pixels,
    }
}

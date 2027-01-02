//! The photograph of the trial: a synthetic landscape or a file of the user's, and a stand-in for development.
//!
//! The stand-in computes on the processor and returns 8-bit sRGB, which each toolkit then uploads in its usual way.
//! Every pixel changes with every slider, as in real development. It is not colour-managed.

use crate::bench::process_cpu;
use crate::controls::{Slider, Values};
use image::ImageDecoder as _;
use std::path::Path;
use std::time::{Duration, Instant};

/// Size of the synthetic picture: 3:2, large enough for 100% to need panning on a 1440 px wide window.
const SYNTHETIC: (usize, usize) = (2700, 1800);

/// Largest picture accepted from a file.
const MAX_SIDE: u32 = 12_000;

/// Code values of the test patches, in reading order, 8 per row: UI-2's greys, a grey scale and saturated colours.
pub const CHART: [[u8; 3]; 24] = [
    [0x77; 3],
    [0x68; 3],
    [0x00; 3],
    [0xFF; 3],
    [0x01; 3],
    [0xFE; 3],
    [0x80; 3],
    [0x7F; 3],
    [0x10; 3],
    [0x20; 3],
    [0x40; 3],
    [0x60; 3],
    [0xA0; 3],
    [0xC0; 3],
    [0xE0; 3],
    [0xF0; 3],
    [0xFF, 0, 0],
    [0, 0xFF, 0],
    [0, 0, 0xFF],
    [0xFF, 0xFF, 0],
    [0, 0xFF, 0xFF],
    [0xFF, 0, 0xFF],
    [0xC8, 0x86, 0x6B],
    [0x3A, 0x5F, 0x8C],
];

/// How the picture sits in its area.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum View {
    /// The whole picture.
    #[default]
    Fit,
    /// One picture pixel per screen pixel (CAN-4), centred on this point of the picture (0 to 1 on both axes).
    Full { centre: (f64, f64) },
}

/// Time one rendering took.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cost {
    pub wall: Duration,
    /// Processor time, all threads.
    pub cpu: Duration,
}

/// A rendering ready for the screen: opaque sRGB, 8 bits per channel, rows from the top, no padding.
#[derive(Clone, Debug)]
pub struct Rendered {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
    pub cost: Cost,
}

/// Linear RGB with sRGB primaries, rows from the top.
struct Linear {
    width: usize,
    height: usize,
    pixels: Vec<[f32; 3]>,
}

/// The picture with the part now in view at screen resolution.
pub struct Picture {
    source: Linear,
    chart: bool,
    proxy: Option<(Request, Linear)>,
    encode: Vec<u8>,
    threads: usize,
}

/// The screen pixels to fill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Request {
    pub width: usize,
    pub height: usize,
    pub view: View,
}

impl Picture {
    /// Loads the picture the options ask for.
    pub fn open(options: &crate::options::Options) -> Result<Picture, String> {
        let threads = std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .min(8);
        let source = match &options.image {
            _ if options.chart => chart(),
            Some(path) => load(path)?,
            None => synthetic(threads),
        };
        Ok(Picture {
            source,
            chart: options.chart,
            proxy: None,
            encode: encode_table(),
            threads,
        })
    }

    pub fn size(&self) -> (usize, usize) {
        (self.source.width, self.source.height)
    }

    /// The largest size with the picture's proportions inside an area, both in screen pixels. Never above 100%.
    pub fn fit(&self, area: (f64, f64)) -> (usize, usize) {
        let (w, h) = (self.source.width as f64, self.source.height as f64);
        let scale = (area.0 / w).min(area.1 / h).clamp(0.0, 1.0);
        (
            ((w * scale).round() as usize).max(1),
            ((h * scale).round() as usize).max(1),
        )
    }

    /// What to ask for to show `view` in an area, both in screen pixels.
    pub fn request(&self, area: (f64, f64), view: View) -> Request {
        let (width, height) = match view {
            View::Fit => self.fit(area),
            View::Full { .. } => (
                (area.0.max(1.0) as usize).min(self.source.width),
                (area.1.max(1.0) as usize).min(self.source.height),
            ),
        };
        Request {
            width,
            height,
            view,
        }
    }

    /// Renders with the values of the panel.
    pub fn render(&mut self, request: Request, values: &Values) -> Rendered {
        if self
            .proxy
            .as_ref()
            .is_none_or(|(made_for, _)| *made_for != request)
        {
            self.proxy = Some((request, self.source.seen_through(request, self.threads)));
        }
        let (wall, cpu) = (Instant::now(), process_cpu());
        let Some((_, proxy)) = &self.proxy else {
            unreachable!("set above")
        };
        let mut rgba = vec![0xFF; proxy.pixels.len() * 4];
        let look = Look::new(values);
        let rows = proxy.height.div_ceil(self.threads).max(1);
        let (encode, chart) = (&self.encode, self.chart);
        std::thread::scope(|scope| {
            let parts = rgba
                .chunks_mut(rows * proxy.width * 4)
                .zip(proxy.pixels.chunks(rows * proxy.width));
            for (out, pixels) in parts {
                let look = &look;
                scope.spawn(move || {
                    for (out, pixel) in out.as_chunks_mut::<4>().0.iter_mut().zip(pixels) {
                        // The chart holds code values already, which must leave untouched.
                        let shown = if chart {
                            pixel.map(|v| v as u8)
                        } else {
                            look.apply(*pixel).map(|v| encode[code(v)])
                        };
                        out[..3].copy_from_slice(&shown);
                    }
                });
            }
        });
        let cost = Cost {
            wall: wall.elapsed(),
            cpu: process_cpu().saturating_sub(cpu),
        };
        Rendered {
            width: proxy.width,
            height: proxy.height,
            rgba,
            cost,
        }
    }
}

const ENCODE_STEPS: usize = 1 << 14;

/// Position in the encoding table, spaced by square root so that the shadows keep enough steps.
fn code(linear: f32) -> usize {
    (linear.clamp(0.0, 1.0).sqrt() * (ENCODE_STEPS - 1) as f32 + 0.5) as usize
}

fn encode_table() -> Vec<u8> {
    (0..ENCODE_STEPS)
        .map(|i| {
            let root = i as f32 / (ENCODE_STEPS - 1) as f32;
            let linear = root * root;
            let coded = if linear <= 0.003_130_8 {
                linear * 12.92
            } else {
                1.055 * linear.powf(1.0 / 2.4) - 0.055
            };
            (coded * 255.0).round() as u8
        })
        .collect()
}

/// Decodes one sRGB component from 0 to 1 (IEC 61966-2-1).
pub fn srgb_to_linear(coded: f32) -> f32 {
    if coded <= 0.040_45 {
        coded / 12.92
    } else {
        ((coded + 0.055) / 1.055).powf(2.4)
    }
}

/// The panel turned into per-pixel numbers. Shapes are chosen only to look plausible while a slider moves.
struct Look {
    gain: [f32; 3],
    curve: Vec<f32>,
    fade: f32,
}

/// The curve covers this many stops around 1.0, in table steps of 1/64 stop.
const CURVE_STOPS: (f32, f32) = (-14.0, 6.0);
const CURVE_PER_STOP: f32 = 64.0;

impl Look {
    fn new(values: &Values) -> Look {
        let get = |slider| values.get(slider) as f32;
        let percent = |slider| get(slider) / 100.0;
        // Warmer setting, warmer picture: a shift in mired against the 5500 K the picture was made for.
        let warm = (1e6 / 5500.0 - 1e6 / get(Slider::Temperature)) / 400.0;
        let tint = percent(Slider::Tint) * 0.3;
        let light = get(Slider::Exposure).exp2();
        let gain = [
            light * (warm * 1.6).exp2(),
            light * (-tint).exp2(),
            light * (-warm * 2.2).exp2(),
        ];

        let slope = 1.25 * (percent(Slider::Contrast) * 0.7).exp2();
        let grey = 0.18 * (percent(Slider::Grey) * 1.0).exp2();
        let white = (1.0 + percent(Slider::WhitePoint) * 0.12).min(1.12);
        let black = percent(Slider::BlackPoint) * 0.01;
        let steps = ((CURVE_STOPS.1 - CURVE_STOPS.0) * CURVE_PER_STOP) as usize + 2;
        let curve = (0..steps)
            .map(|i| {
                let stops = CURVE_STOPS.0 + i as f32 / CURVE_PER_STOP;
                let from_grey = stops - 0.18f32.log2();
                let slider = if from_grey > 0.0 {
                    percent(Slider::Highlights) * 0.35
                } else {
                    percent(Slider::Shadows) * 0.35
                };
                let moved = from_grey + slider * from_grey.abs().min(4.0);
                // Hill curve through (0.18, grey), with its own limits for white and black.
                let x = (moved * slope).exp2();
                let k = (1.0 - grey) / grey;
                (black + (white - black) * x / (x + k)).max(0.0)
            })
            .collect();
        Look {
            gain,
            curve,
            fade: 0.5 - percent(Slider::HighlightColour) * 0.5,
        }
    }

    fn apply(&self, pixel: [f32; 3]) -> [f32; 3] {
        let scene = [
            pixel[0] * self.gain[0],
            pixel[1] * self.gain[1],
            pixel[2] * self.gain[2],
        ];
        let y = 0.2126 * scene[0] + 0.7152 * scene[1] + 0.0722 * scene[2];
        if y <= 1e-6 {
            return [0.0; 3];
        }
        let at =
            ((y.log2() - CURVE_STOPS.0) * CURVE_PER_STOP).clamp(0.0, (self.curve.len() - 2) as f32);
        let (step, part) = (at as usize, at.fract());
        let shown = self.curve[step] + (self.curve[step + 1] - self.curve[step]) * part;
        // Colour fades towards white as the curve flattens near the top.
        let keep = 1.0 - self.fade * ((shown - 0.5) * 2.0).clamp(0.0, 1.0);
        scene.map(|v| shown + (v / y * shown - shown) * keep)
    }
}

impl Linear {
    /// The part of the picture a request shows, at the size it asks for.
    fn seen_through(&self, request: Request, threads: usize) -> Linear {
        let (width, height) = (request.width, request.height);
        let (x0, y0, step_x, step_y) = match request.view {
            View::Fit => (
                0.0,
                0.0,
                self.width as f64 / width as f64,
                self.height as f64 / height as f64,
            ),
            View::Full { centre } => {
                let corner = |at: f64, whole: usize, part: usize| {
                    (at * whole as f64 - part as f64 / 2.0)
                        .round()
                        .clamp(0.0, (whole - part.min(whole)) as f64)
                };
                (
                    corner(centre.0, self.width, width),
                    corner(centre.1, self.height, height),
                    1.0,
                    1.0,
                )
            }
        };
        let mut pixels = vec![[0.0; 3]; width * height];
        let rows = height.div_ceil(threads).max(1);
        std::thread::scope(|scope| {
            for (part, out) in pixels.chunks_mut(rows * width).enumerate() {
                scope.spawn(move || {
                    for (i, pixel) in out.iter_mut().enumerate() {
                        let (x, y) = (i % width, part * rows + i / width);
                        let left = (x0 + x as f64 * step_x) as usize;
                        let top = (y0 + y as f64 * step_y) as usize;
                        // Plain average of the picture pixels under this screen pixel.
                        let right = ((x0 + (x + 1) as f64 * step_x).ceil() as usize)
                            .clamp(left + 1, self.width.max(left + 1));
                        let bottom = ((y0 + (y + 1) as f64 * step_y).ceil() as usize)
                            .clamp(top + 1, self.height.max(top + 1));
                        let mut sum = [0.0f32; 3];
                        for row in top..bottom {
                            for sample in
                                &self.pixels[row * self.width + left..row * self.width + right]
                            {
                                for (total, v) in sum.iter_mut().zip(sample) {
                                    *total += v;
                                }
                            }
                        }
                        let count = ((right - left) * (bottom - top)) as f32;
                        *pixel = sum.map(|v| v / count);
                    }
                });
            }
        });
        Linear {
            width,
            height,
            pixels,
        }
    }
}

fn load(path: &Path) -> Result<Linear, String> {
    let fail = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    let mut reader = image::ImageReader::open(path)
        .map_err(|e| fail(&e))?
        .with_guessed_format()
        .map_err(|e| fail(&e))?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|e| fail(&e))?;
    let orientation = decoder.orientation().map_err(|e| fail(&e))?;
    let mut picture = image::DynamicImage::from_decoder(decoder).map_err(|e| fail(&e))?;
    picture.apply_orientation(orientation);
    let picture = picture.into_rgb32f();
    let (width, height) = (picture.width() as usize, picture.height() as usize);
    let pixels = picture.pixels().map(|p| p.0.map(srgb_to_linear)).collect();
    Ok(Linear {
        width,
        height,
        pixels,
    })
}

/// Patches of 150 px with no gaps. They hold code values, not light.
fn chart() -> Linear {
    const SIDE: usize = 150;
    let (width, height) = (8 * SIDE, CHART.len() / 8 * SIDE);
    let pixels = (0..width * height)
        .map(|i| CHART[i / width / SIDE * 8 + i % width / SIDE].map(f32::from))
        .collect();
    Linear {
        width,
        height,
        pixels,
    }
}

/// Repeatable noise from 0 to 1, smooth between whole coordinates.
fn noise(x: f32, y: f32) -> f32 {
    let corner = |ix: i32, iy: i32| {
        let mut h = (ix as u32).wrapping_mul(0x9E37_79B1) ^ (iy as u32).wrapping_mul(0x85EB_CA77);
        h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
        h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
        (h ^ (h >> 15)) as f32 / u32::MAX as f32
    };
    let (ix, iy) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (ease(x - ix), ease(y - iy));
    let (ix, iy) = (ix as i32, iy as i32);
    let top = corner(ix, iy) + (corner(ix + 1, iy) - corner(ix, iy)) * tx;
    let bottom = corner(ix, iy + 1) + (corner(ix + 1, iy + 1) - corner(ix, iy + 1)) * tx;
    top + (bottom - top) * ty
}

fn layered(x: f32, y: f32, octaves: u32) -> f32 {
    let (mut sum, mut size, mut scale, mut total) = (0.0, 1.0, 1.0, 0.0);
    for _ in 0..octaves {
        sum += noise(x * scale, y * scale) * size;
        total += size;
        size *= 0.5;
        scale *= 2.03;
    }
    sum / total
}

/// A lake at dusk: a sun far above white, soft clouds, three ridges and their reflection.
fn synthetic(threads: usize) -> Linear {
    let (width, height) = SYNTHETIC;
    let mut pixels = vec![[0.0; 3]; width * height];
    let rows = height.div_ceil(threads);
    std::thread::scope(|scope| {
        for (part, out) in pixels.chunks_mut(rows * width).enumerate() {
            scope.spawn(move || {
                for (i, pixel) in out.iter_mut().enumerate() {
                    let (x, y) = (i % width, part * rows + i / width);
                    *pixel = landscape(x as f32 / height as f32, y as f32 / height as f32);
                }
            });
        }
    });
    Linear {
        width,
        height,
        pixels,
    }
}

const SHORE: f32 = 0.66;

fn landscape(x: f32, y: f32) -> [f32; 3] {
    let water = y > SHORE;
    let depth = (y - SHORE).max(0.0);
    let (sx, sy) = if water {
        let ripple = (layered(x * 9.0, depth * 130.0 / (0.25 + depth * 2.0), 3) - 0.5)
            * (0.01 + depth * 0.09);
        (x + ripple, (SHORE - depth * 1.15 + ripple * 0.7).max(0.0))
    } else {
        (x, y)
    };
    let mut colour = sky(sx, sy);
    // Far to near: height, roughness, light and haze of each ridge.
    let ridges: [(f32, f32, f32, [f32; 3]); 3] = [
        (0.44, 0.20, 2.1, [0.20, 0.17, 0.22]),
        (0.53, 0.17, 3.4, [0.085, 0.080, 0.105]),
        (0.605, 0.10, 6.5, [0.022, 0.026, 0.024]),
    ];
    for (n, (base, tall, rough, tone)) in ridges.into_iter().enumerate() {
        let crest = base - (layered(sx * rough + n as f32 * 17.3, n as f32 * 5.1, 6) - 0.45) * tall;
        if sy > crest {
            let grain = layered(sx * 60.0 + n as f32 * 9.0, sy * 90.0, 4);
            let lit = 0.55 + 0.9 * grain * grain;
            let haze = ((sy - crest) * 3.0).min(1.0) * (2 - n) as f32 * 0.10;
            let glow = [0.55, 0.36, 0.26];
            colour = std::array::from_fn(|c| tone[c] * lit + glow[c] * haze);
        }
    }
    if water {
        let sheen = 0.52 + 0.28 * (-depth * 5.0).exp();
        colour = [
            colour[0] * sheen + 0.004,
            colour[1] * sheen + 0.008,
            colour[2] * sheen + 0.014,
        ];
    }
    colour
}

fn sky(x: f32, y: f32) -> [f32; 3] {
    let low = (y / SHORE).clamp(0.0, 1.0);
    let top = [0.045, 0.085, 0.19];
    let horizon = [0.95, 0.52, 0.26];
    let mix = low.powf(2.2);
    let mut colour: [f32; 3] = std::array::from_fn(|c| top[c] + (horizon[c] - top[c]) * mix);
    let cloud = ((layered(x * 2.3 + 4.0, y * 7.0, 6) - 0.47) * 3.2).clamp(0.0, 1.0);
    let lit = [0.95, 0.50, 0.36];
    for (v, l) in colour.iter_mut().zip(lit) {
        *v += (l * (0.25 + 0.75 * low) - *v) * cloud * 0.65;
    }
    let far = ((x - 0.98).powi(2) + (y - 0.40).powi(2)).sqrt();
    let glow = 0.9 * (-far * 7.0).exp() + 30.0 * (1.0 - ((far - 0.018) / 0.006).clamp(0.0, 1.0));
    [
        colour[0] + glow,
        colour[1] + glow * 0.72,
        colour[2] + glow * 0.42,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::Options;

    #[test]
    fn chart_values_are_untouched_at_full_size() {
        let mut picture = Picture::open(&Options {
            chart: true,
            ..Options::default()
        })
        .unwrap();
        let request = picture.request((1200.0, 450.0), View::Fit);
        let mut values = Values::default();
        values.set(Slider::Exposure, 2.0);
        let shown = picture.render(request, &values);
        for (n, patch) in CHART.iter().enumerate() {
            let at = ((n / 8 * 150 + 75) * shown.width + n % 8 * 150 + 75) * 4;
            assert_eq!(
                &shown.rgba[at..at + 4],
                &[patch[0], patch[1], patch[2], 0xFF]
            );
        }
    }

    #[test]
    fn exposure_never_darkens_a_grey() {
        let mut last = 0.0;
        for step in -50..=50 {
            let mut values = Values::default();
            values.set(Slider::Exposure, f64::from(step) / 10.0);
            let [r, g, b] = Look::new(&values).apply([0.18; 3]);
            assert!(r >= last && (r - g).abs() < 1e-5 && (g - b).abs() < 1e-5);
            last = r;
        }
    }
}

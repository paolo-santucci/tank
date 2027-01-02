//! Laboratory for the colour and tone experiments of milestone M0.
//!
//! Evidence for decisions, not code of the application. See `README.md`.

mod curve;
mod dcp;
mod experiments;
mod image;
mod math;
mod perceptual;
mod raw;
mod render;
mod spaces;
mod spectral;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use curve::{Axis, Curve, CurveError, CurveParams};
use dcp::Profile;
use image::SceneImage;
use perceptual::Cam16;
use raw::{Adaptation, CameraColour};
use render::{Colour, Method, Renderer, load_aces2};
use spaces::RgbSpace;
use spectral::Reference;

const USAGE: &str = "usage:
  colour-lab report                     measure everything that needs no photograph
  colour-lab chart <folder>             render the synthetic chart
  colour-lab profiles <file.dcp>...     measure LookTable and curve of DCP profiles
  colour-lab develop <raw> <folder> [--ev N] [--contrast N] [--limit N] [--fade N]
                     [--dcp file] [--no-look]
                                        render a RAW file with every candidate";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words[..] {
        ["report"] => report(),
        ["chart", folder] => chart(Path::new(folder)),
        ["profiles", ref files @ ..] if !files.is_empty() => profiles(files),
        ["develop", file, folder, ref options @ ..] => {
            develop(Path::new(file), Path::new(folder), options)
        }
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

/// The ACES 2.0 table, or a visible note that the comparison runs without it.
fn aces2_table() -> Option<Vec<f32>> {
    let table = load_aces2(Path::new("out/aces2.lut"));
    if table.is_none() {
        eprintln!("out/aces2.lut is missing or damaged: ACES 2.0 is left out");
    }
    table
}

fn report() -> Result<(), String> {
    let data = Reference::load();
    println!("{}", experiments::curve_axis::report());
    println!("{}", experiments::working_space::report(&data));
    println!("{}", experiments::adaptation::report(&data));
    let aces2 = aces2_table();
    print!("{}", experiments::renderers::report(&data, aces2.as_ref()));
    Ok(())
}

fn chart(folder: &Path) -> Result<(), String> {
    let data = Reference::load();
    write_all(
        &image::sweep_chart(&data),
        folder,
        &CurveParams::default(),
        Colour::default(),
    )
}

fn profiles(files: &[&str]) -> Result<(), String> {
    let mut loaded = Vec::new();
    for file in files {
        let profile = read_profile(Path::new(file))?;
        eprintln!(
            "{file}: \"{}\" for {}, {}",
            profile.name, profile.camera, profile.copyright
        );
        let name = Path::new(file).file_stem().unwrap_or_default();
        loaded.push((name.to_string_lossy().into_owned(), profile));
    }
    print!(
        "{}",
        experiments::profiles::report(&Reference::load(), &loaded)
    );
    Ok(())
}

fn read_profile(path: &Path) -> Result<Profile, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Profile::parse(&bytes).map_err(|e| format!("{}: {e:?}", path.display()))
}

fn develop(file: &Path, folder: &Path, options: &[&str]) -> Result<(), String> {
    let (mut ev, mut contrast) = (0.0, CurveParams::default().contrast);
    let (mut dcp, mut look) = (None::<PathBuf>, true);
    let mut treatment = Colour::default();
    let mut rest = options.iter();
    while let Some(option) = rest.next() {
        let mut value = || rest.next().ok_or(format!("{option} needs a value"));
        let number = |v: &str| v.parse::<f64>().map_err(|e| format!("{v}: {e}"));
        match *option {
            "--ev" => ev = number(value()?)?,
            "--contrast" => contrast = number(value()?)?,
            "--limit" => treatment.limit_power = number(value()?)?,
            "--fade" => treatment.highlight_fade = number(value()?)?,
            "--dcp" => dcp = Some(value()?.into()),
            "--no-look" => look = false,
            _ => return Err(USAGE.into()),
        }
    }
    let in_range = treatment.limit_power >= 1.0 && (0.0..=1.0).contains(&treatment.highlight_fade);
    if !in_range || !ev.is_finite() {
        return Err("--limit starts at 1, --fade goes from 0 to 1, --ev is a number".into());
    }
    let camera = raw::read(file)?;
    println!(
        "{}: {} x {}, as-shot white {:.0} K",
        camera.model,
        camera.width,
        camera.height,
        camera.temperature().unwrap_or(f64::NAN)
    );
    let profile = dcp.as_deref().map(read_profile).transpose()?;
    let colour = match &profile {
        Some(profile) => CameraColour::Dcp { profile, look },
        None => CameraColour::Matrices(Adaptation::Cat16),
    };
    let scene = camera.to_scene(&colour, ev)?;
    let (black_ev, white_ev) = raw::adapt(&scene);
    println!("black {black_ev:+.1} EV, white {white_ev:+.1} EV, contrast {contrast}");
    let params = CurveParams {
        contrast,
        black_ev,
        white_ev,
        ..CurveParams::default()
    };
    write_all(&scene, folder, &params, treatment)?;
    if profile.is_some() {
        return Ok(());
    }
    // The same photograph with the DNG adaptation, to compare with CAT16.
    let dng = camera.to_scene(&CameraColour::Matrices(Adaptation::Dng), ev)?;
    let curve = lightness_curve(&params)?;
    let renderer = Renderer::new(
        "A-dng",
        Method::A(curve),
        Colour::default(),
        RgbSpace::rec709(),
    );
    dng.write_png(&renderer, &folder.join("a-dng-adaptation.png"))
}

/// The lightness curve, at the lowest possible contrast if the one asked is too low.
fn lightness_curve(params: &CurveParams) -> Result<Curve, String> {
    match Curve::pivot(Axis::Lightness, params) {
        Ok(curve) => Ok(curve),
        Err(CurveError::ContrastTooLow { minimum }) => {
            let contrast = minimum * 1.05;
            println!("contrast raised to {contrast:.2}: white and black are too close");
            Curve::pivot(
                Axis::Lightness,
                &CurveParams {
                    contrast,
                    ..*params
                },
            )
            .map_err(|e| format!("{e:?}"))
        }
        Err(e) => Err(format!("{e:?}")),
    }
}

/// Render one scene with every candidate, one PNG each.
fn write_all(
    scene: &SceneImage,
    folder: &Path,
    params: &CurveParams,
    colour: Colour,
) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let lightness = lightness_curve(params)?;
    let aces2 = aces2_table();
    let mut renderers = experiments::renderers::line_up(lightness, colour, aces2.as_ref());
    match Curve::log_logistic(params) {
        Ok(curve) => {
            let display = RgbSpace::rec709();
            let cam = Cam16::dim_surround();
            renderers.push(Renderer::new("A on Y", Method::A(curve), colour, display));
            renderers.push(Renderer::new(
                "B on Y",
                Method::B(curve, cam),
                colour,
                display,
            ));
        }
        Err(e) => eprintln!("no luminance curve for these settings: {e:?}"),
    }
    for renderer in &renderers {
        let name = renderer.name.to_lowercase().replace([' ', '.'], "-");
        scene.write_png(renderer, &folder.join(format!("{name}.png")))?;
    }
    Ok(())
}

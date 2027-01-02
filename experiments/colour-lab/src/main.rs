//! Laboratory for the colour and tone experiments of milestone M0.
//!
//! Evidence for decisions, not code of the application. See `README.md`.

mod curve;
mod dcp;
mod experiments;
mod filmic;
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
use dcp::{Profile, ToneCurve};
use experiments::profiles::compare;
use filmic::{Bleach, Filmic};
use image::SceneImage;
use perceptual::{Cam16, delta_e_2000, lab};
use raw::{Adaptation, CameraColour};
use render::{Colour, Method, Renderer, load_aces2};
use spaces::RgbSpace;
use spectral::Reference;

const USAGE: &str = "usage:
  colour-lab report                     measure everything that needs no photograph
  colour-lab chart <folder>             render the synthetic chart
  colour-lab profiles <file.dcp>...     measure LookTable and curve of DCP profiles
  colour-lab develop <raw> <folder> [--ev N|auto] [--contrast N] [--limit N] [--fade N]
                     [--saturation N] [--hue-shift N] [--dcp file] [--no-look] [--size N] [--match] [--white EV]
                     [--bleach no|low|medium|high|extra] [--preservation N] [--landing N] [--toe N]
                                        render a RAW file with every candidate";

/// Landing and toe that Paolo chose on photographs. The synthetic measurements keep the
/// defaults of `CurveParams`, so that the recorded figures stay comparable.
const CHOSEN_ENDS: (f64, f64) = (0.5, 3.0);

/// Shipped variant and hue control of filmic v8, as the manual of Ansel states them.
const FILMIC: (Bleach, f64) = (Bleach::Low, 0.0);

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
        FILMIC,
        false,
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
    let (mut ev, mut contrast) = (Some(0.0), CurveParams::default().contrast);
    let mut size = 1300;
    let (mut dcp, mut look) = (None::<PathBuf>, true);
    let mut treatment = Colour::default();
    let mut matched = false;
    let (mut bleach, mut preservation) = FILMIC;
    let mut white = None;
    let (mut landing, mut toe) = CHOSEN_ENDS;
    let mut rest = options.iter();
    while let Some(option) = rest.next() {
        let mut value = || rest.next().ok_or(format!("{option} needs a value"));
        let number = |v: &str| v.parse::<f64>().map_err(|e| format!("{v}: {e}"));
        match *option {
            "--ev" => {
                let text = value()?;
                ev = if *text == "auto" {
                    None
                } else {
                    Some(number(text)?)
                };
            }
            "--size" => size = number(value()?)? as usize,
            "--contrast" => contrast = number(value()?)?,
            "--limit" => treatment.limit_power = number(value()?)?,
            "--fade" => treatment.highlight_fade = number(value()?)?,
            "--saturation" => treatment.saturation = number(value()?)?,
            "--dcp" => dcp = Some(value()?.into()),
            "--no-look" => look = false,
            "--hue-shift" => treatment.hue_shift = number(value()?)?,
            "--white" => white = Some(number(value()?)?),
            "--bleach" => bleach = Bleach::parse(value()?).ok_or(USAGE)?,
            "--preservation" => preservation = number(value()?)?,
            "--landing" => landing = number(value()?)?,
            "--toe" => toe = number(value()?)?,
            "--match" => matched = true,
            _ => return Err(USAGE.into()),
        }
    }
    let in_range = treatment.limit_power >= 1.0
        && (0.0..=1.0).contains(&treatment.highlight_fade)
        && (0.0..=3.0).contains(&treatment.saturation)
        && (0.0..=1.0).contains(&treatment.hue_shift)
        && (0.0..=1.0).contains(&landing)
        && toe > 1.0
        && toe <= 5.0
        && (-1.0..=1.0).contains(&preservation);
    if !in_range || ev.is_some_and(|v| !v.is_finite()) || white.is_some_and(|v| !v.is_finite()) {
        return Err(
            "--limit starts at 1, --fade goes from 0 to 1, --saturation from 0 to 3, --hue-shift from 0 to 1, --landing from 0 to 1, --toe above 1 and up to 5, --preservation from -1 to 1, --ev is a number or auto".into(),
        );
    }
    let camera = raw::read(file)?.reduce(size);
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
    let ev = match ev {
        Some(ev) => ev,
        None => raw::automatic_exposure(&camera.to_scene(&colour, 0.0)?),
    };
    println!("exposure {ev:+.2} EV");
    let scene = camera.to_scene(&colour, ev)?;
    let (black_ev, white_ev) = raw::adapt(&scene);
    let brightest = scene
        .pixels
        .iter()
        .map(|p| RgbSpace::rec2020().luminance(*p));
    let brightest = (brightest.fold(0.0, f64::max) / 0.18).log2();
    println!("brightest pixel {brightest:+.1} EV");
    let white_ev = white.unwrap_or(white_ev);
    println!("black {black_ev:+.1} EV, white {white_ev:+.1} EV, contrast {contrast}");
    let mut params = CurveParams {
        contrast,
        black_ev,
        white_ev,
        landing,
        toe,
        ..CurveParams::default()
    };
    let most = Curve::largest_landing(Axis::Lightness, &params);
    if landing > most {
        println!("landing reduced to {most:.2}: white is too close for this contrast");
        params.landing = most;
    }
    write_all(
        &scene,
        folder,
        &params,
        treatment,
        (bleach, preservation),
        matched,
    )?;
    if let Some(profile) = &profile {
        let own = profile.curve.clone();
        let curve = own.unwrap_or_else(ToneCurve::adobe_default);
        let display = RgbSpace::rec709();
        let reference = Renderer::new("profile", Method::Profile(curve), treatment, display);
        let aces2 = None;
        let ours = experiments::renderers::line_up(lightness_curve(&params)?, treatment, aces2);
        // The reference has its own idea of middle grey: compare at equal lightness.
        let offset = if matched {
            scene.matching_ev(&reference, scene.mean_lightness(&ours[0], 0.0))
        } else {
            0.0
        };
        let target = scene.exposed(offset);
        target.write_png(&reference, &folder.join("profile-curve.png"))?;
        println!("profile curve: {offset:+.2} EV");
        let plain = camera.to_scene(
            &CameraColour::Dcp {
                profile,
                look: false,
            },
            ev,
        )?;
        for (label, pixels) in [("with LookTable", &scene), ("without LookTable", &plain)] {
            for renderer in &ours[..2] {
                let Some(m) = compare(&pixels.pixels, renderer, &target.pixels, &reference) else {
                    println!("{} {label}: too few colours to compare", renderer.name);
                    continue;
                };
                println!(
                    "{} {label}, against LookTable and profile curve: hue {:.1}° mean, {:.1}° at 95%; saturation {:+.0}% (5% {:+.0}, 95% {:+.0})",
                    renderer.name,
                    m.hue,
                    m.hue_95,
                    m.saturation[1],
                    m.saturation[0],
                    m.saturation[2]
                );
            }
        }
        let Some(filmic) = filmic_v8(&params, (bleach, preservation)) else {
            return Ok(());
        };
        let ev = if matched {
            scene.matching_ev(&filmic, scene.mean_lightness(&ours[0], 0.0))
        } else {
            0.0
        };
        let pixels = scene.exposed(ev).pixels;
        if let Some(m) = compare(&pixels, &filmic, &target.pixels, &reference) {
            println!(
                "Filmic v8 with LookTable, against LookTable and profile curve: hue {:.1}° mean, {:.1}° at 95%; saturation {:+.0}%",
                m.hue, m.hue_95, m.saturation[1]
            );
        }
        return Ok(());
    }
    println!("{}", experiments::working_space::photograph(&scene.pixels));
    // The same photograph with the DNG adaptation, to compare with CAT16.
    let dng = camera.to_scene(&CameraColour::Matrices(Adaptation::Dng), ev)?;
    let curve = lightness_curve(&params)?;
    let renderer = Renderer::new(
        "A-dng",
        Method::A(curve),
        Colour::default(),
        RgbSpace::rec709(),
    );
    let display = RgbSpace::rec709();
    let seen = |rgb| lab(display.to_xyz.apply(renderer.render(rgb)));
    let pairs = scene.pixels.iter().zip(&dng.pixels).step_by(23);
    let gaps: Vec<f64> = pairs
        .map(|(a, b)| delta_e_2000(seen(*a), seen(*b)))
        .collect();
    println!(
        "CAT16 against DNG adaptation: ΔE2000 {:.1} median, {:.1} at 95%",
        experiments::percentile(&gaps, 0.5),
        experiments::percentile(&gaps, 0.95)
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

/// Filmic v8 with the black and white of the other candidates and its own contrast.
fn filmic_v8(params: &CurveParams, (bleach, preservation): (Bleach, f64)) -> Option<Renderer> {
    let settings = filmic::Settings {
        black_ev: params.black_ev,
        white_ev: params.white_ev,
        contrast: 1.18,
        bleach,
        preservation,
    };
    let display = RgbSpace::rec709();
    let filmic = Filmic::new(&settings, &RgbSpace::rec2020(), &display);
    if filmic.is_none() {
        eprintln!("no filmic curve: black and white do not enclose grey");
    }
    let method = Method::Filmic(Box::new(filmic?));
    Some(Renderer::new(
        "Filmic v8",
        method,
        Colour::default(),
        display,
    ))
}

/// Render one scene with every candidate, one PNG each.
fn write_all(
    scene: &SceneImage,
    folder: &Path,
    params: &CurveParams,
    colour: Colour,
    filmic: (Bleach, f64),
    matched: bool,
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
    renderers.extend(filmic_v8(params, filmic));
    let target = scene.mean_lightness(&renderers[0], 0.0);
    for renderer in &renderers {
        let name = renderer.name.to_lowercase().replace([' ', '.'], "-");
        let path = folder.join(format!("{name}.png"));
        if matched {
            let ev = scene.matching_ev(renderer, target);
            println!("{}: {ev:+.2} EV to match A", renderer.name);
            scene.exposed(ev).write_png(renderer, &path)?;
        } else {
            scene.write_png(renderer, &path)?;
        }
    }
    Ok(())
}

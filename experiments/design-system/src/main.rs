//! The trial window in craft-ui (egui).

use craft::behavior::{IconId, placement::Defaults};
use craft::host::target::Backend;
use craft::theme::AppSizes;
use craft::theme::format::parse;
use craft::ui::bars::{Bar, BarKind};
use craft::ui::buttons::{ActiveLook, Button, IconButton, ToggleButton};
use craft::ui::choice::{Segmented, Switch};
use craft::ui::contract::LabelScheme;
use craft::ui::contract::{
    Bind, BodyCx, CommandSet, Entry, LeastWidth, Props as _, Scroll, Show as _, ShowContainer as _,
    Sizing,
};
use craft::ui::display::Text;
use craft::ui::form::{Field, FieldDecimals, FieldGroup, SliderField, SliderFieldLayout};
use craft::ui::layout_components::{Row, Stack};
use craft::ui::pickers::Select;
use craft::ui::runtime::env::with_env;
use craft::ui::runtime::env::{RootEnv, WindowKey};
use craft::ui::runtime::frame::{FrameInput, FrameOutput};
use craft::ui::sections::Section;
use craft::ui::shell::app::{AppSpec, ShellApp, run};
use craft::ui::shell::{AppShell, Slot, SlotSize, Title, TitleBar};
use craft::ui::style::TrackFill;
use craft::ui::style::{SurfaceKind, Variant};
use craft::ui::text::NumberLook;
use craft::ui::value_drag::{SliderFill, TrackPress};
use craft::window::Prefix;
use craft::window::policy::{TitleBarPref, decide_for};
use egui::{Color32, Rect, Sense, TextureHandle, TextureOptions, Ui, pos2, vec2};
use std::sync::Arc;
use trial_core::bench::{Bench, Step};
use trial_core::controls::{Module, PRESETS, PROFILES, Slider, Values};
use trial_core::history::History;
use trial_core::options::Options;
use trial_core::picture::{Picture, Request, View};
use trial_core::words::{Language, Word};

/// The single keys of UI-5 that this screen uses, and undo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, CommandSet)]
#[command(prefix = "trial")]
enum Keys {
    #[command(label = "Undo", default = "Cmd+Z")]
    Undo,
    #[command(label = "Redo", default = "Cmd+Shift+Z")]
    Redo,
    #[command(label = "Zoom", default = "Z")]
    Zoom,
    #[command(label = "White border", default = "B")]
    Border,
    #[command(label = "Panel", default = "H")]
    Panel,
}

/// What lies around the photograph. Few named levels (COL-4); the middle one is the grey of UI-2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Surround {
    Dark,
    Mid,
    White,
}

impl Surround {
    fn colour(self) -> Color32 {
        match self {
            Surround::Dark => Color32::from_gray(0x3C),
            Surround::Mid => Color32::from_gray(0x77),
            Surround::White => Color32::WHITE,
        }
    }

    fn name(self, language: Language) -> &'static str {
        match (self, language) {
            (Surround::Dark, Language::Italian) => "Scuro",
            (Surround::Mid, Language::Italian) => "Medio",
            (Surround::White, Language::Italian) => "Bianco",
            (Surround::Dark, Language::English) => "Dark",
            (Surround::Mid, Language::English) => "Mid",
            (Surround::White, Language::English) => "White",
        }
    }
}

struct Trial {
    surround: Surround,
    env: RootEnv,
    language: Language,
    picture: Picture,
    values: Values,
    history: History,
    develop: bool,
    view: View,
    border: bool,
    panel: bool,
    shown: Option<(Request, Values, TextureHandle)>,
    zoom: f64,
    bench: Option<Bench>,
    measured: (usize, usize),
}

fn text(ui: &mut Ui, words: &str) {
    Text::new(words.to_owned()).show(ui);
}

fn top(ui: &mut Ui, _: &mut BodyCx<'_>, app: &mut Trial) {
    let say = {
        let language = app.language;
        move |word| language.word(word)
    };
    let entries = [
        Entry::new(false, say(Word::Library)),
        Entry::new(true, say(Word::Develop)),
    ];
    // GNOME leaves the title bar to the program, so this bar carries the window's buttons there.
    let (can_undo, develop, can_redo, language) = (
        app.history.can_undo(),
        &mut app.develop,
        app.history.can_redo(),
        app.language,
    );
    let bar = TitleBar::new()
        .surface(SurfaceKind::Background)
        .title_when_native()
        .show_titled(
            ui,
            Title::new("P1020304.ORF"),
            |ui, _| {
                Segmented::new(say(Word::Workspace), Bind::bound(develop), &entries).show(ui);
            },
            |ui, _| {
                IconButton::command(IconId::new("undo"), Keys::Undo)
                    .label(language.word(Word::Undo))
                    .enabled(can_undo)
                    .show(ui);
                IconButton::command(IconId::new("redo"), Keys::Redo)
                    .label(language.word(Word::Redo))
                    .enabled(can_redo)
                    .show(ui);
            },
        );
    if bar.close_requested {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

fn bottom(ui: &mut Ui, _: &mut BodyCx<'_>, app: &mut Trial) {
    let say = |word| app.language.word(word);
    let entries = [
        Entry::new(false, say(Word::Fit)),
        Entry::new(true, say(Word::FullSize)),
    ];
    let surrounds = [Surround::Dark, Surround::Mid, Surround::White]
        .map(|level| Entry::new(level, level.name(app.language)));
    let around = match app.language {
        Language::Italian => "Sfondo",
        Language::English => "Surround",
    };
    let mut full = app.view != View::Fit;
    Bar::new(say(Word::Photograph), BarKind::Options)
        .surface(SurfaceKind::Background)
        .trailing(|ui, _| {
            text(ui, around);
            Segmented::new(around, Bind::bound(&mut app.surround), &surrounds).show(ui);
            ToggleButton::new(say(Word::WhiteBorder), Bind::bound(&mut app.border))
                .variant(Variant::GHOST)
                .active_look(ActiveLook::Pressed)
                .show(ui);
            // The label says what the click does, so the button needs no lit state (CTL-16, VIS-4).
            let panel = match (app.panel, app.language) {
                (true, Language::Italian) => "Nascondi pannello",
                (false, Language::Italian) => "Mostra pannello",
                (true, Language::English) => "Hide panel",
                (false, Language::English) => "Show panel",
            };
            if Button::new(panel)
                .variant(Variant::GHOST)
                .show(ui)
                .clicked()
            {
                app.panel = !app.panel;
            }
        })
        .show(ui, |ui, _| {
            Segmented::new("Zoom", Bind::bound(&mut full), &entries).show(ui);
            text(ui, &format!("{:.0}%", app.zoom * 100.0));
            text(ui, say(Word::NotManaged));
        });
    if full != (app.view != View::Fit) {
        app.toggle_zoom();
    }
}

/// One adjustment on one line: name, track, number (CTL-2 to CTL-4). The track fills from the default value, so an
/// untouched control carries no accent and a changed one shows how far it moved (CTL-6, VIS-4).
fn slider(ui: &mut Ui, app: &mut Trial, which: Slider) {
    let spec = which.spec();
    let enabled = app.values.enabled(which);
    let mut value = app.values.get(which);
    let name = app.language.word(spec.label);
    let output = Field::new(name)
        .enabled(enabled)
        .show(ui, |ui, _| {
            let mut field = SliderField::new(
                name,
                Bind::bound(&mut value).reset(spec.default),
                spec.min..=spec.max,
            )
            .layout(SliderFieldLayout::Inline)
            .fill(SliderFill::From(spec.default))
            .step(spec.step)
            .field_decimals(FieldDecimals::Fixed(spec.decimals))
            .track_press(TrackPress::OnPress)
            .select_on_focus()
            .enabled(enabled);
            if !spec.unit.is_empty() {
                field = field.unit(spec.unit);
            }
            if !enabled {
                field = field.tooltip(app.language.word(Word::CurveReplacesTone));
            }
            field.show(ui)
        })
        .inner;
    app.values.set(which, value);
    if output.is_some_and(|output| output.events.ended().is_some()) {
        app.history.commit(app.values);
    }
}

fn panel(ui: &mut Ui, _: &mut BodyCx<'_>, app: &mut Trial) {
    let language = app.language;
    let margin = 12;
    egui::Frame::new().inner_margin(margin).show(ui, |ui| {
        with_env(
            ui,
            |scope| {
                scope.values.set(NumberLook::Plain);
            },
            |ui| modules(ui, app, language),
        );
    });
}

fn modules(ui: &mut Ui, app: &mut Trial, language: Language) {
    let say = |word| language.word(word);
    // The slots of the shell take the width of their content, so the stack sets its own: 340 points less the margins.
    Stack::new()
        .width(LeastWidth::Points(316))
        .scroll(Scroll::vertical())
        .show(ui, |ui, _| {
            FieldGroup::new(say(Word::HidePanel))
                .labels(LabelScheme::Inspector)
                .show(ui, |ui, _| {
                    for module in Module::ALL {
                        let changed = !app.values.is_default(module);
                        let first = module == Module::ALL[0];
                        let mut reset = false;
                        let section = Section::new(say(module.title()));
                        // The bar above already ends with a line.
                        let section = if first {
                            section.quiet_header()
                        } else {
                            section
                        };
                        section
                            .controls(|ui, _| {
                                reset |= IconButton::new(IconId::new("reset"))
                                    .label(say(Word::Reset))
                                    .enabled(changed)
                                    .show(ui)
                                    .clicked();
                            })
                            .show(ui, |ui, _| {
                                let before = app.values;
                                match module {
                                    Module::WhiteBalance => {
                                        let entries: Vec<_> = PRESETS
                                            .iter()
                                            .enumerate()
                                            .map(|(i, (name, ..))| Entry::new(i, say(*name)))
                                            .collect();
                                        let mut preset = app.values.preset;
                                        Field::new(say(Word::Preset)).show(ui, |ui, _| {
                                            Select::new(
                                                say(Word::Preset),
                                                Bind::bound(&mut preset),
                                                &entries,
                                            )
                                            .show(ui);
                                        });
                                        if preset != app.values.preset {
                                            app.values.choose_preset(preset);
                                        }
                                    }
                                    Module::Profile => {
                                        let entries: Vec<_> = PROFILES
                                            .iter()
                                            .enumerate()
                                            .map(|(i, name)| Entry::new(i, *name))
                                            .collect();
                                        Field::new(say(Word::ColourProfile)).show(ui, |ui, _| {
                                            Select::new(
                                                say(Word::ColourProfile),
                                                Bind::bound(&mut app.values.profile),
                                                &entries,
                                            )
                                            .show(ui);
                                        });
                                        Switch::new(Bind::bound(&mut app.values.look_table))
                                            .label(say(Word::LookTable))
                                            .show(ui);
                                        Switch::new(Bind::bound(&mut app.values.curve))
                                            .label(say(Word::ProfileCurve))
                                            .show(ui);
                                    }
                                    Module::Exposure | Module::Tone => {}
                                }
                                if app.values != before {
                                    app.history.commit(app.values);
                                }
                                for which in module.sliders() {
                                    slider(ui, app, *which);
                                }
                                if !module.advanced().is_empty() {
                                    Section::new(say(Word::Advanced))
                                        .initially_open(false)
                                        .show(ui, |ui, _| {
                                            for which in module.advanced() {
                                                slider(ui, app, *which);
                                            }
                                        });
                                }
                            });
                        if reset {
                            app.values.reset(module);
                            app.history.commit(app.values);
                        }
                    }
                });
        });
}

fn body(ui: &mut Ui, _: &mut BodyCx<'_>, app: &mut Trial) {
    let area = ui.max_rect();
    ui.painter().rect_filled(area, 0.0, app.surround.colour());
    if !app.develop {
        Row::new().sizing(Sizing::Fill).show(ui, |ui, _| {
            text(ui, app.language.word(Word::LibraryNotHere))
        });
        return;
    }
    let scale = f64::from(ui.ctx().pixels_per_point());
    let room = area.shrink(trial_core::MARGIN).size();
    let size = (f64::from(room.x) * scale, f64::from(room.y) * scale);

    let response = ui.interact(
        area,
        ui.scope_id().with("photograph"),
        Sense::click_and_drag(),
    );
    let name = app.language.word(Word::Photograph);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, name));
    if let View::Full { centre } = &mut app.view {
        let (width, height) = app.picture.size();
        let drag = response.drag_delta();
        centre.0 = (centre.0 - f64::from(drag.x) * scale / width as f64).clamp(0.0, 1.0);
        centre.1 = (centre.1 - f64::from(drag.y) * scale / height as f64).clamp(0.0, 1.0);
    }

    let request = app.picture.request(size, app.view);
    if app
        .shown
        .as_ref()
        .is_none_or(|(made_for, values, _)| *made_for != request || *values != app.values)
    {
        let rendered = app.picture.render(request, &app.values);
        if let Some(bench) = &mut app.bench {
            bench.computed(rendered.cost);
        }
        app.measured = (rendered.width, rendered.height);
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [rendered.width, rendered.height],
            &rendered.rgba,
        );
        // Pixels match the screen one to one, so nearest sampling keeps them exact.
        let texture = match app.shown.take() {
            Some((_, _, mut texture)) => {
                texture.set(image, TextureOptions::NEAREST);
                texture
            }
            None => ui
                .ctx()
                .load_texture("photograph", image, TextureOptions::NEAREST),
        };
        app.shown = Some((request, app.values, texture));
    }
    app.zoom = match app.view {
        View::Fit => request.width as f64 / app.picture.size().0 as f64,
        View::Full { .. } => 1.0,
    };
    if let Some((request, _, texture)) = &app.shown {
        let size = vec2(request.width as f32, request.height as f32) / scale as f32;
        let corner = area.center() - size / 2.0;
        let snap = |v: f32| (v * scale as f32).round() / scale as f32;
        let at = Rect::from_min_size(pos2(snap(corner.x), snap(corner.y)), size);
        if app.border {
            ui.painter()
                .rect_filled(at.expand(trial_core::BORDER), 0.0, Color32::WHITE);
        }
        ui.painter().image(
            texture.id(),
            at,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

impl Trial {
    fn toggle_zoom(&mut self) {
        self.view = match self.view {
            View::Fit => View::Full { centre: (0.5, 0.5) },
            View::Full { .. } => View::Fit,
        };
    }
}

impl ShellApp for Trial {
    fn frame_input(&mut self) -> FrameInput {
        FrameInput::new(self.env.clone())
    }

    fn output(&mut self, output: FrameOutput) {
        for fired in output.fired {
            match Keys::from_ref(&fired.command) {
                Some(Keys::Undo) => self.values = self.history.undo(),
                Some(Keys::Redo) => self.values = self.history.redo(),
                Some(Keys::Zoom) => self.toggle_zoom(),
                Some(Keys::Border) => self.border = !self.border,
                Some(Keys::Panel) => self.panel = !self.panel,
                None => {}
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui) {
        match self.bench.as_mut().map(Bench::frame) {
            Some(Step::Exposure(value)) => {
                self.values.set(Slider::Exposure, value);
                ui.ctx().request_repaint();
            }
            Some(Step::Done) => {
                if let Some(bench) = self.bench.take() {
                    println!("{}", bench.report("craft-ui", self.measured));
                }
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            None => {}
        }
        AppShell::new(WindowKey::main())
            .top(Slot::new("top").size(SlotSize::Content), |_| None, top)
            .bottom(
                Slot::new("bottom").size(SlotSize::Content),
                |_| None,
                bottom,
            )
            .end(
                Slot::new("panel")
                    .size(SlotSize::Content)
                    .visible(self.panel && self.develop),
                |_| None,
                panel,
            )
            .body(body)
            .show(ui, self);
    }
}

fn main() {
    let options = Options::from_args().unwrap_or_else(|message| {
        println!("{message}");
        std::process::exit(2)
    });
    let picture = Picture::open(&options).unwrap_or_else(|message| {
        eprintln!("{message}");
        std::process::exit(1)
    });
    // The proposals to compare: dark panels with a mid or a dark surround, and the earlier greys of UI-2.
    let style = std::env::var("TRIAL_STYLE").unwrap_or_default();
    let (theme, surround) = match style.as_str() {
        "" | "dark" => (
            include_bytes!("../themes/dark.json").as_slice(),
            Surround::Mid,
        ),
        "dark-surround" => (
            include_bytes!("../themes/dark.json").as_slice(),
            Surround::Dark,
        ),
        "mid" => (
            include_bytes!("../themes/mid.json").as_slice(),
            Surround::Mid,
        ),
        other => {
            eprintln!("TRIAL_STYLE is dark, dark-surround or mid, not {other}");
            std::process::exit(2)
        }
    };
    let theme = match parse(theme) {
        Ok(file) => file.theme,
        Err(errors) => {
            eprintln!("theme {style}: {errors}");
            std::process::exit(1)
        }
    };
    let sizes = AppSizes::parse(include_bytes!("../sizes.json")).unwrap_or_else(|errors| {
        eprintln!("sizes.json: {errors}");
        std::process::exit(1)
    });
    let mut env = RootEnv::default()
        .library_theme(Arc::new(theme))
        .mode(craft::theme::Mode::Dark)
        .density(craft::theme::Size::Compact);
    env.sizes = Arc::new(sizes);
    env.values.set(TrackFill::Accent);
    let trial = Trial {
        surround,
        env,
        language: Language::from_env(),
        picture,
        values: Values::default(),
        history: History::default(),
        develop: true,
        view: View::Fit,
        border: false,
        panel: true,
        shown: None,
        zoom: 1.0,
        bench: options.bench.map(Bench::new),
        measured: (0, 0),
    };
    let window = |(w, h): (f32, f32)| [w, h];
    let spec = AppSpec::new(
        "io.github.paolo_santucci.TankTrial.Design",
        "Tank, design system",
        Defaults::new(window(trial_core::WINDOW), window(trial_core::WINDOW_MIN)),
    )
    .frame(decide_for(
        Prefix::new("TRIAL"),
        Backend::from_env(),
        TitleBarPref::Integrated,
    ));
    if let Err(error) = run(spec, |_| trial) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

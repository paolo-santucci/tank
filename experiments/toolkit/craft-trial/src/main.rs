//! The trial window in craft-ui (egui).

use craft::behavior::{IconId, placement::Defaults};
use craft::host::target::Backend;
use craft::theme::format::parse;
use craft::ui::bars::{Bar, BarKind};
use craft::ui::buttons::{Button, IconButton, ToggleButton};
use craft::ui::choice::{Segmented, Switch};
use craft::ui::contract::{
    Bind, BodyCx, CommandSet, Entry, LeastWidth, Props as _, Scroll, Show as _, ShowContainer as _,
    Sizing,
};
use craft::ui::display::Text;
use craft::ui::form::{Field, FieldDecimals, SliderField};
use craft::ui::layout_components::{Row, Stack};
use craft::ui::pickers::Select;
use craft::ui::runtime::env::{RootEnv, WindowKey};
use craft::ui::runtime::frame::{FrameInput, FrameOutput};
use craft::ui::sections::Section;
use craft::ui::shell::app::{AppSpec, ShellApp, run};
use craft::ui::shell::{AppShell, Slot, SlotSize, Title, TitleBar};
use craft::ui::value_drag::TrackPress;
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

struct Trial {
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
    let bar = TitleBar::new().title_when_native().show_titled(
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
    let mut full = app.view != View::Fit;
    Bar::new(say(Word::Photograph), BarKind::Options)
        .trailing(|ui, _| {
            ToggleButton::new(say(Word::WhiteBorder), Bind::bound(&mut app.border)).show(ui);
            ToggleButton::new(say(Word::HidePanel), Bind::bound(&mut app.panel)).show(ui);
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

fn slider(ui: &mut Ui, app: &mut Trial, which: Slider) {
    let spec = which.spec();
    let enabled = app.values.enabled(which);
    let mut value = app.values.get(which);
    let mut field = SliderField::new(
        app.language.word(spec.label),
        Bind::bound(&mut value).reset(spec.default),
        spec.min..=spec.max,
    )
    .step(spec.step)
    .field_decimals(FieldDecimals::Fixed(spec.decimals))
    .track_press(TrackPress::OnPress)
    .reset_dot(true)
    .enabled(enabled);
    if !spec.unit.is_empty() {
        field = field.unit(spec.unit);
    }
    if !enabled {
        field = field.tooltip(app.language.word(Word::CurveReplacesTone));
    }
    let output = field.show(ui);
    app.values.set(which, value);
    if output.events.ended().is_some() {
        app.history.commit(app.values);
    }
}

fn panel(ui: &mut Ui, _: &mut BodyCx<'_>, app: &mut Trial) {
    let language = app.language;
    let margin = 10;
    egui::Frame::new().inner_margin(margin).show(ui, |ui| {
        modules(ui, app, language);
    });
}

fn modules(ui: &mut Ui, app: &mut Trial, language: Language) {
    let say = |word| language.word(word);
    // The slots of the shell take the width of their content, so the stack sets its own: 320 points less the margins.
    Stack::new()
        .width(LeastWidth::Points(300))
        .scroll(Scroll::vertical())
        .show(ui, |ui, _| {
            for module in Module::ALL {
                let changed = !app.values.is_default(module);
                let mut reset = false;
                Section::new(say(module.title()))
                    .controls(|ui, _| {
                        let button = Button::new(say(Word::Reset)).enabled(changed);
                        reset |= button.show(ui).clicked();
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
}

fn body(ui: &mut Ui, _: &mut BodyCx<'_>, app: &mut Trial) {
    let area = ui.max_rect();
    ui.painter()
        .rect_filled(area, 0.0, grey(trial_core::SURROUND));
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

fn grey([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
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
    let theme = match parse(include_bytes!("../theme.json")) {
        Ok(file) => file.theme,
        Err(errors) => {
            eprintln!("theme.json: {errors}");
            std::process::exit(1)
        }
    };
    let trial = Trial {
        env: RootEnv::default()
            .library_theme(Arc::new(theme))
            .mode(craft::theme::Mode::Dark),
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
        "io.github.paolo_santucci.TankTrial.Craft",
        "Tank, craft-ui",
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

//! The trial window in GTK 4 and libadwaita.

mod canvas;
mod panel;

use adw::prelude::*;
use canvas::Canvas;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::process::ExitCode;
use std::rc::Rc;
use trial_core::bench::{Bench, Step};
use trial_core::controls::{Slider, Values};
use trial_core::history::History;
use trial_core::options::Options;
use trial_core::picture::{Picture, Request, View};
use trial_core::words::{Language, Word};

/// Shows the given values in every control of the panel.
type Refresh = Box<dyn Fn(Values)>;

/// The state of the window and the widgets that show it.
pub struct Trial {
    pub language: Language,
    picture: RefCell<Picture>,
    values: Cell<Values>,
    history: RefCell<History>,
    view: Cell<View>,
    border: Cell<bool>,
    scale: Cell<f64>,
    shown: RefCell<Option<(Request, Values, gdk::MemoryTexture)>>,
    bench: RefCell<Option<Bench>>,
    canvas: Canvas,
    zoom: gtk::Label,
    zoom_choice: adw::ToggleGroup,
    undo: gtk::Button,
    redo: gtk::Button,
    /// Puts the values into the widgets of the panel. Filled in once the panel exists.
    refresh: RefCell<Option<Refresh>>,
}

impl Trial {
    pub fn values(&self) -> Values {
        self.values.get()
    }

    /// Shows new values. `finished` tells whether the movement ended and becomes a step of the history (DEV-22).
    pub fn set_values(&self, values: Values, finished: bool) {
        self.values.set(values);
        if finished {
            self.history.borrow_mut().commit(values);
        }
        self.show_values();
    }

    fn go(&self, step: fn(&mut History) -> Values) {
        let values = step(&mut self.history.borrow_mut());
        self.values.set(values);
        self.show_values();
    }

    fn show_values(&self) {
        if let Some(refresh) = &*self.refresh.borrow() {
            refresh(self.values.get());
        }
        let history = self.history.borrow();
        self.undo.set_sensitive(history.can_undo());
        self.redo.set_sensitive(history.can_redo());
        self.canvas.queue_draw();
    }

    fn set_full(&self, full: bool) {
        if full == (self.view.get() != View::Fit) {
            return;
        }
        self.view.set(if full {
            View::Full { centre: (0.5, 0.5) }
        } else {
            View::Fit
        });
        self.zoom_choice.set_active(u32::from(full));
        self.canvas.queue_draw();
    }

    /// Moves the picture at 100% by a distance in logical pixels.
    pub fn pan(&self, x: f64, y: f64) {
        let View::Full { centre } = self.view.get() else {
            return;
        };
        let (width, height) = self.picture.borrow().size();
        let moved = |at: f64, by: f64, size: usize| {
            (at - by * self.scale.get() / size as f64).clamp(0.0, 1.0)
        };
        self.view.set(View::Full {
            centre: (moved(centre.0, x, width), moved(centre.1, y, height)),
        });
        self.canvas.queue_draw();
    }

    pub fn border(&self) -> bool {
        self.border.get()
    }

    /// The picture for an area in screen pixels, computed again only when something it depends on changed.
    pub fn texture(&self, room: (f64, f64), scale: f64) -> gdk::MemoryTexture {
        self.scale.set(scale);
        let mut picture = self.picture.borrow_mut();
        let request = picture.request(room, self.view.get());
        let values = self.values.get();
        let mut shown = self.shown.borrow_mut();
        if let Some((made_for, with, texture)) = &*shown
            && *made_for == request
            && *with == values
        {
            return texture.clone();
        }
        let rendered = picture.render(request, &values);
        if let Some(bench) = &mut *self.bench.borrow_mut() {
            bench.computed(rendered.cost);
        }
        let zoom = match request.view {
            View::Fit => request.width as f64 / picture.size().0 as f64,
            View::Full { .. } => 1.0,
        };
        let text = format!("{:.0}%", zoom * 100.0);
        if self.zoom.text() != text {
            // A label cannot change its size while the window is being drawn.
            let label = self.zoom.clone();
            glib::idle_add_local_once(move || label.set_text(&text));
        }
        let texture = gdk::MemoryTexture::new(
            rendered.width as i32,
            rendered.height as i32,
            gdk::MemoryFormat::R8g8b8a8,
            &glib::Bytes::from_owned(rendered.rgba),
            rendered.width * 4,
        );
        *shown = Some((request, values, texture.clone()));
        texture
    }
}

fn activate(app: &adw::Application, options: &Options, picture: Picture) {
    let language = Language::from_env();
    let say = |word| language.word(word);

    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("style.css"));
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let undo = gtk::Button::builder()
        .icon_name("edit-undo-symbolic")
        .tooltip_text(say(Word::Undo))
        .action_name("win.undo")
        .build();
    let redo = gtk::Button::builder()
        .icon_name("edit-redo-symbolic")
        .tooltip_text(say(Word::Redo))
        .action_name("win.redo")
        .build();
    let zoom_choice = adw::ToggleGroup::new();
    zoom_choice.add(adw::Toggle::builder().label(say(Word::Fit)).build());
    zoom_choice.add(adw::Toggle::builder().label(say(Word::FullSize)).build());
    let trial = Rc::new(Trial {
        language,
        picture: RefCell::new(picture),
        values: Cell::default(),
        history: RefCell::default(),
        view: Cell::default(),
        border: Cell::default(),
        scale: Cell::new(1.0),
        shown: RefCell::default(),
        bench: RefCell::new(options.bench.map(Bench::new)),
        canvas: Canvas::new(say(Word::Photograph)),
        zoom: gtk::Label::builder()
            .width_chars(5)
            .css_classes(["numeric"])
            .build(),
        zoom_choice,
        undo,
        redo,
        refresh: RefCell::default(),
    });
    trial.canvas.attach(&trial);
    trial.zoom_choice.connect_active_notify(glib::clone!(
        #[weak]
        trial,
        move |choice| trial.set_full(choice.active() == 1)
    ));

    let (panel, refresh) = panel::build(&trial);
    *trial.refresh.borrow_mut() = Some(refresh);

    let workspaces = adw::ToggleGroup::new();
    workspaces.add(
        adw::Toggle::builder()
            .label(say(Word::Library))
            .name("library")
            .build(),
    );
    workspaces.add(
        adw::Toggle::builder()
            .label(say(Word::Develop))
            .name("develop")
            .build(),
    );
    workspaces.set_active_name(Some("develop"));
    workspaces
        .upcast_ref::<gtk::Widget>()
        .update_property(&[gtk::accessible::Property::Label(say(Word::Workspace))]);
    let header = adw::HeaderBar::builder().title_widget(&workspaces).build();
    header.pack_start(&trial.undo);
    header.pack_start(&trial.redo);
    header.pack_start(&gtk::Label::new(Some("P1020304.ORF")));

    let border = gtk::ToggleButton::builder()
        .label(say(Word::WhiteBorder))
        .action_name("win.border")
        .build();
    let aside = gtk::ToggleButton::builder()
        .label(say(Word::HidePanel))
        .action_name("win.panel")
        .build();
    let note = gtk::Label::builder()
        .label(say(Word::NotManaged))
        .hexpand(true)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    let footer = gtk::Box::builder()
        .spacing(12)
        .css_classes(["footer"])
        .build();
    footer.append(&trial.zoom_choice);
    footer.append(&trial.zoom);
    footer.append(&note);
    footer.append(&border);
    footer.append(&aside);

    let develop = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    develop.append(&trial.canvas);
    develop.append(&panel);
    let pages = gtk::Stack::new();
    pages.add_named(&develop, Some("develop"));
    pages.add_named(
        &adw::StatusPage::builder()
            .title(say(Word::LibraryNotHere))
            .build(),
        Some("library"),
    );
    workspaces.connect_active_name_notify(glib::clone!(
        #[weak]
        pages,
        move |group| {
            if let Some(name) = group.active_name() {
                pages.set_visible_child_name(&name);
            }
        }
    ));

    let layout = adw::ToolbarView::builder().content(&pages).build();
    layout.add_top_bar(&header);
    layout.add_bottom_bar(&footer);
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Tank, libadwaita")
        .default_width(trial_core::WINDOW.0 as i32)
        .default_height(trial_core::WINDOW.1 as i32)
        .width_request(trial_core::WINDOW_MIN.0 as i32)
        .height_request(trial_core::WINDOW_MIN.1 as i32)
        .content(&layout)
        .build();

    let plain = |name: &str, run: Box<dyn Fn(&Trial)>| {
        let action = gio::SimpleAction::new(name, None);
        action.connect_activate(glib::clone!(
            #[strong]
            trial,
            move |_, _| run(&trial)
        ));
        window.add_action(&action);
    };
    plain("undo", Box::new(|trial| trial.go(History::undo)));
    plain("redo", Box::new(|trial| trial.go(History::redo)));
    plain(
        "zoom",
        Box::new(|trial| trial.set_full(trial.view.get() == View::Fit)),
    );
    let border = gio::SimpleAction::new_stateful("border", None, &false.to_variant());
    border.connect_change_state(glib::clone!(
        #[strong]
        trial,
        move |action, state| {
            let Some(on) = state.and_then(|state| state.get::<bool>()) else {
                return;
            };
            action.set_state(&on.to_variant());
            trial.border.set(on);
            trial.canvas.queue_draw();
        }
    ));
    window.add_action(&border);
    window.add_action(&gio::PropertyAction::new("panel", &panel, "visible"));
    for (action, key) in [
        ("win.undo", "<Ctrl>z"),
        ("win.redo", "<Ctrl><Shift>z"),
        ("win.zoom", "z"),
        ("win.border", "b"),
        ("win.panel", "h"),
    ] {
        app.set_accels_for_action(action, &[key]);
    }

    trial.show_values();
    if options.bench.is_some() {
        trial.canvas.add_tick_callback(glib::clone!(
            #[strong]
            trial,
            #[weak]
            app,
            #[upgrade_or]
            glib::ControlFlow::Break,
            move |_, _| bench_frame(&trial, &app)
        ));
    }
    window.present();
}

fn bench_frame(trial: &Trial, app: &adw::Application) -> glib::ControlFlow {
    let step = trial.bench.borrow_mut().as_mut().map(Bench::frame);
    match step {
        Some(Step::Exposure(value)) => {
            let mut values = trial.values();
            values.set(Slider::Exposure, value);
            trial.set_values(values, false);
            glib::ControlFlow::Continue
        }
        Some(Step::Done) => {
            let size = trial
                .shown
                .borrow()
                .as_ref()
                .map_or((0, 0), |(request, ..)| (request.width, request.height));
            if let Some(bench) = trial.bench.take() {
                println!("{}", bench.report("libadwaita", size));
            }
            app.quit();
            glib::ControlFlow::Break
        }
        None => glib::ControlFlow::Break,
    }
}

fn main() -> ExitCode {
    let options = match Options::from_args() {
        Ok(options) => options,
        Err(message) => {
            println!("{message}");
            return ExitCode::from(2);
        }
    };
    let picture = match Picture::open(&options) {
        Ok(picture) => RefCell::new(Some(picture)),
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    let app = adw::Application::builder()
        .application_id("io.github.paolo_santucci.TankTrial.Adwaita")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(move |app| {
        if let Some(picture) = picture.take() {
            activate(app, &options, picture);
        }
    });
    // The options were read above: GTK must not see them as its own.
    let result = app.run_with_args::<&str>(&[]);
    if result == glib::ExitCode::SUCCESS {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
